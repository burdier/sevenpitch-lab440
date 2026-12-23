//! Bridge between the host UI thread and the out-of-process GPUI view.
//! A private inherited socket keeps editor instances separate. No audio or files
//! travel over this channel and the host audio thread never services it.
use crate::State;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(windows)]
mod windows;
pub const WIDTH: u32 = if cfg!(target_os = "macos") { 340 } else { 1100 };
pub const HEIGHT: u32 = if cfg!(target_os = "macos") { 64 } else { 600 };
pub use bridge::*;
mod bridge {
    #[cfg(target_os = "macos")]
    use super::mac::{Button, path};
    #[cfg(windows)]
    use super::windows::{Channel, Remote, path, start};
    use super::*;
    use crate::{PARAMS, STATE_SIZE};
    #[cfg(target_os = "linux")]
    use std::path::PathBuf;
    use std::process::Child;
    #[cfg(unix)]
    use std::{
        os::{
            fd::{FromRawFd, OwnedFd},
            unix::net::UnixDatagram,
        },
        process::{Command, Stdio},
    };
    #[cfg(unix)]
    type Channel = UnixDatagram;
    #[cfg(unix)]
    type Remote = UnixDatagram;
    pub(super) const MESSAGE: usize = STATE_SIZE + 9;
    #[cfg(target_os = "linux")]
    fn path() -> Option<PathBuf> {
        let p = if let Some(p) = std::env::var_os("LAB440_EDITOR") {
            PathBuf::from(p)
        } else {
            PathBuf::from(std::env::var_os("HOME")?).join(".local/lib/sevenpitch/lab440/editor")
        };
        (p.is_absolute() && p.is_file()).then_some(p)
    }
    #[cfg(unix)]
    fn start(parent: u64) -> Option<(Child, Channel)> {
        let (channel, remote) = UnixDatagram::pair().ok()?;
        channel.set_nonblocking(true).ok()?;
        let child = Command::new(path()?)
            .arg(parent.to_string())
            .env_remove("WAYLAND_DISPLAY")
            .env("GPUI_DISABLE_WAYLAND", "1")
            .stdin(Stdio::from(OwnedFd::from(remote)))
            .spawn()
            .ok()?;
        Some((child, channel))
    }
    pub struct Editor {
        #[cfg(target_os = "macos")]
        button: Button,
        #[cfg(target_os = "macos")]
        parent: u64,
        child: Child,
        channel: Channel,
        state: State,
        size: (u32, u32),
        visible: bool,
        dirty: bool,
    }
    impl Editor {
        pub fn available() -> bool {
            path().is_some()
                && (!cfg!(target_os = "linux") || std::env::var_os("DISPLAY").is_some())
        }
        pub fn open(parent: u64, width: u32, height: u32, state: State) -> Option<Self> {
            if parent == 0 {
                return None;
            }
            let (child, channel) = start(parent)?;
            Some(Self {
                #[cfg(target_os = "macos")]
                button: Button::new(parent),
                #[cfg(target_os = "macos")]
                parent,
                child,
                channel,
                state,
                size: (width, height),
                visible: false,
                dirty: true,
            })
        }
        fn send(&mut self) {
            let mut msg = [0u8; MESSAGE];
            msg[0] = self.visible as u8;
            msg[1..5].copy_from_slice(&self.size.0.to_le_bytes());
            msg[5..9].copy_from_slice(&self.size.1.to_le_bytes());
            msg[9..].copy_from_slice(&self.state.encode());
            self.dirty = self.channel.send(&msg).is_err();
        }
        pub fn resize(&mut self, width: u32, height: u32) {
            self.size = (width, height);
            self.send()
        }
        pub fn show(&mut self, visible: bool) {
            self.visible = visible;
            self.send()
        }
        pub fn poll(&mut self, current: State) -> Option<State> {
            #[cfg(target_os = "macos")]
            if self.button.clicked() {
                if matches!(self.child.try_wait(), Ok(Some(_))) {
                    let (child, channel) = start(self.parent)?;
                    self.child = child;
                    self.channel = channel;
                }
                self.visible = true;
                self.dirty = true;
                self.size.0 = self.size.0.wrapping_add(1); // activation serial for the floating window
            }
            let mut next = current;
            let mut pair = [0; STATE_SIZE * 2];
            for _ in 0..64 {
                if self.channel.recv(&mut pair).ok() != Some(pair.len()) {
                    break;
                }
                if let (Some(before), Some(after)) = (
                    State::decode(&pair[..STATE_SIZE]),
                    State::decode(&pair[STATE_SIZE..]),
                ) {
                    merge(&mut next, before, after);
                    self.dirty = true;
                }
            }
            if self.dirty || self.state != next {
                self.state = next;
                self.send()
            }
            (next != current).then_some(next)
        }
    }
    fn merge(target: &mut State, before: State, after: State) {
        if before.get(0) != after.get(0) {
            *target = after;
            return;
        }
        for p in PARAMS.iter().skip(1) {
            if before.get(p.id) != after.get(p.id) {
                target.set(p.id, after.get(p.id))
            }
        }
    }
    impl Drop for Editor {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
    pub struct Peer {
        io: Remote,
        sent: State,
    }
    impl Peer {
        /// # Safety
        /// Only in the dedicated editor process, before anything else reads stdin.
        pub unsafe fn from_parent() -> std::io::Result<Self> {
            #[cfg(unix)]
            let io = {
                let socket = unsafe { UnixDatagram::from_raw_fd(0) };
                socket.set_nonblocking(true)?;
                socket
            };
            #[cfg(windows)]
            let io = unsafe { Remote::new()? };
            Ok(Self {
                io,
                sent: State::default(),
            })
        }
        pub fn update(&mut self, state: &mut State) -> Option<(bool, u32, u32)> {
            let mut last = None;
            let mut msg = [0; MESSAGE];
            for _ in 0..64 {
                if self.io.recv(&mut msg).ok() != Some(MESSAGE) {
                    break;
                }
                if let Some(mut incoming) = State::decode(&msg[9..]) {
                    let base = incoming;
                    merge(&mut incoming, self.sent, *state);
                    self.sent = base;
                    *state = incoming;
                    last = Some((
                        msg[0] != 0,
                        u32::from_le_bytes(msg[1..5].try_into().unwrap()),
                        u32::from_le_bytes(msg[5..9].try_into().unwrap()),
                    ));
                }
            }
            if self.sent != *state {
                let mut msg = [0; STATE_SIZE * 2];
                msg[..STATE_SIZE].copy_from_slice(&self.sent.encode());
                msg[STATE_SIZE..].copy_from_slice(&state.encode());
                if self.io.send(&msg).is_ok() {
                    self.sent = *state
                }
            }
            last
        }
    }
}
