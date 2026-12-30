//! How many fingers rest on the trackpad, from Apple's private
//! `MultitouchSupport.framework`, loaded at runtime with `dlopen` (private
//! frameworks are not in the SDK, so they cannot be linked at build time).
//! Used to tell a three-finger click from an ordinary one.
//!
//! Struct layout and touch states follow the reverse-engineered headers used
//! by MiddleClick and OpenMultitouchSupport.

use std::{
    ffi::{c_void, CStr},
    os::raw::c_int,
    slice,
    sync::atomic::{AtomicUsize, Ordering},
};

use core_foundation_sys::array::{CFArrayGetCount, CFArrayGetValueAtIndex, CFArrayRef};

use crate::dl::Library;

#[repr(C)]
#[derive(Clone, Copy)]
struct MtPoint {
    x: f32,
    y: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MtReadout {
    pos: MtPoint,
    vel: MtPoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Finger {
    frame: c_int,
    timestamp: f64,
    identifier: c_int,
    state: c_int,
    finger_id: c_int,
    hand_id: c_int,
    /// 0..1, origin bottom-left.
    normalized: MtReadout,
    size: f32,
    zero1: c_int,
    angle: f32,
    major_axis: f32,
    minor_axis: f32,
    mm: MtReadout,
    zero2: [c_int; 2],
    unk2: f32,
}

const _: () = assert!(std::mem::size_of::<Finger>() == 96);

// MTTouchState: 3 = MakeTouch, 4 = Touching. Hover/linger/break are ignored.
const STATE_MAKE_TOUCH: c_int = 3;
const STATE_TOUCHING: c_int = 4;

type MtDeviceRef = *mut c_void;
type ContactCallback = extern "C" fn(MtDeviceRef, *const Finger, c_int, f64, c_int) -> c_int;
type CreateListFn = unsafe extern "C" fn() -> CFArrayRef;
type RegisterFn = unsafe extern "C" fn(MtDeviceRef, ContactCallback);
type StartFn = unsafe extern "C" fn(MtDeviceRef, c_int);

const FRAMEWORK: &CStr =
    c"/System/Library/PrivateFrameworks/MultitouchSupport.framework/MultitouchSupport";

/// Fingers on the trackpad in its latest frame. A trackpad sends an empty
/// frame when the last finger lifts, so this returns to 0.
static FINGERS: AtomicUsize = AtomicUsize::new(0);

extern "C" fn on_contacts(_device: MtDeviceRef, fingers: *const Finger, count: c_int, _: f64, _: c_int) -> c_int {
    let fingers = if fingers.is_null() || count <= 0 {
        &[][..]
    } else {
        unsafe { slice::from_raw_parts(fingers, count as usize) }
    };
    let touching = fingers.iter().filter(|f| matches!(f.state, STATE_MAKE_TOUCH | STATE_TOUCHING)).count();
    FINGERS.store(touching, Ordering::SeqCst);
    0
}

/// Fingers on the trackpad right now.
pub fn finger_count() -> usize {
    FINGERS.load(Ordering::SeqCst)
}

/// Starts listening on every trackpad. Returns the number of trackpads found.
/// Call once.
pub fn start() -> Result<usize, String> {
    let lib = Library::open(FRAMEWORK)?;
    unsafe {
        let create_list: CreateListFn = lib.symbol(c"MTDeviceCreateList")?;
        let register: RegisterFn = lib.symbol(c"MTRegisterContactFrameCallback")?;
        let start_device: StartFn = lib.symbol(c"MTDeviceStart")?;

        // The list is intentionally never released: devices must stay alive.
        let devices = create_list();
        if devices.is_null() {
            return Err("no multitouch devices".into());
        }
        let count = CFArrayGetCount(devices);
        for i in 0..count {
            let device = CFArrayGetValueAtIndex(devices, i) as MtDeviceRef;
            register(device, on_contacts);
            start_device(device, 0);
        }
        Ok(count as usize)
    }
}
