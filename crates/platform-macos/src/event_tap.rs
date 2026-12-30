//! An active event tap that reports every mouse button and movement to the
//! trigger, which decides whether each event reaches the other apps. A left
//! click made with three fingers on the trackpad is reported as
//! [`Button::ThreeFinger`], and the mouse button chosen to open the ring as
//! [`Button::Middle`]. Also posts the clicks the trigger replays, and can
//! record the next button pressed so the settings can pick it.
//!
//! Creating the tap needs the Accessibility permission; [`start`] keeps
//! retrying until it is granted.

use std::{
    ffi::c_void,
    ptr,
    sync::{
        atomic::{AtomicBool, AtomicI64, AtomicPtr, Ordering},
        OnceLock,
    },
    thread,
    time::{Duration, Instant},
};

use core_foundation_sys::{
    base::{kCFAllocatorDefault, CFRelease},
    runloop::{kCFRunLoopCommonModes, CFRunLoopAddSource, CFRunLoopGetCurrent, CFRunLoopRun},
};
use super_click_core::{Button, Input, Point};

use crate::multitouch;

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

type EventRef = *mut c_void;
type MachPortRef = *mut c_void;
type TapCallback = extern "C" fn(*mut c_void, u32, EventRef, *mut c_void) -> EventRef;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: TapCallback,
        user_info: *mut c_void,
    ) -> MachPortRef;
    fn CGEventTapEnable(tap: MachPortRef, enable: bool);
    fn CGEventGetLocation(event: EventRef) -> CGPoint;
    fn CGEventGetIntegerValueField(event: EventRef, field: u32) -> i64;
    fn CGEventSetIntegerValueField(event: EventRef, field: u32, value: i64);
    fn CGEventCreateMouseEvent(source: *const c_void, kind: u32, at: CGPoint, button: u32) -> EventRef;
    fn CGEventPost(tap: u32, event: EventRef);
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFMachPortCreateRunLoopSource(
        allocator: *const c_void,
        port: MachPortRef,
        order: isize,
    ) -> *mut c_void;
}

const HID_EVENT_TAP: u32 = 0;
const SESSION_EVENT_TAP: u32 = 1;
const HEAD_INSERT: u32 = 0;
const TAP_DEFAULT: u32 = 0;

// CGEventType values.
const LEFT_DOWN: u32 = 1;
const LEFT_UP: u32 = 2;
const RIGHT_DOWN: u32 = 3;
const RIGHT_UP: u32 = 4;
const MOUSE_MOVED: u32 = 5;
const LEFT_DRAGGED: u32 = 6;
const RIGHT_DRAGGED: u32 = 7;
const OTHER_DOWN: u32 = 25;
const OTHER_UP: u32 = 26;
const OTHER_DRAGGED: u32 = 27;
const TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;

// CGEventField values.
const MOUSE_CLICK_STATE: u32 = 1;
const MOUSE_BUTTON_NUMBER: u32 = 3;
const SOURCE_USER_DATA: u32 = 42;
/// Marks the events we post, so the tap lets them through untouched.
const REPLAYED: i64 = 0x5375_7065_72436c;
const LEFT_BUTTON: u32 = 0;
/// Fingers on the trackpad that make a left click a [`Button::ThreeFinger`].
const TRIGGER_FINGERS: usize = 3;

type Handler = Box<dyn Fn(Input, Point) -> bool + Send + Sync>;

static TAP: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static HANDLER: OnceLock<Handler> = OnceLock::new();
static THREE_FINGER: AtomicBool = AtomicBool::new(false);
/// Number of the mouse button reported as [`Button::Middle`].
static TRIGGER_BUTTON: AtomicI64 = AtomicI64::new(2);
/// While set, the next press of a button other than left and right is
/// stored in `RECORDED` and kept from apps, along with its release.
static RECORDING: AtomicBool = AtomicBool::new(false);
static RECORDED: AtomicI64 = AtomicI64::new(-1);
static SWALLOW_UP: AtomicI64 = AtomicI64::new(-1);
/// Set while the left button is down from a three-finger click, so its
/// release is reported as the same button.
static LEFT_IS_THREE_FINGER: AtomicBool = AtomicBool::new(false);

/// Whether three-finger trackpad clicks are reported as [`Button::ThreeFinger`].
pub fn set_three_finger(on: bool) {
    THREE_FINGER.store(on, Ordering::SeqCst);
}

/// Which mouse button, numbered as macOS does (2 is the middle button),
/// is reported as [`Button::Middle`].
pub fn set_trigger_button(number: u32) {
    TRIGGER_BUTTON.store(number.into(), Ordering::SeqCst);
}

/// Waits up to `timeout` for a press of any button but left and right and
/// returns its number. That press does not reach apps or open the ring.
pub fn record_button(timeout: Duration) -> Option<u32> {
    RECORDED.store(-1, Ordering::SeqCst);
    RECORDING.store(true, Ordering::SeqCst);
    let deadline = Instant::now() + timeout;
    let number = loop {
        let n = RECORDED.load(Ordering::SeqCst);
        if n >= 0 || Instant::now() >= deadline {
            break n;
        }
        thread::sleep(Duration::from_millis(20));
    };
    RECORDING.store(false, Ordering::SeqCst);
    u32::try_from(number).ok()
}

/// Whether the event tap is installed (i.e. Accessibility was granted).
pub fn is_active() -> bool {
    !TAP.load(Ordering::SeqCst).is_null()
}

