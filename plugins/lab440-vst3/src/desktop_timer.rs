//! Dispatch parameter gestures on the same UI thread that mounted the view.
//! A late callback can only look up a weak reference, never a stale view.
use super::{Session, Weak};
use std::{cell::RefCell, collections::HashMap};
thread_local! {
    static ACTIVE:RefCell<HashMap<usize,Weak<Session>>>=RefCell::default();
}
fn tick(id: usize) {
    let session = ACTIVE.with(|s| s.borrow().get(&id).and_then(Weak::upgrade));
    if let Some(session) = session {
        session.tick();
    }
}
pub(super) struct Timer(usize);
impl Timer {
    pub(super) fn start(session: Weak<Session>) -> Option<Self> {
        let id = native::start();
        if id == 0 {
            return None;
        }
        ACTIVE.with(|s| s.borrow_mut().insert(id, session));
        Some(Self(id))
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        ACTIVE.with(|s| s.borrow_mut().remove(&self.0));
        native::stop(self.0);
    }
}
#[cfg(windows)]
mod native {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetTimer(
            window: usize,
            id: usize,
            ms: u32,
            callback: extern "system" fn(usize, u32, usize, u32),
        ) -> usize;
        fn KillTimer(window: usize, id: usize) -> i32;
    }
    extern "system" fn callback(_: usize, _: u32, id: usize, _: u32) {
        super::tick(id)
    }
    pub(super) fn start() -> usize {
        unsafe { SetTimer(0, 0, 16, callback) }
    }
    pub(super) fn stop(id: usize) {
        unsafe {
            KillTimer(0, id);
        }
    }
}
#[cfg(target_os = "macos")]
mod native {
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFRunLoopGetCurrent() -> usize;
        fn CFAbsoluteTimeGetCurrent() -> f64;
        fn CFRunLoopTimerCreate(
            alloc: usize,
            start: f64,
            period: f64,
            flags: usize,
            order: isize,
            callback: extern "C" fn(usize, usize),
            context: usize,
        ) -> usize;
        fn CFRunLoopAddTimer(rl: usize, timer: usize, mode: usize);
        fn CFRunLoopTimerInvalidate(timer: usize);
        fn CFRelease(obj: usize);
        static kCFRunLoopCommonModes: usize;
    }
    extern "C" fn callback(timer: usize, _: usize) {
        super::tick(timer)
    }
    pub(super) fn start() -> usize {
        unsafe {
            let t = CFRunLoopTimerCreate(
                0,
                CFAbsoluteTimeGetCurrent() + 0.016,
                0.016,
                0,
                0,
                callback,
                0,
            );
            if t != 0 {
                CFRunLoopAddTimer(CFRunLoopGetCurrent(), t, kCFRunLoopCommonModes);
            }
            t
        }
    }
    pub(super) fn stop(id: usize) {
        unsafe {
            CFRunLoopTimerInvalidate(id);
            CFRelease(id);
        }
    }
}
