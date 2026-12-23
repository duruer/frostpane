//! Per-monitor weather overlay. Not part of the coverage gate.
//!
//! Spec: desktop-native 3.1 (overlay window recipe), 3.2 (composition
//! presentation; here wgpu `SurfaceTargetUnsafe::CompositionVisual` on our own
//! `IDCompositionDevice`, validated by spikes/dcomp-overlay), 3.3 (second
//! "above" panel for snow in behind-windows mode), 3.4 (z-order), 3.8 (one
//! render thread per monitor, 60 fps cap, dt clamp, gate lock around the sim),
//! 3.9 (shared GPU device, premultiplied blend), snow-sim 4 and
//! other-weather 2.x rendering (WGSL ports of the five shaders), misc 5.
//!
//! The simulations fill [`fp_core::gpu::DrawList`]s; this crate owns all
//! wgpu pipelines (`gpu`, `shaders/*.wgsl`). `plan` holds the pure logic (DIP
//! sizing, cursor mapping, the behind-windows staging machine) and is
//! unit-tested; `host` owns the render threads and the staging over a
//! platform [`OverlayBackend`] (`fp_win::overlay::WinOverlay` on Windows).
//!
//! # Using the host (UI thread only)
//!
//! ```ignore
//! let mut overlay = OverlayHost::new(WinOverlay::new(), &monitors)?; // transparent panels
//! overlay.set_effect(Some(Arc::new(|p: &PanelInfo| make_fall(kind, p))));
//! overlay.set_share(0.5);                                  // battery saver x storm
//! overlay.set_wind(Wind::GentleLeft);
//! overlay.set_behind_windows(true);                        // staged Sit(behind)
//! // every tracker poll:
//! overlay.update(&poll.screens, poll.interval, poll.to_other_space);
//! // every 1 s (dock tick), then re-raise the layered object windows:
//! overlay.keep_on_top();
//! // after WM_DPICHANGED, a display change, a lost GPU or a failed rebuild:
//! if overlay.needs_rebuild() { overlay.rebuild(&monitors)?; }
//! ```
//!
//! Staged transitions (behind-windows hand-over, parked panels) advance on a
//! thread timer of the UI thread when the backend has one, so the host needs
//! the UI message loop to run (winit's loop does). Without one
//! ([`OverlayHost::needs_tick`]) the owner calls `OverlayHost::tick`.

pub mod gpu;
mod host;
pub mod plan;

pub use gpu::{Gpu, Image};
pub use plan::PanelInfo;

use fp_core::desktop::MonitorInfo;
use fp_core::falling::Falling;
use fp_core::surface::ScreenSnap;
use fp_core::wind::Wind;
use fp_platform::overlay::OverlayBackend;
use std::cell::RefCell;
use std::sync::Arc;
use std::time::Instant;

/// Builds the simulation of one panel (called on the UI thread, again for
/// every rebuild). The app reads reduced motion here and picks the seed.
pub type EffectFactory = Arc<dyn Fn(&PanelInfo) -> Box<dyn Falling> + Send + Sync>;

/// Settings the host re-applies to every new simulation and across rebuilds.
#[derive(Clone)]
pub struct Config {
    pub factory: Option<EffectFactory>,
    /// Density multiplier (battery saver x storm strength).
    pub share: f64,
    pub wind: Wind,
    /// Rain: thunderstorm on/off.
    pub lightning: bool,
    pub keep_clear: bool,
    /// Behind-windows mode (desktop-native 3.3).
    pub behind: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self { factory: None, share: 1.0, wind: Wind::None, lightning: true, keep_clear: false, behind: false }
    }
}

/// The host's API with the backend type erased.
trait HostOps {
    fn broken(&self) -> bool;
    fn panels(&self) -> usize;
    fn frames(&self) -> u64;
    fn infos(&self) -> Vec<PanelInfo>;
    fn set_effect(&self, factory: Option<EffectFactory>);
    fn set_share(&self, share: f64);
    fn set_wind(&self, wind: Wind);
    fn set_lightning(&self, on: bool);
    fn set_keep_clear(&self, on: bool);
    fn set_behind_windows(&self, on: bool);
    fn update(&self, screens: &[ScreenSnap], interval: f64, to_other_space: bool);
    fn keep_on_top(&self);
    fn set_under_dock(&self, ids: Vec<isize>);
    fn tick(&self);
    fn needs_tick(&self) -> bool;
}

