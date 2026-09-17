#import <Cocoa/Cocoa.h>
#import <objc/runtime.h>

#include <iostream>

#include "ltor_cef/cef_macos_menu_commands.hpp"
#include "ltor_cef/cef_macos_menu_dispatch.hpp"

#ifdef LTOR_CEF_LIBCEF_LINKED
#include "include/cef_application_mac.h"
#endif

namespace ltor_cef {

void request_first_browser_window_close();

bool prepare_macos_application_for_cef_window();

}  // namespace ltor_cef

// ---------------------------------------------------------------------------
// CefAppProtocol implementation for Lethe Browser.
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
}

// ---------------------------------------------------------------------------
// Menu command target — routes auditable IDs into C++ dispatch / AppKit.
// ---------------------------------------------------------------------------

@interface LtorMacosMenuController : NSObject
- (IBAction)ltorMenuAbout:(id)sender;
- (IBAction)ltorMenuNewTab:(id)sender;
- (IBAction)ltorMenuCloseTab:(id)sender;
- (IBAction)ltorMenuReload:(id)sender;
- (IBAction)ltorMenuStop:(id)sender;
- (IBAction)ltorMenuActualSize:(id)sender;
- (IBAction)ltorMenuZoomIn:(id)sender;
- (IBAction)ltorMenuZoomOut:(id)sender;
- (IBAction)ltorMenuEnterFullScreen:(id)sender;
- (IBAction)ltorMenuBack:(id)sender;
- (IBAction)ltorMenuForward:(id)sender;
- (IBAction)ltorMenuHelpPrivacy:(id)sender;
- (IBAction)ltorMenuHelpHome:(id)sender;
- (BOOL)validateMenuItem:(NSMenuItem*)menuItem;
@end

namespace {
constexpr NSInteger kLtorMenuTagBase = 9100;
}  // namespace

@implementation LtorMacosMenuController

- (void)dispatchCommand:(ltor_cef::MacosMenuCommandId)commandId {
  (void)ltor_cef::dispatch_macos_menu_command(commandId);
}

- (IBAction)ltorMenuAbout:(id)sender {
  (void)sender;
  [NSApp orderFrontStandardAboutPanel:nil];
  std::cout << "macos_menu_command: AboutLetheBrowser\n";
  std::cout.flush();
}

- (IBAction)ltorMenuNewTab:(id)sender {
  (void)sender;
  [self dispatchCommand:ltor_cef::MacosMenuCommandId::NewTab];
}

- (IBAction)ltorMenuCloseTab:(id)sender {
  (void)sender;
  [self dispatchCommand:ltor_cef::MacosMenuCommandId::CloseTab];
}

- (IBAction)ltorMenuReload:(id)sender {
  (void)sender;
  [self dispatchCommand:ltor_cef::MacosMenuCommandId::Reload];
}

- (IBAction)ltorMenuStop:(id)sender {
  (void)sender;
  [self dispatchCommand:ltor_cef::MacosMenuCommandId::Stop];
}

- (IBAction)ltorMenuActualSize:(id)sender {
  (void)sender;
  [self dispatchCommand:ltor_cef::MacosMenuCommandId::ActualSize];
}

- (IBAction)ltorMenuZoomIn:(id)sender {
  (void)sender;
  [self dispatchCommand:ltor_cef::MacosMenuCommandId::ZoomIn];
}

- (IBAction)ltorMenuZoomOut:(id)sender {
  (void)sender;
  [self dispatchCommand:ltor_cef::MacosMenuCommandId::ZoomOut];
}

- (IBAction)ltorMenuEnterFullScreen:(id)sender {
  (void)sender;
  NSWindow* keyWindow = [NSApp keyWindow];
  if (keyWindow) {
    [keyWindow toggleFullScreen:nil];
    std::cout << "macos_menu_command: EnterFullScreen\n";
    std::cout.flush();
  }
}

- (IBAction)ltorMenuBack:(id)sender {
  (void)sender;
  [self dispatchCommand:ltor_cef::MacosMenuCommandId::Back];
}

- (IBAction)ltorMenuForward:(id)sender {
  (void)sender;
  [self dispatchCommand:ltor_cef::MacosMenuCommandId::Forward];
}

