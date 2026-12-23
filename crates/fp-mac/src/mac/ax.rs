//! The Dock's frame from the Accessibility API, read only when the user has
//! granted Frostpane Accessibility access, and the prompt for it.

use objc2::rc::Retained;
use objc2_app_kit::NSRunningApplication;
use objc2_core_foundation::{CFArray, CFRetained, CFString, CFType};
use objc2_foundation::{NSDictionary, NSNumber, NSString, ns_string};
use std::ffi::c_void;
use std::ptr::NonNull;

/// `kAXValueCGPointType` / `kAXValueCGSizeType`.
const POINT: u32 = 1;
const SIZE: u32 = 2;
/// Seconds an Accessibility call may wait on a busy Dock.
const TIMEOUT_S: f32 = 0.25;

/// `CGPoint` and `CGSize` alike: two `f64`s.
#[repr(C)]
struct Pair(f64, f64);

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> u8;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> u8;
    fn AXUIElementCreateApplication(pid: i32) -> *mut CFType;
    fn AXUIElementSetMessagingTimeout(element: &CFType, seconds: f32) -> i32;
    fn AXUIElementCopyAttributeValue(element: &CFType, attribute: &CFString, value: *mut *mut CFType) -> i32;
    fn AXValueGetValue(value: &CFType, kind: u32, out: *mut c_void) -> u8;
}

fn attr(element: &CFType, name: &str) -> Option<CFRetained<CFType>> {
    let mut out = std::ptr::null_mut();
    // SAFETY: `element` is a live AXUIElement; `out` receives a +1 reference.
    let err = unsafe { AXUIElementCopyAttributeValue(element, &CFString::from_str(name), &mut out) };
    // SAFETY: a Copy function's result is owned by the caller.
    (err == 0).then(|| NonNull::new(out)).flatten().map(|p| unsafe { CFRetained::from_raw(p) })
}

fn pair(value: &CFType, kind: u32) -> Option<(f64, f64)> {
    let mut p = Pair(0.0, 0.0);
    // SAFETY: both value kinds are two f64s, which `Pair` matches.
    (unsafe { AXValueGetValue(value, kind, (&raw mut p).cast()) } != 0).then_some((p.0, p.1))
}

/// Frostpane has Accessibility access.
pub fn trusted() -> bool {
    // SAFETY: a plain query without arguments.
    unsafe { AXIsProcessTrusted() != 0 }
}

/// Without Accessibility access, shows the system prompt that leads to
/// System Settings. True when the prompt was shown.
pub fn ask() -> bool {
    if trusted() {
        return false;
    }
    // `kAXTrustedCheckOptionPrompt` = true.
    let yes = NSNumber::new_bool(true);
    let options: Retained<NSDictionary<NSString, NSNumber>> =
        NSDictionary::from_slices(&[ns_string!("AXTrustedCheckOptionPrompt")], &[&*yes]);
    // SAFETY: NSDictionary is toll-free bridged to the CFDictionary it takes.
    unsafe { AXIsProcessTrustedWithOptions(Retained::as_ptr(&options).cast()) };
    true
}

/// The Dock's icon strip as Quartz points `(x, y, w, h)`; `None` without
/// Accessibility access or a running Dock.
pub fn dock_frame() -> Option<[f64; 4]> {
    if !trusted() {
        return None;
    }
    let pid = NSRunningApplication::runningApplicationsWithBundleIdentifier(ns_string!("com.apple.dock"))
        .firstObject()?
        .processIdentifier();
    // SAFETY: a Create function: null or a +1 reference.
    let app = unsafe { CFRetained::from_raw(NonNull::new(AXUIElementCreateApplication(pid))?) };
    // SAFETY: `app` is a live AXUIElement.
    unsafe { AXUIElementSetMessagingTimeout(&app, TIMEOUT_S) };
    let children = attr(&app, "AXChildren")?.downcast::<CFArray>().ok()?;
    for i in 0..children.count() {
        // SAFETY: AXChildren holds AXUIElements, kept alive by `children`.
        let Some(child) = NonNull::new(unsafe { children.value_at_index(i) }.cast_mut().cast::<CFType>()) else {
            continue;
        };
        // SAFETY: see above; the reference does not outlive `children`.
        let child = unsafe { child.as_ref() };
        let role = attr(child, "AXRole").and_then(|r| r.downcast::<CFString>().ok());
        if role.is_some_and(|r| r.to_string() == "AXList") {
            let (x, y) = pair(&*attr(child, "AXPosition")?, POINT)?;
            let (w, h) = pair(&*attr(child, "AXSize")?, SIZE)?;
            return Some([x, y, w, h]);
        }
    }
    None
}
