#import <Cocoa/Cocoa.h>
#import <objc/runtime.h>

#include <iostream>

#ifdef LTOR_CEF_LIBCEF_LINKED
#include "include/cef_application_mac.h"
#endif

namespace ltor_cef {

void request_first_browser_window_close();

bool prepare_macos_application_for_cef_window();

}  // namespace ltor_cef

// ---------------------------------------------------------------------------
// CefAppProtocol implementation for Lethe Browser.
// Required by Chromium/CEF: base/mac/scoped_sending_event.h and
// include/cef_application_mac.h. Without this, CEF's CefScopedSendingEvent
// calls -[NSApplication isHandlingSendEvent] and crashes with
// NSInvalidArgumentException.
// See https://github.com/chromiumembedded/cef/blob/master/tests/cefsimple/cefsimple_mac.mm
// and JCEF native/util_mac.mm swizzle pattern.
// ---------------------------------------------------------------------------

@interface LtorCefApplication : NSApplication <CefAppProtocol> {
 @private
  BOOL handlingSendEvent_;
}
@end

@implementation LtorCefApplication

- (BOOL)isHandlingSendEvent {
  return handlingSendEvent_;
}

- (void)setHandlingSendEvent:(BOOL)handlingSendEvent {
  handlingSendEvent_ = handlingSendEvent;
}

- (void)sendEvent:(NSEvent*)event {
#ifdef LTOR_CEF_LIBCEF_LINKED
  CefScopedSendingEvent scopedEvent;
  [super sendEvent:event];
#else
  BOOL wasHandling = handlingSendEvent_;
  handlingSendEvent_ = YES;
  [super sendEvent:event];
  handlingSendEvent_ = wasHandling;
#endif
}

@end

// ---------------------------------------------------------------------------
// Fallback swizzle for NSApplication when principal class is not yet
// LtorCefApplication (e.g., when launched via helper or when Info.plist
// NSPrincipalClass is ignored). Adds CrAppProtocol methods to NSApplication
// via runtime, matching JCEF's util_mac.mm approach.
// ---------------------------------------------------------------------------

static BOOL g_ltor_handling_send_event = NO;

static BOOL ltor_isHandlingSendEvent(id self, SEL _cmd) {
  (void)self;
  (void)_cmd;
  return g_ltor_handling_send_event;
}

static void ltor_setHandlingSendEvent(id self, SEL _cmd, BOOL handling) {
  (void)self;
  (void)_cmd;
  g_ltor_handling_send_event = handling;
}

static void ltor_ensure_swizzle_for_nsapplication() {
  Class cls = objc_getClass("NSApplication");
  if (!cls) {
    return;
  }
  SEL selIs = sel_registerName("isHandlingSendEvent");
  SEL selSet = sel_registerName("setHandlingSendEvent:");
  if (!class_respondsToSelector(cls, selIs)) {
    class_addMethod(cls, selIs, (IMP)ltor_isHandlingSendEvent, "c@:");
  }
  if (!class_respondsToSelector(cls, selSet)) {
    class_addMethod(cls, selSet, (IMP)ltor_setHandlingSendEvent, "v@:c");
  }
  // If NSApplication is already subclassed to LtorCefApplication, no swizzle needed,
  // but adding does not hurt (LtorCefApplication overrides).
}

// ---------------------------------------------------------------------------
// App delegate (termination handling)
// ---------------------------------------------------------------------------

@interface LtorCefAppDelegate : NSObject <NSApplicationDelegate>
@end

@implementation LtorCefAppDelegate

- (NSApplicationTerminateReply)applicationShouldTerminate:(NSApplication*)sender {
  (void)sender;
  ltor_cef::request_first_browser_window_close();
  return NSTerminateCancel;
}

@end

namespace ltor_cef {

bool prepare_macos_application_for_cef_window() {
  ltor_ensure_swizzle_for_nsapplication();

  // Ensure the sharedApplication is created. If Info.plist NSPrincipalClass
  // is LtorCefApplication, this will be LtorCefApplication instance.
  // Otherwise fallback swizzle above ensures NSApplication responds.
  NSApplication* app = [NSApplication sharedApplication];

  // Verify protocol conformance / selector availability for diagnostics.
  BOOL hasIs = [app respondsToSelector:@selector(isHandlingSendEvent)];
  BOOL hasSet = [app respondsToSelector:@selector(setHandlingSendEvent:)];
  std::cout << "mac_app_protocol_ready: " << (hasIs && hasSet ? "true" : "false") << "\n";
  std::cout << "mac_app_class: " << [[app className] UTF8String] << "\n";
  std::cout << "mac_app_is_handling_send_event_supported: " << (hasIs ? "true" : "false") << "\n";
  std::cout.flush();

  if (!hasIs || !hasSet) {
    // Last attempt: force swizzle again after sharedApplication creation
    ltor_ensure_swizzle_for_nsapplication();
    hasIs = [app respondsToSelector:@selector(isHandlingSendEvent)];
    hasSet = [app respondsToSelector:@selector(setHandlingSendEvent:)];
    std::cout << "mac_app_protocol_retry: " << (hasIs && hasSet ? "true" : "false") << "\n";
    std::cout.flush();
  }

  [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
  static LtorCefAppDelegate* delegate = [[LtorCefAppDelegate alloc] init];
  [NSApp setDelegate:delegate];

  // Mark for launcher/runtime log correlation
  std::cout << "cef_lifecycle_run_started: true\n";
  std::cout.flush();
  return hasIs && hasSet;
}

}  // namespace ltor_cef