impl<B: OverlayBackend> HostOps for host::Host<B> {
    fn broken(&self) -> bool {
        host::Host::broken(self)
    }
    fn panels(&self) -> usize {
        host::Host::panels(self)
    }
    fn frames(&self) -> u64 {
        host::Host::frames(self)
    }
    fn infos(&self) -> Vec<PanelInfo> {
        host::Host::infos(self)
    }
    fn set_effect(&self, factory: Option<EffectFactory>) {
        host::Host::set_effect(self, factory);
    }
    fn set_share(&self, share: f64) {
        host::Host::set_share(self, share);
    }
    fn set_wind(&self, wind: Wind) {
        host::Host::set_wind(self, wind);
    }
    fn set_lightning(&self, on: bool) {
        host::Host::set_lightning(self, on);
    }
    fn set_keep_clear(&self, on: bool) {
        host::Host::set_keep_clear(self, on);
    }
    fn set_behind_windows(&self, on: bool) {
        host::Host::set_behind_windows(self, on);
    }
    fn update(&self, screens: &[ScreenSnap], interval: f64, to_other_space: bool) {
        host::Host::update(self, screens, interval, to_other_space);
    }
    fn keep_on_top(&self) {
        host::Host::keep_on_top(self);
    }
    fn set_under_dock(&self, ids: Vec<isize>) {
        host::Host::set_under_dock(self, ids);
    }
    fn tick(&self) {
        host::Host::tick(self);
    }
    fn needs_tick(&self) -> bool {
        host::Host::needs_tick(self)
    }
}

type MakeHost = Box<dyn Fn(&[MonitorInfo], Config) -> Result<Box<dyn HostOps>, String>>;

/// Handle to all overlay panels. Create and drop on the UI thread.
pub struct OverlayHost {
    make: MakeHost,
    /// The backend's "a panel's scale changed" flag; read even after a
    /// failed rebuild left no panels.
    rescaled: Box<dyn Fn() -> bool>,
    inner: Option<Box<dyn HostOps>>,
    /// The settings, kept here so they outlive a failed rebuild.
    cfg: RefCell<Config>,
    /// Time base of `retry`.
    epoch: Instant,
    retry: RefCell<plan::Retry>,
}

impl OverlayHost {
    /// Creates one click-through panel per monitor and starts the render
    /// threads. Monitors that fail are skipped; an error means no GPU.
    /// Without an effect the panels stay transparent and idle.
    pub fn new<B: OverlayBackend>(backend: B, monitors: &[MonitorInfo]) -> Result<Self, String> {
        let flag = backend.clone();
        let rescaled = Box::new(move || flag.take_rescaled());
        let make: MakeHost = Box::new(move |m: &[MonitorInfo], cfg: Config| {
            host::Host::new(backend.clone(), m, cfg).map(|h| Box::new(h) as Box<dyn HostOps>)
        });
        Self::with(make, rescaled, monitors)
    }

    fn with(make: MakeHost, rescaled: Box<dyn Fn() -> bool>, monitors: &[MonitorInfo]) -> Result<Self, String> {
        let cfg = Config::default();
        let inner = make(monitors, cfg.clone())?;
        let mut retry = plan::Retry::default();
        retry.built(0.0);
        Ok(Self {
            make,
            rescaled,
            inner: Some(inner),
            cfg: RefCell::new(cfg),
            epoch: Instant::now(),
            retry: RefCell::new(retry),
        })
    }

    fn now(&self) -> f64 {
        self.epoch.elapsed().as_secs_f64()
    }

    /// Tears every panel down and builds new ones for `monitors` (display or
    /// DPI change, screen selection). Effect, share, wind, lightning,
    /// keep-clear and behind-windows settings carry over, also past a failed
    /// rebuild. On error the host has no panels until the next successful
    /// rebuild; [`OverlayHost::needs_rebuild`] says when to try again.
    pub fn rebuild(&mut self, monitors: &[MonitorInfo]) -> Result<(), String> {
        // Full teardown first: two overlays never coexist.
        self.inner = None;
        let made = (self.make)(monitors, self.cfg.borrow().clone());
        let now = self.now();
        let mut retry = self.retry.borrow_mut();
        match made {
            Ok(h) => {
                self.inner = Some(h);
                retry.built(now);
                Ok(())
            }
            Err(e) => {
                // Without monitors there is nothing to retry until they return.
                if !monitors.is_empty() {
                    retry.failed(now);
                }
                Err(e)
            }
        }
    }

