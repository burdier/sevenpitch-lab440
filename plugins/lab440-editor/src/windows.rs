//! GPUI creates the HWND. Only change its parent and bounds, on the owning thread.
#[link(name = "user32")]
unsafe extern "system" {
    fn GetWindowLongPtrW(h: isize, index: i32) -> isize;
    fn SetWindowLongPtrW(h: isize, index: i32, flags: isize) -> isize;
    fn SetParent(child: isize, parent: isize) -> isize;
    fn GetParent(child: isize) -> isize;
    fn SetWindowPos(h: isize, after: isize, x: i32, y: i32, w: i32, height: i32, flags: u32)
    -> i32;
}
pub struct Embed {
    hwnd: isize,
    last: Option<(bool, u32, u32)>,
}
impl Embed {
    pub fn attach(parent: u64, hwnd: isize) -> Option<Self> {
        unsafe {
            let style = GetWindowLongPtrW(hwnd, -16);
            // WS_CHILD, no WS_POPUP or top-level frame.
            SetWindowLongPtrW(hwnd, -16, (style & !0x80cf0000isize) | 0x40000000);
            SetParent(hwnd, parent as isize);
            if GetParent(hwnd) != parent as isize {
                return None;
            }
        }
        Some(Self { hwnd, last: None })
    }
    pub fn update(&mut self, bounds: (bool, u32, u32)) {
        if self.last == Some(bounds) {
            return;
        }
        let (show, w, h) = bounds;
        let flags = 0x34 | if show { 0x40 } else { 0x80 }; // no z-order/activation, refresh frame
        if unsafe { SetWindowPos(self.hwnd, 0, 0, 0, w as i32, h as i32, flags) } != 0 {
            self.last = Some(bounds);
        }
    }
}