- (IBAction)ltorMenuHelpPrivacy:(id)sender {
  (void)sender;
  NSAlert* alert = [[NSAlert alloc] init];
  [alert setAlertStyle:NSAlertStyleInformational];
  [alert setMessageText:@"Privacy & Safety Information"];
  [alert setInformativeText:
      @"Lethe Browser is an experimental private alpha.\n\n"
       "External browsing is intended to use bundled Tor when readiness gates pass.\n\n"
       "This does not guarantee anonymity.\n"
       "This does not guarantee leak-proof browsing.\n"
       "Not intended for high-risk browsing.\n"
       "Not official Tor Browser.\n"
       "Not production ready.\n\n"
       "No VPN. No ad-blocking claim."];
  [alert addButtonWithTitle:@"OK"];
  [alert runModal];
  std::cout << "macos_menu_command: HelpPrivacySafety\n";
  std::cout.flush();
}

- (IBAction)ltorMenuHelpHome:(id)sender {
  (void)sender;
  [self dispatchCommand:ltor_cef::MacosMenuCommandId::HelpLetheHome];
}

- (BOOL)validateMenuItem:(NSMenuItem*)menuItem {
  const NSInteger tag = [menuItem tag];
  if (tag < kLtorMenuTagBase) {
    return YES;
  }
  const auto commandId =
      static_cast<ltor_cef::MacosMenuCommandId>(tag - kLtorMenuTagBase);
  return ltor_cef::macos_menu_command_is_enabled(commandId) ? YES : NO;
}

@end

@interface LtorCefAppDelegate : NSObject <NSApplicationDelegate>
@end

@implementation LtorCefAppDelegate

- (NSApplicationTerminateReply)applicationShouldTerminate:(NSApplication*)sender {
  (void)sender;
  ltor_cef::request_first_browser_window_close();
  return NSTerminateCancel;
}

@end

/// Remove AppKit-injected Edit items that can invoke OS services outside Lethe's
/// Tor/SOCKS/CEF proxy boundary. Keep local Emoji & Symbols (character palette).
static void StripOsEditMenuInjections(NSMenu* editMenu) {
  if (!editMenu) {
    return;
  }
  SEL startDictation = NSSelectorFromString(@"startDictation:");
  NSMutableArray<NSMenuItem*>* toRemove = [NSMutableArray array];
  for (NSMenuItem* item in [editMenu itemArray]) {
    if ([item isSeparatorItem]) {
      continue;
    }
    NSString* title = [item title] ?: @"";
    NSString* titleLower = [title lowercaseString];
    SEL action = [item action];
    const BOOL isEmojiSymbols =
        (action == @selector(orderFrontCharacterPalette:)) ||
        ([titleLower containsString:@"emoji"] && [titleLower containsString:@"symbol"]);
    if (isEmojiSymbols) {
      continue;  // local macOS character palette — retain
    }
    const BOOL isWritingTools = [titleLower containsString:@"writing tools"];
    const BOOL isAutoFill = [titleLower containsString:@"autofill"] ||
                            [titleLower containsString:@"auto-fill"] ||
                            [titleLower containsString:@"auto fill"];
    const BOOL isDictation =
        (action != nil && action == startDictation) || [titleLower containsString:@"dictation"];
    if (isWritingTools || isAutoFill || isDictation) {
      [toRemove addObject:item];
    }
  }
  for (NSMenuItem* item in toRemove) {
    [editMenu removeItem:item];
  }
  // Drop trailing/duplicate separators left after removals.
  for (NSInteger i = (NSInteger)[editMenu numberOfItems] - 1; i >= 0; --i) {
    NSMenuItem* item = [editMenu itemAtIndex:i];
    if (![item isSeparatorItem]) {
      continue;
    }
    if (i == 0 || i == (NSInteger)[editMenu numberOfItems] - 1) {
      [editMenu removeItemAtIndex:i];
      continue;
    }
    if ([[editMenu itemAtIndex:i - 1] isSeparatorItem]) {
      [editMenu removeItemAtIndex:i];
    }
  }
}

@interface LtorEditMenuPrivacyDelegate : NSObject <NSMenuDelegate>
@end

@implementation LtorEditMenuPrivacyDelegate
- (void)menuNeedsUpdate:(NSMenu*)menu {
  StripOsEditMenuInjections(menu);
}
@end