    /// Number of live panels.
    pub fn panels(&self) -> usize {
        self.inner.as_ref().map_or(0, |h| h.panels())
    }

    /// Frames presented so far on the main panels, summed.
    pub fn frames(&self) -> u64 {
        self.inner.as_ref().map_or(0, |h| h.frames())
    }

    /// The screens the panels were built for, in panel order.
    pub fn infos(&self) -> Vec<PanelInfo> {
        self.inner.as_ref().map(|h| h.infos()).unwrap_or_default()
    }

    /// Sets (or removes with `None`) the weather. Every panel gets a fresh
    /// simulation from the factory, with the stored settings applied.
    pub fn set_effect(&self, factory: Option<EffectFactory>) {
        self.cfg.borrow_mut().factory = factory.clone();
        if let Some(h) = &self.inner {
            h.set_effect(factory);
        }
    }

    /// Density multiplier pushed to every simulation (3.7: 0.5 on battery
    /// saver times the storm strength).
    pub fn set_share(&self, share: f64) {
        self.cfg.borrow_mut().share = share;
        if let Some(h) = &self.inner {
            h.set_share(share);
        }
    }

    pub fn set_wind(&self, wind: Wind) {
        self.cfg.borrow_mut().wind = wind;
        if let Some(h) = &self.inner {
            h.set_wind(wind);
        }
    }

    pub fn set_lightning(&self, on: bool) {
        self.cfg.borrow_mut().lightning = on;
        if let Some(h) = &self.inner {
            h.set_lightning(on);
        }
    }

    pub fn set_keep_clear(&self, on: bool) {
        self.cfg.borrow_mut().keep_clear = on;
        if let Some(h) = &self.inner {
            h.set_keep_clear(on);
        }
    }

    /// Behind-windows mode. Snow moves to the staged two-panel arrangement
    /// (0.1 s hand-over steps); other weather sits behind all windows at once.
    pub fn set_behind_windows(&self, on: bool) {
        self.cfg.borrow_mut().behind = on;
        if let Some(h) = &self.inner {
            h.set_behind_windows(on);
        }
    }

    /// One tracker poll: pairs each snapshot with its panel by screen frame,
    /// shows or hides the panel (`shown` pauses its render thread), sets the
    /// ground flag and passes the surfaces to the simulation. Panels without
    /// a snapshot are hidden (screen not selected).
    pub fn update(&self, screens: &[ScreenSnap], interval: f64, to_other_space: bool) {
        if let Some(h) = &self.inner {
            h.update(screens, interval, to_other_space);
        }
    }

    /// `KeepOnTop` (3.4): call about once a second. Re-raises the topmost
    /// panels (or re-seats the main panel above the desktop in behind mode).
    /// The app must re-raise its layered object windows afterwards.
    pub fn keep_on_top(&self) {
        if let Some(h) = &self.inner {
            h.keep_on_top();
        }
    }

    /// Host windows kept under the taskbar (`ZBand::UnderDock`); `KeepOnTop`
    /// never re-raises them. Call before [`OverlayHost::keep_on_top`].
    pub fn set_under_dock(&self, ids: Vec<isize>) {
        if let Some(h) = &self.inner {
            h.set_under_dock(ids);
        }
    }

    /// True once after a panel's DPI changed (`WM_DPICHANGED`): call
    /// [`OverlayHost::rebuild`].
    pub fn rescaled(&self) -> bool {
        (self.rescaled)()
    }

    /// True when the app should call [`OverlayHost::rebuild`] now: once after
    /// a panel's DPI changed, and once per retry after a failed rebuild or a
    /// lost GPU device (the wait between retries grows, see [`plan::Retry`]).
    pub fn needs_rebuild(&self) -> bool {
        let now = self.now();
        let mut retry = self.retry.borrow_mut();
        if self.inner.as_ref().is_some_and(|h| h.broken()) {
            retry.failed(now);
        }
        let due = retry.due(now);
        self.rescaled() || due
    }

    /// Runs staged steps that are due. Normally driven by an internal timer.
    pub fn tick(&self) {
        if let Some(h) = &self.inner {
            h.tick();
        }
    }

