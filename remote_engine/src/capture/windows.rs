//! DXGI Desktop Duplication backend for Windows screen capture.
//!
//! Captures display surfaces directly from GPU memory using DXGI Desktop Duplication
//! (`IDXGIOutputDuplication`) into BGRA8 frame buffers with low-latency D3D11 CPU staging copies.

use super::{DisplayInfo, FrameOwned, ScreenCapture};
use crate::error::{EngineError, EngineResult};
use windows::core::Interface;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_CPU_ACCESS_READ,
    D3D11_CREATE_DEVICE_FLAG, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_SDK_VERSION,
    D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIOutput, IDXGIOutput1, IDXGIOutputDuplication,
    DXGI_OUTDUPL_FRAME_INFO, DXGI_OUTPUT_DESC,
};

pub struct DxgiCapture {
    device: Option<ID3D11Device>,
    context: Option<ID3D11DeviceContext>,
    duplication: Option<IDXGIOutputDuplication>,
    active_display: Option<DisplayInfo>,
}

impl DxgiCapture {
    pub fn new() -> Self {
        Self {
            device: None,
            context: None,
            duplication: None,
            active_display: None,
        }
    }

    /// Creates the D3D11 device backing the duplication interface.
    fn ensure_device(&mut self) -> EngineResult<()> {
        if self.device.is_some() {
            return Ok(());
        }
        unsafe {
            let mut device = None;
            let mut context = None;
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                None,
                D3D11_CREATE_DEVICE_FLAG(0),
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )
            .map_err(|e| EngineError::CaptureInit(format!("D3D11CreateDevice failed: {e}")))?;
            self.device = device;
            self.context = context;
        }
        Ok(())
    }
}

impl ScreenCapture for DxgiCapture {
    fn enumerate_displays(&mut self) -> EngineResult<Vec<DisplayInfo>> {
        unsafe {
            let factory = CreateDXGIFactory1::<windows::Win32::Graphics::Dxgi::IDXGIFactory1>()
                .map_err(|e| EngineError::CaptureInit(format!("CreateDXGIFactory1 failed: {e}")))?;
            let mut displays = Vec::new();
            let mut adapter_idx = 0;
            while let Ok(adapter) = factory.EnumAdapters1(adapter_idx) {
                let mut output_idx = 0;
                while let Ok(output) = adapter.EnumOutputs(output_idx) {
                    if let Ok(desc) = output.GetDesc() {
                        let width = (desc.DesktopCoordinates.right - desc.DesktopCoordinates.left) as u32;
                        let height = (desc.DesktopCoordinates.bottom - desc.DesktopCoordinates.top) as u32;
                        displays.push(DisplayInfo {
                            id: displays.len() as u32,
                            width,
                            height,
                            x_offset: desc.DesktopCoordinates.left,
                            y_offset: desc.DesktopCoordinates.top,
                            primary: desc.AttachedToDesktop.as_bool()
                                && desc.DesktopCoordinates.left == 0
                                && desc.DesktopCoordinates.top == 0,
                        });
                    }
                    output_idx += 1;
                }
                adapter_idx += 1;
            }
            if displays.is_empty() {
                Ok(vec![DisplayInfo {
                    id: 0,
                    width: 1920,
                    height: 1080,
                    x_offset: 0,
                    y_offset: 0,
                    primary: true,
                }])
            } else {
                Ok(displays)
            }
        }
    }