/// Installs the tap on its own thread, retrying every 2 s until the
/// Accessibility permission allows it. `handler` gets every mouse event and
/// returns whether it should reach other apps. It runs on the tap thread and
/// must return quickly, or macOS disables the tap.
pub fn start(handler: impl Fn(Input, Point) -> bool + Send + Sync + 'static) {
    if HANDLER.set(Box::new(handler)).is_err() {
        return;
    }
    thread::spawn(|| {
        let mask = [
            LEFT_DOWN, LEFT_UP, RIGHT_DOWN, RIGHT_UP, MOUSE_MOVED, LEFT_DRAGGED, RIGHT_DRAGGED,
            OTHER_DOWN, OTHER_UP, OTHER_DRAGGED,
        ]
        .iter()
        .fold(0u64, |m, t| m | 1 << t);

        loop {
            let tap = unsafe {
                CGEventTapCreate(SESSION_EVENT_TAP, HEAD_INSERT, TAP_DEFAULT, mask, callback, ptr::null_mut())
            };
            if tap.is_null() {
                thread::sleep(Duration::from_secs(2));
                continue;
            }
            TAP.store(tap, Ordering::SeqCst);
            eprintln!("event tap: installed");
            unsafe {
                let source = CFMachPortCreateRunLoopSource(kCFAllocatorDefault, tap, 0);
                CFRunLoopAddSource(CFRunLoopGetCurrent(), source.cast(), kCFRunLoopCommonModes);
                CGEventTapEnable(tap, true);
                CFRunLoopRun();
            }
            return;
        }
    });
}

/// Posts a press (`down`) or release of the left or trigger button at `at`,
/// marked so the tap does not hand it to the trigger again.
pub fn post_button(button: Button, down: bool, at: Point) {
    let trigger = TRIGGER_BUTTON.load(Ordering::SeqCst) as u32;
    let (kind, number) = match (button, down) {
        (Button::Left, true) => (LEFT_DOWN, LEFT_BUTTON),
        (Button::Left, false) => (LEFT_UP, LEFT_BUTTON),
        (Button::Middle, true) => (OTHER_DOWN, trigger),
        (Button::Middle, false) => (OTHER_UP, trigger),
        _ => return,
    };
    unsafe {
        let event = CGEventCreateMouseEvent(ptr::null(), kind, CGPoint { x: at.x, y: at.y }, number);
        if event.is_null() {
            return;
        }
        CGEventSetIntegerValueField(event, MOUSE_CLICK_STATE, 1);
        CGEventSetIntegerValueField(event, SOURCE_USER_DATA, REPLAYED);
        CGEventPost(HID_EVENT_TAP, event);
        CFRelease(event);
    }
}

extern "C" fn callback(_proxy: *mut c_void, kind: u32, event: EventRef, _: *mut c_void) -> EventRef {
    if kind == TAP_DISABLED_BY_TIMEOUT || kind == TAP_DISABLED_BY_USER_INPUT {
        let tap = TAP.load(Ordering::SeqCst);
        if !tap.is_null() {
            unsafe { CGEventTapEnable(tap, true) };
        }
        return event;
    }
    if unsafe { CGEventGetIntegerValueField(event, SOURCE_USER_DATA) } == REPLAYED {
        return event;
    }

    if kind == OTHER_DOWN || kind == OTHER_UP {
        let number = unsafe { CGEventGetIntegerValueField(event, MOUSE_BUTTON_NUMBER) };
        if kind == OTHER_DOWN && RECORDING.swap(false, Ordering::SeqCst) {
            RECORDED.store(number, Ordering::SeqCst);
            SWALLOW_UP.store(number, Ordering::SeqCst);
            return ptr::null_mut();
        }
        if kind == OTHER_UP && SWALLOW_UP.compare_exchange(number, -1, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            return ptr::null_mut();
        }
    }

    let other = || {
        if unsafe { CGEventGetIntegerValueField(event, MOUSE_BUTTON_NUMBER) } == TRIGGER_BUTTON.load(Ordering::SeqCst) {
            Button::Middle
        } else {
            Button::Other
        }
    };
    let input = match kind {
        LEFT_DOWN => {
            let three = THREE_FINGER.load(Ordering::SeqCst) && multitouch::finger_count() >= TRIGGER_FINGERS;
            LEFT_IS_THREE_FINGER.store(three, Ordering::SeqCst);
            Input::Down(if three { Button::ThreeFinger } else { Button::Left })
        }
        LEFT_UP => Input::Up(if LEFT_IS_THREE_FINGER.swap(false, Ordering::SeqCst) {
            Button::ThreeFinger
        } else {
            Button::Left
        }),
        RIGHT_DOWN => Input::Down(Button::Right),
        RIGHT_UP => Input::Up(Button::Right),
        OTHER_DOWN => Input::Down(other()),
        OTHER_UP => Input::Up(other()),
        MOUSE_MOVED | LEFT_DRAGGED | RIGHT_DRAGGED | OTHER_DRAGGED => Input::Moved,
        _ => return event,
    };
    let p = unsafe { CGEventGetLocation(event) };
    let Some(handler) = HANDLER.get() else { return event };
    // Never let a panic unwind into CoreGraphics.
    let pass = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handler(input, Point { x: p.x, y: p.y })))
        .unwrap_or(true);
    if pass { event } else { ptr::null_mut() }
}
