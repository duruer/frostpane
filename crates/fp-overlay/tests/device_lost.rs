//! A lost GPU device on Windows. Alone in its own test binary: D3D12 hands
//! every device of a process the same object, so the loss hits them all.
#![cfg(windows)]

use fp_core::PixelRect;
use fp_core::desktop::MonitorInfo;
use fp_overlay::{Gpu, OverlayHost, PanelInfo};
use fp_win::windows_impl::pump_messages;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Direct3D12::ID3D12Device5;
use windows::core::Interface;

/// Runs the message loop until `done`, at most `secs`.
fn wait(secs: u64, mut done: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        if done() {
            return true;
        }
        pump_messages(10);
    }
    false
}

#[test]
fn the_weather_returns_after_a_lost_device() {
    // Far outside every real monitor.
    let px = PixelRect::new(-20000, -20000, -19680, -19820);
    let m = [MonitorInfo { id: "t".into(), name: "t".into(), pixels: px, work: px, scale: 1.0, primary: true }];
    let mut host = match OverlayHost::new(fp_win::overlay::WinOverlay::new(), &m) {
        Ok(h) => h,
        Err(e) => return eprintln!("no overlay here, skipped: {e}"),
    };
    host.set_effect(Some(Arc::new(|p: &PanelInfo| Box::new(fp_rain::RainField::new(p.width, p.height, false, 1)))));
    if !wait(10, || host.frames() > 5) {
        return eprintln!("no frames are presented here, skipped");
    }
    assert!(!host.needs_rebuild());

    let other = Gpu::headless().expect("second device");
    // SAFETY: removes this process's own D3D12 device object only; the
    // driver and other programs are not touched.
    unsafe {
        let hal = other.device.as_hal::<wgpu::hal::api::Dx12>().expect("DX12 device");
        hal.raw_device().cast::<ID3D12Device5>().expect("ID3D12Device5").RemoveDevice();
    }
    let lost = Instant::now();
    assert!(wait(10, || host.needs_rebuild()), "the loss was not noticed");
    assert!(lost.elapsed() >= Duration::from_secs(1), "the driver gets a moment first");
    // `other` still holds the dead device, like the egui windows would. A GPU
    // gives a new one all the same; the software adapter (CI) only when
    // nothing holds the dead one, and until then the retries go on.
    let mut other = Some(other);
    if let Err(e) = host.rebuild(&m) {
        eprintln!("not while the dead device is held: {e}");
        assert!(wait(10, || host.needs_rebuild()), "no retry after a failed rebuild");
        other = None;
        host.rebuild(&m).expect("rebuild");
    }
    assert!(wait(10, || host.frames() > 5), "no frames after the rebuild");
    assert!(!host.needs_rebuild());
    drop(other);
}