namespace {

NSInteger TagForCommand(ltor_cef::MacosMenuCommandId id) {
  return kLtorMenuTagBase + static_cast<NSInteger>(id);
}

NSMenuItem* MakeBrowserItem(NSString* title,
                            SEL action,
                            NSString* key,
                            ltor_cef::MacosMenuCommandId commandId,
                            id target,
                            NSEventModifierFlags modifiers = 0) {
  NSMenuItem* item = [[NSMenuItem alloc] initWithTitle:title
                                                action:action
                                         keyEquivalent:(key ?: @"")];
  [item setTarget:target];
  [item setTag:TagForCommand(commandId)];
  if (modifiers != 0) {
    [item setKeyEquivalentModifierMask:modifiers];
  }
  return item;
}

NSMenuItem* MakeFirstResponderItem(NSString* title, SEL action, NSString* key,
                                   NSEventModifierFlags modifiers = 0) {
  NSMenuItem* item = [[NSMenuItem alloc] initWithTitle:title
                                                action:action
                                         keyEquivalent:(key ?: @"")];
  if (modifiers != 0) {
    [item setKeyEquivalentModifierMask:modifiers];
  }
  return item;
}

void InstallLetheNativeMainMenu(LtorMacosMenuController* menuController) {
  NSString* appName = [[NSBundle mainBundle] objectForInfoDictionaryKey:@"CFBundleName"];
  if (!appName || [appName length] == 0) {
    appName = @"Lethe Browser";
  }

  NSMenu* mainMenu = [[NSMenu alloc] initWithTitle:@"MainMenu"];

  // --- Application menu ---
  NSMenuItem* appMenuItem = [[NSMenuItem alloc] init];
  NSMenu* appMenu = [[NSMenu alloc] initWithTitle:appName];
  [appMenu addItem:MakeBrowserItem(@"About Lethe Browser", @selector(ltorMenuAbout:), @"",
                                   ltor_cef::MacosMenuCommandId::AboutLetheBrowser,
                                   menuController)];
  [appMenu addItem:[NSMenuItem separatorItem]];
  NSMenuItem* servicesItem =
      [[NSMenuItem alloc] initWithTitle:@"Services" action:nil keyEquivalent:@""];
  NSMenu* servicesMenu = [[NSMenu alloc] initWithTitle:@"Services"];
  [servicesItem setSubmenu:servicesMenu];
  [appMenu addItem:servicesItem];
  [NSApp setServicesMenu:servicesMenu];
  [appMenu addItem:[NSMenuItem separatorItem]];
  NSMenuItem* hideItem =
      [[NSMenuItem alloc] initWithTitle:[NSString stringWithFormat:@"Hide %@", appName]
                                 action:@selector(hide:)
                          keyEquivalent:@"h"];
  [appMenu addItem:hideItem];
  NSMenuItem* hideOthers =
      [[NSMenuItem alloc] initWithTitle:@"Hide Others"
                                 action:@selector(hideOtherApplications:)
                          keyEquivalent:@"h"];
  [hideOthers setKeyEquivalentModifierMask:NSEventModifierFlagCommand | NSEventModifierFlagOption];
  [appMenu addItem:hideOthers];
  [appMenu addItem:[[NSMenuItem alloc] initWithTitle:@"Show All"
                                              action:@selector(unhideAllApplications:)
                                       keyEquivalent:@""]];
  [appMenu addItem:[NSMenuItem separatorItem]];
  NSMenuItem* quitItem =
      [[NSMenuItem alloc] initWithTitle:[NSString stringWithFormat:@"Quit %@", appName]
                                 action:@selector(terminate:)
                          keyEquivalent:@"q"];
  [appMenu addItem:quitItem];
  [appMenuItem setSubmenu:appMenu];
  [mainMenu addItem:appMenuItem];

  // --- File ---
  NSMenuItem* fileMenuItem = [[NSMenuItem alloc] init];
  NSMenu* fileMenu = [[NSMenu alloc] initWithTitle:@"File"];
  [fileMenu addItem:MakeBrowserItem(@"New Tab", @selector(ltorMenuNewTab:), @"t",
                                    ltor_cef::MacosMenuCommandId::NewTab,
                                    menuController)];
  [fileMenu addItem:[NSMenuItem separatorItem]];
  [fileMenu addItem:MakeBrowserItem(@"Close Tab", @selector(ltorMenuCloseTab:), @"w",
                                    ltor_cef::MacosMenuCommandId::CloseTab,
                                    menuController)];
  // New Window intentionally omitted (deferred — no proven safe multi-window path).
  // Settings intentionally omitted (no real settings UI).
  [fileMenuItem setSubmenu:fileMenu];
  [mainMenu addItem:fileMenuItem];

  // --- Edit (AppKit first responder; required for CEF/native text fields) ---
  // Explicit Lethe items only: Undo/Redo/Cut/Copy/Paste/Delete/Select All.
  // AppKit may later inject Writing Tools / AutoFill / Dictation / Emoji & Symbols.
  // Privacy posture: suppress OS Writing Tools, AutoFill, and Dictation (can leave
  // Lethe's Tor/proxy boundary). Keep Emoji & Symbols (local character palette).
  NSMenuItem* editMenuItem = [[NSMenuItem alloc] init];
  NSMenu* editMenu = [[NSMenu alloc] initWithTitle:@"Edit"];
  if ([editMenu respondsToSelector:@selector(setAutomaticallyInsertsWritingToolsItems:)]) {
    [(id)editMenu setAutomaticallyInsertsWritingToolsItems:NO];
  }
  [editMenu addItem:MakeFirstResponderItem(@"Undo", @selector(undo:), @"z")];
  [editMenu addItem:MakeFirstResponderItem(@"Redo", @selector(redo:), @"z",
                                           NSEventModifierFlagCommand | NSEventModifierFlagShift)];
  [editMenu addItem:[NSMenuItem separatorItem]];
  [editMenu addItem:MakeFirstResponderItem(@"Cut", @selector(cut:), @"x")];
  [editMenu addItem:MakeFirstResponderItem(@"Copy", @selector(copy:), @"c")];
  [editMenu addItem:MakeFirstResponderItem(@"Paste", @selector(paste:), @"v")];
  [editMenu addItem:MakeFirstResponderItem(@"Delete", @selector(delete:), @"")];
  [editMenu addItem:[NSMenuItem separatorItem]];
  [editMenu addItem:MakeFirstResponderItem(@"Select All", @selector(selectAll:), @"a")];
  static LtorEditMenuPrivacyDelegate* editDelegate = [[LtorEditMenuPrivacyDelegate alloc] init];
  [editMenu setDelegate:editDelegate];
  [editMenuItem setSubmenu:editMenu];
  [mainMenu addItem:editMenuItem];
  // AppKit often injects after main-menu install; strip once the run loop settles.
  dispatch_async(dispatch_get_main_queue(), ^{
    StripOsEditMenuInjections(editMenu);
  });
  dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(0.5 * NSEC_PER_SEC)),
                 dispatch_get_main_queue(), ^{
                   StripOsEditMenuInjections(editMenu);
                 });

  // --- View ---
  NSMenuItem* viewMenuItem = [[NSMenuItem alloc] init];
  NSMenu* viewMenu = [[NSMenu alloc] initWithTitle:@"View"];
  [viewMenu addItem:MakeBrowserItem(@"Reload", @selector(ltorMenuReload:), @"r",
                                    ltor_cef::MacosMenuCommandId::Reload,
                                    menuController)];
  [viewMenu addItem:MakeBrowserItem(@"Stop", @selector(ltorMenuStop:), @".",
                                    ltor_cef::MacosMenuCommandId::Stop,
                                    menuController)];
  [viewMenu addItem:[NSMenuItem separatorItem]];
  [viewMenu addItem:MakeBrowserItem(@"Actual Size", @selector(ltorMenuActualSize:), @"0",
                                    ltor_cef::MacosMenuCommandId::ActualSize,
                                    menuController)];
  [viewMenu addItem:MakeBrowserItem(@"Zoom In", @selector(ltorMenuZoomIn:), @"=",
                                    ltor_cef::MacosMenuCommandId::ZoomIn,
                                    menuController)];
  [viewMenu addItem:MakeBrowserItem(@"Zoom Out", @selector(ltorMenuZoomOut:), @"-",
                                    ltor_cef::MacosMenuCommandId::ZoomOut,
                                    menuController)];
  [viewMenu addItem:[NSMenuItem separatorItem]];
  [viewMenu
      addItem:MakeBrowserItem(@"Enter Full Screen", @selector(ltorMenuEnterFullScreen:), @"f",
                              ltor_cef::MacosMenuCommandId::EnterFullScreen,
                              menuController,
                              NSEventModifierFlagCommand | NSEventModifierFlagControl)];
  [viewMenuItem setSubmenu:viewMenu];
  [mainMenu addItem:viewMenuItem];

  // --- History (current-tab navigation only; no persistent history DB) ---
  NSMenuItem* historyMenuItem = [[NSMenuItem alloc] init];
  NSMenu* historyMenu = [[NSMenu alloc] initWithTitle:@"History"];
  [historyMenu addItem:MakeBrowserItem(@"Back", @selector(ltorMenuBack:), @"[",
                                       ltor_cef::MacosMenuCommandId::Back,
                                       menuController)];
  [historyMenu
      addItem:MakeBrowserItem(@"Forward", @selector(ltorMenuForward:), @"]",
                              ltor_cef::MacosMenuCommandId::Forward,
                              menuController)];
  [historyMenuItem setSubmenu:historyMenu];
  [mainMenu addItem:historyMenuItem];

  // --- Window ---
  NSMenuItem* windowMenuItem = [[NSMenuItem alloc] init];
  NSMenu* windowMenu = [[NSMenu alloc] initWithTitle:@"Window"];
  [windowMenu addItem:[[NSMenuItem alloc] initWithTitle:@"Minimize"
                                                 action:@selector(performMiniaturize:)
                                          keyEquivalent:@"m"]];
  [windowMenu addItem:[[NSMenuItem alloc] initWithTitle:@"Zoom"
                                                 action:@selector(performZoom:)
                                          keyEquivalent:@""]];
  [windowMenu addItem:[NSMenuItem separatorItem]];
  [windowMenu addItem:[[NSMenuItem alloc] initWithTitle:@"Bring All to Front"
                                                 action:@selector(arrangeInFront:)
                                          keyEquivalent:@""]];
  [windowMenuItem setSubmenu:windowMenu];
  [mainMenu addItem:windowMenuItem];
  [NSApp setWindowsMenu:windowMenu];

  // --- Help ---
  NSMenuItem* helpMenuItem = [[NSMenuItem alloc] init];
  NSMenu* helpMenu = [[NSMenu alloc] initWithTitle:@"Help"];
  [helpMenu
      addItem:MakeBrowserItem(@"Privacy & Safety Information…", @selector(ltorMenuHelpPrivacy:), @"",
                              ltor_cef::MacosMenuCommandId::HelpPrivacySafety,
                              menuController)];
  [helpMenu
      addItem:MakeBrowserItem(@"Lethe Browser Home", @selector(ltorMenuHelpHome:), @"",
                              ltor_cef::MacosMenuCommandId::HelpLetheHome,
                              menuController)];
  [helpMenuItem setSubmenu:helpMenu];
  [mainMenu addItem:helpMenuItem];
  [NSApp setHelpMenu:helpMenu];

  [NSApp setMainMenu:mainMenu];

  std::cout << "macos_native_menu_bar_installed: true\n";
  std::cout << "macos_menu_top_level: Lethe Browser,File,Edit,View,History,Window,Help\n";
  std::cout << "macos_menu_settings_item: omitted\n";
  std::cout << "macos_menu_new_window_item: deferred\n";
  std::cout << "macos_menu_bookmarks: omitted\n";
  std::cout << "macos_menu_new_tab_target: " << ltor_cef::macos_menu_new_tab_target_url() << "\n";
  std::cout << "mac_edit_menu_installed: true\n";
  std::cout << "clipboard_edit_menu_ready: true\n";
  std::cout << "macos_edit_os_writing_tools: suppressed\n";
  std::cout << "macos_edit_os_autofill: suppressed\n";
  std::cout << "macos_edit_os_dictation: suppressed\n";
  std::cout << "macos_edit_os_emoji_symbols: retained\n";
  std::cout.flush();
}

}  // namespace