    /// The backend has no UI-thread timer: call [`OverlayHost::tick`] from
    /// the app's own tick (never on Windows).
    pub fn needs_tick(&self) -> bool {
        self.inner.as_ref().is_some_and(|h| h.needs_tick())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fp_core::PixelRect;
    use std::cell::Cell;
    use std::rc::Rc;

    /// A host without windows or a GPU.
    struct Fake {
        broken: Rc<Cell<bool>>,
    }

    impl HostOps for Fake {
        fn broken(&self) -> bool {
            self.broken.get()
        }
        fn panels(&self) -> usize {
            1
        }
        fn frames(&self) -> u64 {
            0
        }
        fn infos(&self) -> Vec<PanelInfo> {
            Vec::new()
        }
        fn set_effect(&self, _: Option<EffectFactory>) {}
        fn set_share(&self, _: f64) {}
        fn set_wind(&self, _: Wind) {}
        fn set_lightning(&self, _: bool) {}
        fn set_keep_clear(&self, _: bool) {}
        fn set_behind_windows(&self, _: bool) {}
        fn update(&self, _: &[ScreenSnap], _: f64, _: bool) {}
        fn keep_on_top(&self) {}
        fn set_under_dock(&self, _: Vec<isize>) {}
        fn tick(&self) {}
        fn needs_tick(&self) -> bool {
            false
        }
    }

    struct Rig {
        host: OverlayHost,
        /// The next builds fail.
        fail: Rc<Cell<bool>>,
        /// The live device is lost.
        broken: Rc<Cell<bool>>,
        /// Settings of the latest build.
        built: Rc<RefCell<Config>>,
        monitors: Vec<MonitorInfo>,
    }

    fn rig() -> Rig {
        let (fail, built) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(Config::default())));
        let broken = Rc::new(Cell::new(false));
        let (f, b, lost) = (fail.clone(), built.clone(), broken.clone());
        let make: MakeHost = Box::new(move |_: &[MonitorInfo], cfg: Config| {
            if f.get() {
                return Err("no adapter".into());
            }
            *b.borrow_mut() = cfg;
            lost.set(false);
            Ok(Box::new(Fake { broken: lost.clone() }) as Box<dyn HostOps>)
        });
        let px = PixelRect::new(0, 0, 640, 360);
        let m = MonitorInfo { id: "m".into(), name: "m".into(), pixels: px, work: px, scale: 1.0, primary: true };
        let monitors = vec![m];
        let host = OverlayHost::with(make, Box::new(|| false), &monitors).expect("host");
        Rig { host, fail, broken, built, monitors }
    }

    #[test]
    fn settings_survive_a_failed_rebuild() {
        let mut r = rig();
        r.host.set_share(2.5);
        r.host.set_wind(Wind::StrongLeft);
        r.host.set_behind_windows(true);
        r.fail.set(true);
        assert!(r.host.rebuild(&r.monitors).is_err());
        assert_eq!(r.host.panels(), 0);
        // Changed while there are no panels: kept as well.
        r.host.set_lightning(false);
        r.host.set_keep_clear(true);
        r.fail.set(false);
        r.host.rebuild(&r.monitors).expect("rebuild");
        let c = r.built.borrow();
        assert_eq!((c.share, c.wind, c.behind, c.lightning, c.keep_clear), (2.5, Wind::StrongLeft, true, false, true));
    }

    #[test]
    fn a_failed_rebuild_is_retried_while_monitors_exist() {
        let mut r = rig();
        r.fail.set(true);
        assert!(r.host.rebuild(&[]).is_err());
        assert!(!r.host.retry.borrow_mut().due(1e9), "no monitors, no retry");
        assert!(r.host.rebuild(&r.monitors).is_err());
        assert!(!r.host.needs_rebuild(), "not at once");
        assert!(r.host.retry.borrow_mut().due(1e9));
        assert!(r.host.rebuild(&r.monitors).is_err());
        r.fail.set(false);
        r.host.rebuild(&r.monitors).expect("rebuild");
        assert!(!r.host.retry.borrow_mut().due(1e9), "nothing left to retry");
    }

    #[test]
    fn a_lost_device_schedules_a_rebuild() {
        let mut r = rig();
        assert!(!r.host.needs_rebuild() && !r.host.retry.borrow_mut().due(1e9));
        r.broken.set(true);
        assert!(!r.host.needs_rebuild(), "the driver gets a moment first");
        assert!(r.host.retry.borrow_mut().due(1e9));
        r.host.rebuild(&r.monitors).expect("rebuild");
        assert!(!r.host.needs_rebuild() && !r.host.retry.borrow_mut().due(1e9));
    }
}
