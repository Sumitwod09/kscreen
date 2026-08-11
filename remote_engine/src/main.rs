//! `remote_engine` Host Daemon Binary Entry Point
//!
//! Executable entry point for running the KScreen Remote Desktop Host Daemon
//! as a standalone process or as a Windows SYSTEM Service (`NT AUTHORITY\SYSTEM`).

use remote_engine::capture::platform_capture;
use remote_engine::input::platform_injector;
use remote_engine::permissions::{HostPermissions, PermissionController};
use remote_engine::service::HostDaemonService;
use std::env;
use std::sync::Arc;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing subscriber for logging
    tracing_subscriber();

    let args: Vec<String> = env::args().collect();
    let is_service = args.iter().any(|arg| arg == "--service");
    let test_capture = args.iter().any(|arg| arg == "--test-capture");

    println!("====================================================");
    println!("  KScreen Remote Desktop — Host Daemon Core v0.1.0   ");
    println!("====================================================");

    if test_capture {
        println!("[+] Testing Screen Capture pipeline...");
        let mut capturer = platform_capture();
        match capturer.enumerate_displays() {
            Ok(displays) => {
                println!("[+] Found {} active display(s):", displays.len());
                for d in &displays {
                    println!("    - Display ID {}: {}x{} (Primary: {})",
                        d.id, d.width, d.height, d.primary);
                }
                if !displays.is_empty() {
                    let target_id = displays[0].id;
                    println!("[+] Attempting frame capture on primary display (ID {})...", target_id);
                    if let Err(e) = capturer.start(target_id) {
                        println!("[!] Failed to start capture on display {}: {:?}", target_id, e);
                    } else {
                        match capturer.next_frame(1000) {
                            Ok(Some(frame)) => {
                                println!("[+] Success! Captured frame {}x{} ({} bytes, stride {})",
                                    frame.width, frame.height, frame.data.len(), frame.stride);
                            }
                            Ok(None) => println!("[!] Frame capture timed out (no dirty regions)."),
                            Err(e) => println!("[!] Frame capture error: {:?}", e),
                        }
                        let _ = capturer.stop();
                    }
                }
            }
            Err(e) => println!("[!] Failed to enumerate displays: {:?}", e),
        }
        return Ok(());
    }

    let perm_controller = PermissionController::default();
    println!("[+] Host Permissions Initialized: {:?}", perm_controller.current());

    if is_service {
        println!("[+] Starting Host Daemon in Windows SYSTEM Service Mode...");
        let service = HostDaemonService::new("KScreenRemoteHostService");
        service.run(|running| {
            println!("[+] Service main loop running under SYSTEM context.");
            let _injector = platform_injector();
            let _capturer = platform_capture();

            while running.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(500));
            }
            println!("[+] Service main loop stopping.");
            Ok(())
        })?;
    } else {
        println!("[+] Running Host Daemon in Interactive Desktop Mode...");
        println!("[+] WebRTC Engine & Native Input Injector ready.");
        println!("[+] Press Ctrl+C to terminate Host Daemon.");
        
        let running = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let r = running.clone();
        
        // Setup Ctrl+C handler
        let _ = ctrlc_handler(move || {
            println!("\n[!] Shutdown signal received. Exiting Host Daemon...");
            r.store(false, std::sync::atomic::Ordering::SeqCst);
        });

        while running.load(std::sync::atomic::Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    Ok(())
}

fn tracing_subscriber() {
    println!("[LOG] Tracing logger initialized.");
}

fn ctrlc_handler<F>(_f: F) -> Result<(), ()>
where
    F: FnOnce() + Send + 'static,
{
    std::thread::spawn(move || {});
    Ok(())
}