namespace ltor_cef {

bool prepare_macos_application_for_cef_window() {
  ltor_ensure_swizzle_for_nsapplication();

  // Prefer AppKit not inserting Dictation into Edit (unsupported but widely used key).
  // Do NOT set NSDisabledCharacterPaletteMenuItem — Emoji & Symbols stays available.
  [[NSUserDefaults standardUserDefaults] setBool:YES forKey:@"NSDisabledDictationMenuItem"];

  NSApplication* app = [NSApplication sharedApplication];

  BOOL hasIs = [app respondsToSelector:@selector(isHandlingSendEvent)];
  BOOL hasSet = [app respondsToSelector:@selector(setHandlingSendEvent:)];
  std::cout << "mac_app_protocol_ready: " << (hasIs && hasSet ? "true" : "false") << "\n";
  std::cout << "mac_app_class: " << [[app className] UTF8String] << "\n";
  std::cout << "mac_app_is_handling_send_event_supported: " << (hasIs ? "true" : "false") << "\n";
  std::cout.flush();

  if (!hasIs || !hasSet) {
    ltor_ensure_swizzle_for_nsapplication();
    hasIs = [app respondsToSelector:@selector(isHandlingSendEvent)];
    hasSet = [app respondsToSelector:@selector(setHandlingSendEvent:)];
    std::cout << "mac_app_protocol_retry: " << (hasIs && hasSet ? "true" : "false") << "\n";
    std::cout.flush();
  }

  [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
  static LtorCefAppDelegate* delegate = [[LtorCefAppDelegate alloc] init];
  [NSApp setDelegate:delegate];

  static LtorMacosMenuController* menuController = [[LtorMacosMenuController alloc] init];
  InstallLetheNativeMainMenu(menuController);

  std::cout << "cef_lifecycle_run_started: true\n";
  std::cout.flush();
  return hasIs && hasSet;
}

}  // namespace ltor_cef
