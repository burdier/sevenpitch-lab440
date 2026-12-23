//! The host owns the small launcher view. GPUI owns a separate resizable
//! Cocoa window and never changes NSApp or the host's application delegate.
pub struct Embed(Option<(bool, u32)>);
impl Embed {
    pub fn attach(_: u64, _: &str) -> Option<Self> {
        Some(Self(None))
    }
    pub fn update(&mut self, (visible, serial, _): (bool, u32, u32), app: &gpui::App) {
        if self.0 == Some((visible, serial)) {
            return;
        }
        self.0 = Some((visible, serial));
        if visible {
            app.activate(true)
        } else {
            app.hide()
        }
    }
}
