#import <Cocoa/Cocoa.h>

namespace ltor_cef {

void request_first_browser_window_close();

bool prepare_macos_application_for_cef_window();

}  // namespace ltor_cef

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
  [NSApplication sharedApplication];
  [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
  static LtorCefAppDelegate* delegate = [[LtorCefAppDelegate alloc] init];
  [NSApp setDelegate:delegate];
  return true;
}

}  // namespace ltor_cef
