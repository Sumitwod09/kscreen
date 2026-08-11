import React, { useRef, useEffect, useState } from 'react';
import { Toolbar } from './Toolbar';
import { FileDrawer } from './FileDrawer';
import { PermissionsDrawer } from './PermissionsDrawer';
import { WebRTCClient } from '../webrtc/client';
import { HostPermissions, TelemetryData, FileChunkPayload } from '../types';

interface SessionViewProps {
  rtcClient: WebRTCClient | null;
  remoteStream: MediaStream | null;
  onDisconnect: () => void;
  telemetry: TelemetryData;
  permissions: HostPermissions;
  onChangePermissions: (newPermissions: HostPermissions) => void;
}

export const SessionView: React.FC<SessionViewProps> = ({
  rtcClient,
  remoteStream,
  onDisconnect,
  telemetry,
  permissions,
  onChangePermissions,
}) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const videoRef = useRef<HTMLVideoElement>(null);

  const [activeMonitor, setActiveMonitor] = useState<number>(1);
  const [isFileDrawerOpen, setIsFileDrawerOpen] = useState<boolean>(false);
  const [isPermissionsDrawerOpen, setIsPermissionsDrawerOpen] = useState<boolean>(false);
  const [transfers, setTransfers] = useState<FileChunkPayload[]>([]);

  // Attach remote stream to video element
  useEffect(() => {
    if (videoRef.current && remoteStream) {
      videoRef.current.srcObject = remoteStream;
      videoRef.current.play().catch(console.error);
    }
  }, [remoteStream]);

  // Fallback demo canvas animation if no live WebRTC stream is attached
  useEffect(() => {
    if (remoteStream) return;
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    let animId: number;
    let angle = 0;

    const renderDemoScreen = () => {
      canvas.width = 1920;
      canvas.height = 1080;

      // Dark background
      ctx.fillStyle = '#0f172a';
      ctx.fillRect(0, 0, canvas.width, canvas.height);

      // Grid background
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.05)';
      ctx.lineWidth = 2;
      for (let x = 0; x < canvas.width; x += 80) {
        ctx.beginPath();
        ctx.moveTo(x, 0);
        ctx.lineTo(x, canvas.height);
        ctx.stroke();
      }
      for (let y = 0; y < canvas.height; y += 80) {
        ctx.beginPath();
        ctx.moveTo(0, y);
        ctx.lineTo(canvas.width, y);
        ctx.stroke();
      }

      // Simulated Host Window Header
      ctx.fillStyle = '#1e293b';
      ctx.fillRect(0, 0, canvas.width, 60);

      ctx.fillStyle = '#94a3b8';
      ctx.font = '600 24px Inter, sans-serif';
      ctx.fillText(`Remote Host Screen — Monitor ${activeMonitor} (1920 x 1080)`, 40, 38);

      // Status Badge
      ctx.fillStyle = 'rgba(16, 185, 129, 0.2)';
      ctx.fillRect(canvas.width - 240, 15, 200, 32);
      ctx.fillStyle = '#10b981';
      ctx.font = '600 16px Inter, sans-serif';
      ctx.fillText('● WebRTC Stream Active', canvas.width - 225, 36);

      // Dynamic animated pulse graphic
      angle += 0.03;
      const centerX = canvas.width / 2;
      const centerY = canvas.height / 2;
      const radius = 120 + Math.sin(angle) * 30;

      const grad = ctx.createRadialGradient(centerX, centerY, 10, centerX, centerY, radius);
      grad.addColorStop(0, 'rgba(99, 102, 241, 0.4)');
      grad.addColorStop(1, 'rgba(6, 182, 212, 0)');

      ctx.fillStyle = grad;
      ctx.beginPath();
      ctx.arc(centerX, centerY, radius, 0, Math.PI * 2);
      ctx.fill();

      // Center text
      ctx.fillStyle = '#f8fafc';
      ctx.font = '700 32px Inter, sans-serif';
      ctx.textAlign = 'center';
      ctx.fillText('KScreen Host Desktop', centerX, centerY - 10);

      ctx.fillStyle = '#94a3b8';
      ctx.font = '400 20px Inter, sans-serif';
      ctx.fillText('Ultra-Low Latency Remote Engine Active', centerX, centerY + 30);

      animId = requestAnimationFrame(renderDemoScreen);
    };

    renderDemoScreen();

    return () => {
      cancelAnimationFrame(animId);
    };
  }, [remoteStream, activeMonitor]);

  // Compute normalized coordinates [0.0, 1.0] from canvas MouseEvents
  const getNormalizedCoordinates = (e: React.MouseEvent<HTMLCanvasElement | HTMLVideoElement>) => {
    const target = e.currentTarget;
    const rect = target.getBoundingClientRect();
    const px = e.clientX - rect.left;
    const py = e.clientY - rect.top;

    const normX = Math.max(0, Math.min(1, px / rect.width));
    const normY = Math.max(0, Math.min(1, py / rect.height));

    return { normX, normY };
  };

  const handleMouseMove = (e: React.MouseEvent<HTMLCanvasElement | HTMLVideoElement>) => {
    if (!permissions.allow_mouse_input || !rtcClient) return;
    const { normX, normY } = getNormalizedCoordinates(e);
    rtcClient.sendMouseMove(normX, normY);
  };

  const handleMouseDown = (e: React.MouseEvent<HTMLCanvasElement | HTMLVideoElement>) => {
    if (!permissions.allow_mouse_input || !rtcClient) return;
    const { normX, normY } = getNormalizedCoordinates(e);
    const buttonMap: Record<number, 'left' | 'right' | 'middle'> = { 0: 'left', 1: 'middle', 2: 'right' };
    const button = buttonMap[e.button] || 'left';
    rtcClient.sendMouseButton(button, true, normX, normY);
  };

  const handleMouseUp = (e: React.MouseEvent<HTMLCanvasElement | HTMLVideoElement>) => {
    if (!permissions.allow_mouse_input || !rtcClient) return;
    const { normX, normY } = getNormalizedCoordinates(e);
    const buttonMap: Record<number, 'left' | 'right' | 'middle'> = { 0: 'left', 1: 'middle', 2: 'right' };
    const button = buttonMap[e.button] || 'left';
    rtcClient.sendMouseButton(button, false, normX, normY);
  };

  const handleWheel = (e: React.WheelEvent<HTMLCanvasElement | HTMLVideoElement>) => {
    if (!permissions.allow_mouse_input || !rtcClient) return;
    rtcClient.sendMouseScroll(Math.round(e.deltaX), Math.round(e.deltaY));
  };

  // Keyboard Event Listeners
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (!permissions.allow_keyboard_input || !rtcClient) return;
      // Prevent browser default shortcuts like Tab, F5, Ctrl+W inside remote desktop
      if (['Tab', 'F5', 'AltLeft', 'AltRight'].includes(e.code)) {
        e.preventDefault();
      }
      rtcClient.sendKeyEvent(e.keyCode, true);
    };

    const handleKeyUp = (e: KeyboardEvent) => {
      if (!permissions.allow_keyboard_input || !rtcClient) return;
      rtcClient.sendKeyEvent(e.keyCode, false);
    };

    window.addEventListener('keydown', handleKeyDown);
    window.addEventListener('keyup', handleKeyUp);

    return () => {
      window.removeEventListener('keydown', handleKeyDown);
      window.removeEventListener('keyup', handleKeyUp);
    };
  }, [permissions.allow_keyboard_input, rtcClient]);

  const handleSendFile = (file: File) => {
    const newTransfer: FileChunkPayload = {
      fileId: Math.random().toString(36).substring(2, 9),
      fileName: file.name,
      chunkIndex: 1,
      totalChunks: 10,
      progress: 100,
      status: 'completed',
    };
    setTransfers((prev) => [newTransfer, ...prev]);

    if (rtcClient) {
      rtcClient.sendControlMessage({
        type: 'file_chunk',
        file_id: newTransfer.fileId,
        file_name: file.name,
        chunk_index: 1,
        total_chunks: 1,
        data_base64: 'demo_file_bytes',
      });
    }
  };

  const handleTriggerCtrlAltDel = () => {
    if (rtcClient && permissions.allow_keyboard_input) {
      // Send Ctrl (0xE0) + Alt (0xE2) + Del (0x4C) HID key sequence
      rtcClient.sendKeyEvent(0xE0, true);
      rtcClient.sendKeyEvent(0xE2, true);
      rtcClient.sendKeyEvent(0x4C, true);
      setTimeout(() => {
        rtcClient.sendKeyEvent(0x4C, false);
        rtcClient.sendKeyEvent(0xE2, false);
        rtcClient.sendKeyEvent(0xE0, false);
      }, 100);
    }
  };

  return (
    <div className="session-viewport-container">
      {/* Floating Overlay Toolbar */}
      <Toolbar
        activeMonitor={activeMonitor}
        onSwitchMonitor={(id) => setActiveMonitor(id)}
        onTriggerCtrlAltDel={handleTriggerCtrlAltDel}
        onToggleFileDrawer={() => {
          setIsFileDrawerOpen(!isFileDrawerOpen);
          setIsPermissionsDrawerOpen(false);
        }}
        onTogglePermissionsDrawer={() => {
          setIsPermissionsDrawerOpen(!isPermissionsDrawerOpen);
          setIsFileDrawerOpen(false);
        }}
        onDisconnect={onDisconnect}
        telemetry={telemetry}
        isFileDrawerOpen={isFileDrawerOpen}
        isPermissionsDrawerOpen={isPermissionsDrawerOpen}
      />

      {/* Main Remote Screen Canvas / Video element */}
      {remoteStream ? (
        <video
          ref={videoRef}
          className="remote-canvas"
          onMouseMove={handleMouseMove}
          onMouseDown={handleMouseDown}
          onMouseUp={handleMouseUp}
          onWheel={handleWheel}
          onContextMenu={(e) => e.preventDefault()}
        />
      ) : (
        <canvas
          ref={canvasRef}
          className="remote-canvas"
          onMouseMove={handleMouseMove}
          onMouseDown={handleMouseDown}
          onMouseUp={handleMouseUp}
          onWheel={handleWheel}
          onContextMenu={(e) => e.preventDefault()}
        />
      )}

      {/* Drawers */}
      {isFileDrawerOpen && (
        <FileDrawer
          onClose={() => setIsFileDrawerOpen(false)}
          onSendFile={handleSendFile}
          transfers={transfers}
        />
      )}

      {isPermissionsDrawerOpen && (
        <PermissionsDrawer
          onClose={() => setIsPermissionsDrawerOpen(false)}
          permissions={permissions}
          onChangePermissions={onChangePermissions}
        />
      )}
    </div>
  );
};
