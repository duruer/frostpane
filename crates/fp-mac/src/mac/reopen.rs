//! Opening the app while it runs: Finder, Launchpad and Spotlight start no
//! second process then, they send the running one a "reopen" Apple event.
//! AppKit's own handler asks the application delegate, which belongs to winit
//! and does not know the question, so ours takes its place.

use objc2::rc::Retained;
use objc2::runtime::NSObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager};

/// `kCoreEventClass`.
const CORE_EVENT: u32 = u32::from_be_bytes(*b"aevt");
/// `kAEReopenApplication`.
const REOPEN: u32 = u32::from_be_bytes(*b"rapp");

type OnOpen = Box<dyn Fn()>;

define_class!(
    // SAFETY: NSObject has no subclassing requirements; no Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "FrostpaneReopenHandler"]
    #[ivars = OnOpen]
    struct Handler;

    impl Handler {
        // SAFETY: the signature NSAppleEventManager calls handlers with.
        #[unsafe(method(handleReopen:withReplyEvent:))]
        fn handle(&self, _event: &NSAppleEventDescriptor, _reply: &NSAppleEventDescriptor) {
            (self.ivars())();
        }
    }
);

impl Handler {
    fn new(mtm: MainThreadMarker, f: OnOpen) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(f);
        // SAFETY: NSObject's init.
        unsafe { msg_send![super(this), init] }
    }
}

/// Calls `f` on the main thread whenever the running app is opened again,
/// for the rest of the process. Does nothing off the main thread. Call it
/// after launch: AppKit installs its own handlers while launching.
pub fn on_reopen(f: OnOpen) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    // The manager does not retain its handlers, so this one stays forever.
    let handler = Retained::into_raw(Handler::new(mtm, f));
    let manager = NSAppleEventManager::sharedAppleEventManager();
    // SAFETY: the handler is never freed and implements the selector with the
    // required signature; both codes are four-character codes (UInt32).
    // `msg_send!` because the typed method needs the CoreServices bindings.
    let _: () = unsafe {
        msg_send![
            &*manager,
            setEventHandler: handler,
            andSelector: sel!(handleReopen:withReplyEvent:),
            forEventClass: CORE_EVENT,
            andEventID: REOPEN
        ]
    };
}
