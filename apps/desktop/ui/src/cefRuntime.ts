export type CefRuntimeSnapshot = {
  cef_runtime_active: boolean;
  cef_runtime_required: boolean;
  cef_sdk_configured: boolean;
  enforcement_active: boolean;
  hook_stubs_planned: number;
  user_safe_message: string;
  placeholder_only: boolean;
};

export const cefRuntimeSnapshot: CefRuntimeSnapshot = {
  cef_runtime_active: false,
  cef_runtime_required: true,
  cef_sdk_configured: false,
  enforcement_active: false,
  hook_stubs_planned: 8,
  user_safe_message:
    "CEF runtime enforcement is not active yet. Real Chromium callbacks are not wired in this experimental prototype.",
  placeholder_only: true,
};
