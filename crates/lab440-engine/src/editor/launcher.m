#import <AppKit/AppKit.h>
#import <dlfcn.h>

// Cocoa views cannot be reparented across processes. Keep a native control
// in the host and let GPUI own only the helper's application and event loop.
const char *lab440_module(void) {
    Dl_info info;
    return dladdr((void *)&lab440_module, &info) ? info.dli_fname : NULL;
}
void *lab440_mount(void *parent) {
    NSView *view = (__bridge NSView *)parent;
    NSButton *button = [[NSButton alloc] initWithFrame:view.bounds];
    button.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
    button.title = @"Open Lab 440  •  Circuit, Cables & Bank";
    button.bezelStyle = NSBezelStyleRegularSquare;
    [button setButtonType:NSButtonTypePushOnPushOff];
    [view addSubview:button];
    return (__bridge_retained void *)button;
}
int lab440_click(void *ptr) {
    NSButton *button = (__bridge NSButton *)ptr;
    if (button.state != NSControlStateValueOn) return 0;
    button.state = NSControlStateValueOff;
    return 1;
}
void lab440_unmount(void *ptr) {
    NSButton *button = (__bridge_transfer NSButton *)ptr;
    [button removeFromSuperview];
}
