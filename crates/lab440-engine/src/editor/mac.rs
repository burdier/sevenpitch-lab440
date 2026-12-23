use std::{
    ffi::{CStr, c_char},
    os::unix::ffi::OsStrExt,
    path::PathBuf,
};
unsafe extern "C" {
    fn lab440_module() -> *const c_char;
    fn lab440_mount(parent: usize) -> usize;
    fn lab440_click(button: usize) -> i32;
    fn lab440_unmount(button: usize);
}
pub(super) fn path() -> Option<PathBuf> {
    let ptr = unsafe { lab440_module() };
    if ptr.is_null() {
        return None;
    }
    let module = std::ffi::OsStr::from_bytes(unsafe { CStr::from_ptr(ptr) }.to_bytes());
    let editor = PathBuf::from(module).with_file_name("Lab440Editor");
    (editor.is_absolute() && editor.is_file()).then_some(editor)
}
pub(super) struct Button(pub usize);
impl Button {
    pub(super) fn new(parent: u64) -> Self {
        Self(unsafe { lab440_mount(parent as usize) })
    }
    pub(super) fn clicked(&self) -> bool {
        unsafe { lab440_click(self.0) != 0 }
    }
}
impl Drop for Button {
    fn drop(&mut self) {
        unsafe { lab440_unmount(self.0) }
    }
}
