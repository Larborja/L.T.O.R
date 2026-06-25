import { cefRuntimeSnapshot } from "./cefRuntime";
import {
  actionGateSampleSnapshot,
  enforcementStateDisplayLabel,
  enforcementStateSnapshot,
} from "./enforcementState";
import { newIdentitySnapshot, newIdentityStateLabel, type NewIdentityState } from "./newIdentity";
import { policySummarySnapshot } from "./policySummary";
import {
  prototypeMilestones,
  prototypeReadinessItems,
  readinessStatusLabel,
} from "./readinessChecklist";
import {
  startPageBrowsingLabel,
  startPageDisplayLabel,
  startPageSnapshot,
} from "./startPage";
import {
  torRuntimeDisplayLabel,
  torRuntimeSnapshot,
} from "./torRuntime";
import {
  torStatusDisplayLabel,
  torStatusSnapshot,
  torStatusTone,
} from "./torStatus";

type StatusDashboardProps = {
  newIdentityState: NewIdentityState;
};

export function StatusDashboard({ newIdentityState }: StatusDashboardProps) {
  const torTone = torStatusTone(torStatusSnapshot);

  return (
    <section className="status-dashboard" aria-label="Prototype status dashboard">
      <header className="status-dashboard-header">
        <div>
          <h2>Prototype status dashboard</h2>
          <p>
            Experimental prototype with static summaries only. Tor-first routing is
            pending and browsing is locked until Tor is ready. This build does not
            guarantee anonymity.
          </p>
        </div>
        <div className="status-strip" aria-label="Quick status">
          <div className="status-pill">
            <span className={`status-dot status-dot-${torTone}`} />
            <span className="status-label">Tor</span>
            <strong>{torStatusDisplayLabel(torStatusSnapshot.tor_status)}</strong>
          </div>
          <div className="status-pill">
            <span
              className={`status-dot status-dot-${startPageSnapshot.browsing_locked ? "waiting" : "ready"}`}
            />
            <span className="status-label">Browsing</span>
            <strong>{startPageSnapshot.browsing_locked ? "Locked" : "Ready"}</strong>
          </div>
          <div className="status-pill">
            <span className="status-dot status-dot-blocked" />
            <span className="status-label">CEF</span>
            <strong>{cefRuntimeSnapshot.cef_runtime_active ? "Active" : "Inactive"}</strong>
          </div>
        </div>
      </header>

      <div className="status-dashboard-grid">
        <article className="status-panel" aria-label="Tor lifecycle status">
          <h3>Tor lifecycle</h3>
          <p>{torStatusSnapshot.user_safe_message}</p>
          <dl className="status-panel-details">
            <div>
              <dt>Status</dt>
              <dd>{torStatusDisplayLabel(torStatusSnapshot.tor_status)}</dd>
            </div>
            <div>
              <dt>Bootstrap</dt>
              <dd>
                {torStatusSnapshot.bootstrap_percent}% ({torStatusSnapshot.bootstrap_phase})
              </dd>
            </div>
            <div>
              <dt>SOCKS</dt>
              <dd>
                {torStatusSnapshot.socks_host}:{torStatusSnapshot.socks_port}
              </dd>
            </div>
            <div>
              <dt>Can browse</dt>
              <dd>{torStatusSnapshot.can_browse ? "yes" : "no"}</dd>
            </div>
          </dl>
          {!torStatusSnapshot.can_browse ? (
            <p className="status-panel-lock">Browsing locked until Tor is ready.</p>
          ) : null}
        </article>

        <article className="status-panel" aria-label="Tor runtime planning">
          <h3>Tor runtime planning</h3>
          <p>{torRuntimeSnapshot.user_safe_message}</p>
          <dl className="status-panel-details">
            <div>
              <dt>Launch phase</dt>
              <dd>{torRuntimeDisplayLabel(torRuntimeSnapshot.launch_phase)}</dd>
            </div>
            <div>
              <dt>Reason</dt>
              <dd>{torRuntimeSnapshot.internal_reason_code}</dd>
            </div>
            <div>
              <dt>Binary configured</dt>
              <dd>{torRuntimeSnapshot.tor_binary_configured ? "yes" : "no"}</dd>
            </div>
            <div>
              <dt>Process id</dt>
              <dd>{torRuntimeSnapshot.process_id_present ? "present" : "none"}</dd>
            </div>
          </dl>
        </article>

        <article className="status-panel" aria-label="CEF runtime status">
          <h3>CEF runtime</h3>
          <p>{cefRuntimeSnapshot.user_safe_message}</p>
          <dl className="status-panel-details">
            <div>
              <dt>cef_runtime_active</dt>
              <dd>{cefRuntimeSnapshot.cef_runtime_active ? "true" : "false"}</dd>
            </div>
            <div>
              <dt>SDK configured</dt>
              <dd>{cefRuntimeSnapshot.cef_sdk_configured ? "yes" : "no"}</dd>
            </div>
            <div>
              <dt>Enforcement</dt>
              <dd>{cefRuntimeSnapshot.enforcement_active ? "active" : "not active"}</dd>
            </div>
            <div>
              <dt>Hook stubs</dt>
              <dd>{cefRuntimeSnapshot.hook_stubs_planned} planned</dd>
            </div>
          </dl>
        </article>

        <article className="status-panel" aria-label="Start page and browsing lock">
          <h3>{startPageSnapshot.user_facing_title}</h3>
          <p>{startPageSnapshot.user_facing_message}</p>
          <p className="status-panel-lock">{startPageBrowsingLabel(startPageSnapshot)}</p>
          <dl className="status-panel-details">
            <div>
              <dt>Page state</dt>
              <dd>{startPageDisplayLabel(startPageSnapshot.page_state)}</dd>
            </div>
            <div>
              <dt>Primary action</dt>
              <dd>{startPageSnapshot.primary_action_label}</dd>
            </div>
            <div>
              <dt>Secondary action</dt>
              <dd>{startPageSnapshot.secondary_action_label}</dd>
            </div>
          </dl>
        </article>

        <article className="status-panel" aria-label="Security level and privacy defaults">
          <h3>Security &amp; privacy defaults</h3>
          <p>{policySummarySnapshot.privacy_disclaimer}</p>
          <dl className="status-panel-details">
            <div>
              <dt>Security level</dt>
              <dd>{policySummarySnapshot.security_level}</dd>
            </div>
            <div>
              <dt>Tor required</dt>
              <dd>{policySummarySnapshot.tor_required ? "yes" : "no"}</dd>
            </div>
            <div>
              <dt>Wipe on close</dt>
              <dd>{policySummarySnapshot.wipe_on_close ? "yes" : "no"}</dd>
            </div>
            <div>
              <dt>WebRTC / telemetry</dt>
              <dd>
                {policySummarySnapshot.webrtc_enabled ? "on" : "off"} /{" "}
                {policySummarySnapshot.telemetry_enabled ? "on" : "off"}
              </dd>
            </div>
          </dl>
        </article>

        <article className="status-panel" aria-label="Enforcement state">
          <h3>Enforcement state</h3>
          <p>{enforcementStateSnapshot.user_safe_message}</p>
          <dl className="status-panel-details">
            <div>
              <dt>State</dt>
              <dd>
                {enforcementStateDisplayLabel(enforcementStateSnapshot.enforcement_state)}
              </dd>
            </div>
            <div>
              <dt>Navigate</dt>
              <dd>{enforcementStateSnapshot.can_navigate ? "yes" : "no"}</dd>
            </div>
            <div>
              <dt>Download</dt>
              <dd>{enforcementStateSnapshot.can_download ? "yes" : "no"}</dd>
            </div>
            <div>
              <dt>New Identity</dt>
              <dd>
                {enforcementStateSnapshot.new_identity_allowed ? "allowed" : "blocked"}
              </dd>
            </div>
          </dl>
        </article>

        <article className="status-panel" aria-label="Action gate navigation sample">
          <h3>Action gate sample</h3>
          <p>
            HTTPS navigation to https://example.com is{" "}
            {actionGateSampleSnapshot.sample_navigation_https_decision} (
            {actionGateSampleSnapshot.sample_navigation_https_reason}).
          </p>
          <dl className="status-panel-details">
            <div>
              <dt>HTTPS decision</dt>
              <dd>
                {actionGateSampleSnapshot.sample_navigation_https_decision} /{" "}
                {actionGateSampleSnapshot.sample_navigation_https_reason}
              </dd>
            </div>
            <div>
              <dt>File URL decision</dt>
              <dd>
                {actionGateSampleSnapshot.sample_navigation_file_decision} /{" "}
                {actionGateSampleSnapshot.sample_navigation_file_reason}
              </dd>
            </div>
            <div>
              <dt>Download decision</dt>
              <dd>{actionGateSampleSnapshot.sample_download_decision}</dd>
            </div>
            <div>
              <dt>New Identity decision</dt>
              <dd>{actionGateSampleSnapshot.sample_new_identity_decision}</dd>
            </div>
          </dl>
        </article>

        <article className="status-panel" aria-label="New Identity and session wipe">
          <h3>New Identity</h3>
          <p>{newIdentitySnapshot.user_safe_warning}</p>
          <p className="status-panel-note">
            Status: {newIdentityStateLabel(newIdentityState)} · planned steps:{" "}
            {newIdentitySnapshot.planned_steps.length}
          </p>
          <dl className="status-panel-details">
            <div>
              <dt>Request allowed</dt>
              <dd>{newIdentitySnapshot.request_allowed ? "yes" : "no"}</dd>
            </div>
            <div>
              <dt>Storage wipe</dt>
              <dd>{newIdentitySnapshot.requires_storage_wipe ? "planned" : "no"}</dd>
            </div>
            <div>
              <dt>Tor circuit reset</dt>
              <dd>
                {newIdentitySnapshot.requires_tor_circuit_reset ? "placeholder" : "no"}
              </dd>
            </div>
          </dl>
        </article>

        <article className="status-panel status-panel-wide" aria-label="Readiness checklist">
          <h3>Readiness checklist</h3>
          <ul className="readiness-checklist">
            {prototypeReadinessItems.map((item) => (
              <li key={item.id}>
                <span className={`readiness-badge readiness-badge-${item.status}`}>
                  {readinessStatusLabel(item.status)}
                </span>
                <div>
                  <strong>{item.label}</strong>
                  <p>{item.detail}</p>
                </div>
              </li>
            ))}
          </ul>
        </article>

        <article className="status-panel status-panel-wide" aria-label="Prototype roadmap">
          <h3>Prototype roadmap</h3>
          <ul className="roadmap-list">
            {prototypeMilestones.map((milestone) => (
              <li key={milestone.id}>
                <span className={`readiness-badge readiness-badge-${milestone.status}`}>
                  {readinessStatusLabel(milestone.status)}
                </span>
                <div>
                  <strong>{milestone.title}</strong>
                  <p>{milestone.summary}</p>
                </div>
              </li>
            ))}
          </ul>
        </article>
      </div>
    </section>
  );
}
