#import <Cocoa/Cocoa.h>

namespace ltor_cef {

bool prepare_macos_application_for_cef_window() {
  [NSApplication sharedApplication];
  [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
  return true;
}

}  // namespace ltor_cef
