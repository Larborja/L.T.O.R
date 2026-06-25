export type ReadinessStatus = "done" | "partial" | "pending" | "blocked";

export type ReadinessChecklistItem = {
  id: string;
  label: string;
  status: ReadinessStatus;
  detail: string;
};

export type PrototypeMilestone = {
  id: string;
  title: string;
  status: ReadinessStatus;
  summary: string;
};

export const READINESS_STATUS_LABELS: Record<ReadinessStatus, string> = {
  done: "Done",
  partial: "Partial",
  pending: "Pending",
  blocked: "Blocked",
};

export const prototypeReadinessItems: ReadinessChecklistItem[] = [
  {
    id: "policy_defaults",
    label: "Privacy policy defaults",
    status: "done",
    detail: "Standard security level with Tor required and wipe-on-close enabled.",
  },
  {
    id: "tor_status_bridge",
    label: "Tor lifecycle status",
    status: "partial",
    detail: "JSON bridge and UI panel exist; live Tor process supervision is pending.",
  },
  {
    id: "tor_runtime_planning",
    label: "Tor runtime planning",
    status: "partial",
    detail: "Launch scaffold only — no spawn in normal CI or placeholder builds.",
  },
  {
    id: "start_page",
    label: "Tor-gated start page",
    status: "done",
    detail: "Start page explains browsing lock and safe next actions.",
  },
  {
    id: "action_gate",
    label: "Action gate samples",
    status: "partial",
    detail: "Navigation/download decisions are placeholder-only until CEF hooks are wired.",
  },
  {
    id: "cef_runtime",
    label: "CEF runtime",
    status: "blocked",
    detail: "cef_runtime_active is false; Chromium view and enforcement are not active.",
  },
  {
    id: "leak_fixtures",
    label: "Leak-test fixtures",
    status: "partial",
    detail: "Policy/static checks run in CI; runtime leak validation awaits CEF/Tor.",
  },
  {
    id: "new_identity",
    label: "New Identity wipe",
    status: "partial",
    detail: "Session wipe planning placeholder only — no real filesystem deletion yet.",
  },
];

export const prototypeMilestones: PrototypeMilestone[] = [
  {
    id: "visible_local_app",
    title: "Before visible local app",
    status: "partial",
    summary:
      "Native placeholder dashboard and React status panels are available; CEF/Tor runtime still pending.",
  },
  {
    id: "friend_shareable",
    title: "Before friend-shareable build",
    status: "pending",
    summary:
      "Requires local CEF browser window, Tor readiness UX, and clearer onboarding without overclaiming protection.",
  },
  {
    id: "alpha_release",
    title: "Before alpha release",
    status: "pending",
    summary:
      "Requires enforced navigation, storage wipe, Tor supervision, and runtime leak validation.",
  },
  {
    id: "open_source_release",
    title: "Before open-source release",
    status: "pending",
    summary:
      "Requires reproducible builds, documented threat model, and CI that stays honest about placeholder limits.",
  },
];

export function readinessStatusLabel(status: ReadinessStatus): string {
  return READINESS_STATUS_LABELS[status];
}