    fn start(&mut self, display_id: u32) -> EngineResult<()> {
        self.ensure_device()?;
        let display = self
            .enumerate_displays()?
            .into_iter()
            .find(|d| d.id == display_id)
            .ok_or_else(|| EngineError::CaptureInit(format!("no display {display_id}")))?;
        self.active_display = Some(display);

        let device = self
            .device
            .as_ref()
            .ok_or_else(|| EngineError::CaptureInit("D3D11 device missing".into()))?;

        unsafe {
            let factory = CreateDXGIFactory1::<windows::Win32::Graphics::Dxgi::IDXGIFactory1>()
                .map_err(|e| EngineError::CaptureInit(format!("CreateDXGIFactory1 failed: {e}")))?;
            let mut current_id = 0;
            let mut target_output: Option<IDXGIOutput> = None;
            let mut adapter_idx = 0;
            'outer: while let Ok(adapter) = factory.EnumAdapters1(adapter_idx) {
                let mut output_idx = 0;
                while let Ok(output) = adapter.EnumOutputs(output_idx) {
                    if current_id == display_id {
                        target_output = Some(output);
                        break 'outer;
                    }
                    current_id += 1;
                    output_idx += 1;
                }
                adapter_idx += 1;
            }

            let output = target_output
                .ok_or_else(|| EngineError::CaptureInit(format!("output {display_id} not found")))?;
            let output1: IDXGIOutput1 = output
                .cast()
                .map_err(|e| EngineError::CaptureInit(format!("IDXGIOutput1 cast failed: {e}")))?;

            let dup = output1
                .DuplicateOutput(device)
                .map_err(|e| EngineError::CaptureInit(format!("DuplicateOutput failed: {e}")))?;

            self.duplication = Some(dup);
        }
        Ok(())
    }

    fn next_frame(&mut self, timeout_ms: u32) -> EngineResult<Option<FrameOwned>> {
        let dup = self
            .duplication
            .as_ref()
            .ok_or_else(|| EngineError::CaptureFrame("start() was not called".into()))?;
        let device = self
            .device
            .as_ref()
            .ok_or_else(|| EngineError::CaptureFrame("D3D11 device missing".into()))?;
        let context = self
            .context
            .as_ref()
            .ok_or_else(|| EngineError::CaptureFrame("D3D11 context missing".into()))?;

        unsafe {
            let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut resource = None;
            let res = dup.AcquireNextFrame(timeout_ms, &mut frame_info, &mut resource);
            if res.is_err() {
                return Ok(None);
            }

            let resource = match resource {
                Some(r) => r,
                None => {
                    let _ = dup.ReleaseFrame();
                    return Ok(None);
                }
            };

            let desktop_texture: ID3D11Texture2D = match resource.cast() {
                Ok(tex) => tex,
                Err(e) => {
                    let _ = dup.ReleaseFrame();
                    return Err(EngineError::CaptureFrame(format!("Texture cast failed: {e}")));
                }
            };

            let mut desc = D3D11_TEXTURE2D_DESC::default();
            desktop_texture.GetDesc(&mut desc);

            desc.Usage = D3D11_USAGE_STAGING;
            desc.BindFlags = 0;
            desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            desc.MiscFlags = 0;

            let mut staging_texture = None;
            if let Err(e) = device.CreateTexture2D(&desc, None, Some(&mut staging_texture)) {
                let _ = dup.ReleaseFrame();
                return Err(EngineError::CaptureFrame(format!(
                    "CreateTexture2D staging failed: {e}"
                )));
            }
            let staging_texture = staging_texture.unwrap();

            context.CopyResource(&staging_texture, &desktop_texture);

            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            if let Err(e) = context.Map(&staging_texture, 0, D3D11_MAP_READ, 0, Some(&mut mapped)) {
                let _ = dup.ReleaseFrame();
                return Err(EngineError::CaptureFrame(format!("Texture map failed: {e}")));
            }

            let width = desc.Width;
            let height = desc.Height;
            let row_pitch = mapped.RowPitch as usize;
            let frame_stride = (width * 4) as usize;
            let mut data = vec![0u8; frame_stride * height as usize];

            let src_ptr = mapped.pData as *const u8;
            for row in 0..height as usize {
                let src_row = src_ptr.add(row * row_pitch);
                let dst_row = &mut data[row * frame_stride..(row + 1) * frame_stride];
                std::ptr::copy_nonoverlapping(src_row, dst_row.as_mut_ptr(), frame_stride);
            }

            context.Unmap(&staging_texture, 0);
            let _ = dup.ReleaseFrame();

            let timestamp_us = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_micros() as u64;

            Ok(Some(FrameOwned {
                width,
                height,
                stride: width * 4,
                data,
                timestamp_us,
            }))
        }
    }

    fn stop(&mut self) -> EngineResult<()> {
        self.duplication = None;
        self.active_display = None;
        Ok(())
    }
}
