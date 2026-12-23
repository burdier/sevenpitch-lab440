//! Each instance gets private anonymous pipes. Polling on the GUI thread never
//! waits for an editor that is booting, moving a window, or going away.
use std::{
    ffi::{OsString, c_void},
    io::{Read, Write},
    os::windows::{ffi::OsStringExt, io::AsRawHandle, process::CommandExt},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, SyncSender},
    thread,
};
type Handle = *mut c_void;
#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetStdHandle(slot: u32, handle: Handle) -> i32;
    fn GetModuleHandleExW(flags: u32, addr: *const (), module: *mut Handle) -> i32;
    fn GetModuleFileNameW(module: Handle, path: *mut u16, n: u32) -> u32;
    fn PeekNamedPipe(
        h: Handle,
        buf: Handle,
        len: u32,
        read: *mut u32,
        available: *mut u32,
        left: *mut u32,
    ) -> i32;
}
pub(super) fn path() -> Option<PathBuf> {
    let mut module = std::ptr::null_mut();
    let mut p = vec![0u16; 32768];
    unsafe {
        // FROM_ADDRESS | UNCHANGED_REFCOUNT. Locate this DLL, never the host EXE.
        if GetModuleHandleExW(6, path as *const (), &mut module) == 0 {
            return None;
        }
        let n = GetModuleFileNameW(module, p.as_mut_ptr(), p.len() as u32) as usize;
        if n == 0 || n >= p.len() {
            return None;
        }
        let editor = PathBuf::from(OsString::from_wide(&p[..n])).with_file_name("Lab440Editor.exe");
        editor.is_file().then_some(editor)
    }
}
fn receive(pipe: &mut (impl Read + AsRawHandle), buf: &mut [u8]) -> Option<usize> {
    let mut n = 0;
    let null = std::ptr::null_mut();
    if unsafe {
        PeekNamedPipe(
            pipe.as_raw_handle(),
            null,
            0,
            null.cast(),
            &mut n,
            null.cast(),
        )
    } == 0
        || (n as usize) < buf.len()
    {
        return None;
    }
    pipe.read_exact(buf).ok()?;
    Some(buf.len())
}
pub(super) struct Channel {
    reader: std::process::ChildStdout,
    sender: Option<SyncSender<[u8; super::bridge::MESSAGE]>>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Channel {
    pub(super) fn send(&self, msg: &[u8; super::bridge::MESSAGE]) -> Result<(), ()> {
        self.sender
            .as_ref()
            .ok_or(())?
            .try_send(*msg)
            .map_err(|_| ())
    }
    pub(super) fn recv(&mut self, buf: &mut [u8]) -> Result<usize, ()> {
        receive(&mut self.reader, buf).ok_or(())
    }
}
impl Drop for Channel {
    fn drop(&mut self) {
        // Editor::drop closes the child first, unblocking any pending WriteFile.
        self.sender.take();
        if let Some(thread) = self.worker.take() {
            let _ = thread.join();
        }
    }
}
pub(super) fn start(parent: u64) -> Option<(Child, Channel)> {
    let mut child = Command::new(path()?)
        .arg(parent.to_string())
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    let reader = child.stdout.take()?;
    let mut out = child.stdin.take()?;
    let (tx, rx) = mpsc::sync_channel::<[u8; super::bridge::MESSAGE]>(2);
    let worker = thread::Builder::new()
        .name("Lab440 GUI pipe".into())
        .spawn(move || {
            for msg in rx {
                if out.write_all(&msg).is_err() {
                    break;
                }
            }
        });
    let Ok(worker) = worker else {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    };
    Some((
        child,
        Channel {
            reader,
            sender: Some(tx),
            worker: Some(worker),
        },
    ))
}
pub(super) struct Remote(std::fs::File, std::fs::File);
impl Remote {
    pub(super) unsafe fn new() -> std::io::Result<Self> {
        use std::os::windows::io::AsHandle;
        let input = std::io::stdin().as_handle().try_clone_to_owned()?;
        let output = std::io::stdout().as_handle().try_clone_to_owned()?;
        // Only the duplicate carries binary control frames. Redirect console
        // diagnostics from GPUI or its dependencies away from the pipe.
        unsafe {
            SetStdHandle(-11i32 as u32, std::io::stderr().as_raw_handle());
        }
        Ok(Self(input.into(), output.into()))
    }
    pub(super) fn recv(&mut self, buf: &mut [u8]) -> Result<usize, ()> {
        receive(&mut self.0, buf).ok_or(())
    }
    pub(super) fn send(&mut self, msg: &[u8]) -> std::io::Result<()> {
        self.1.write_all(msg)
    }
}
