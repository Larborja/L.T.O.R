import { useState, type FormEvent } from "react";
import {
  defaultDownloadPreviewUrl,
  downloadDecisionLabel,
  downloadPolicySnapshot,
  evaluateDownloadPlaceholder,
} from "./downloadPolicy";
import {
  formatNewIdentityStep,
  newIdentitySnapshot,
  newIdentityStateLabel,
  runNewIdentityPlaceholder,
  type NewIdentityState,
} from "./newIdentity";
import {
  defaultAddressBarValue,
  evaluateNavigationPlaceholder,
  navigationDecisionLabel,
} from "./navigationPolicy";
import {
  startPageBrowsingLabel,
  startPageDisplayLabel,
  startPageSnapshot,
} from "./startPage";
import {
  torStatusDisplayLabel,
  torStatusSnapshot,
  torStatusTone,
} from "./torStatus";

type StatusTone = "waiting" | "ready" | "blocked";

type StatusItem = {
  label: string;
  value: string;
  tone: StatusTone;
};

type TabItem = {
  title: string;
  active: boolean;
};

type SecurityLevelOption = {
  id: "standard" | "safer" | "safest";
  label: string;
  active: boolean;
  disabled: boolean;
};

const torTone = torStatusTone(torStatusSnapshot);

const statusItems: StatusItem[] = [
  {
    label: "Tor",
    value: torStatusDisplayLabel(torStatusSnapshot.tor_status),
    tone: torTone,
  },
  {
    label: "Start Page",
    value: startPageDisplayLabel(startPageSnapshot.page_state),
    tone: startPageSnapshot.browsing_locked ? "waiting" : "ready",
  },
  { label: "Security Level", value: startPageSnapshot.security_level, tone: "ready" },
];

const tabs: TabItem[] = [
  { title: "New private tab", active: true },
  { title: "Placeholder tab", active: false },
];

const securityLevelOptions: SecurityLevelOption[] = [
  { id: "standard", label: "Standard", active: true, disabled: false },
  { id: "safer", label: "Safer", active: false, disabled: true },
  { id: "safest", label: "Safest", active: false, disabled: true },
];

export function App() {
  const [newIdentityState, setNewIdentityState] =
    useState<NewIdentityState>("idle");
  const [newIdentityStatus, setNewIdentityStatus] = useState(
    "New Identity is ready to plan a session wipe placeholder.",
  );
  const [showNewIdentityPanel, setShowNewIdentityPanel] = useState(false);
  const [newIdentityBusy, setNewIdentityBusy] = useState(false);
  const [addressBarValue, setAddressBarValue] = useState(defaultAddressBarValue);
  const [navigationMessage, setNavigationMessage] = useState(
    torStatusSnapshot.can_browse
      ? "Enter an address to preview navigation policy decisions."
      : "Browsing locked until Tor is ready.",
  );
  const [downloadPreviewUrl, setDownloadPreviewUrl] = useState(
    defaultDownloadPreviewUrl,
  );
  const [downloadMessage, setDownloadMessage] = useState(
    downloadPolicySnapshot.disclaimer,
  );

  const navigationDecision = evaluateNavigationPlaceholder(
    addressBarValue,
    newIdentityState,
  );

  const downloadDecision = evaluateDownloadPlaceholder(
    downloadPreviewUrl,
    newIdentityState,
  );

  function handleAddressSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const decision = evaluateNavigationPlaceholder(addressBarValue, newIdentityState);
    setNavigationMessage(
      `${navigationDecisionLabel(decision.decision)}: ${decision.userSafeMessage} Placeholder only: no real navigation occurred.`,
    );
  }

  function handleDownloadPreview() {
    const decision = evaluateDownloadPlaceholder(downloadPreviewUrl, newIdentityState);
    setDownloadMessage(
      `${downloadDecisionLabel(decision.decision)}: ${decision.userSafeMessage} Placeholder only: no file was downloaded.`,
    );
  }

  async function handleNewIdentityClick() {
    if (!newIdentitySnapshot.request_allowed || newIdentityBusy) {
      return;
    }

    setShowNewIdentityPanel(true);
    setNewIdentityBusy(true);
    setNewIdentityState("planning");
    setNewIdentityStatus("Planning New Identity wipe steps...");

    await new Promise((resolve) => window.setTimeout(resolve, 150));
    setNewIdentityState("wiping");
    setNewIdentityStatus("Browsing locked while New Identity wipe is in progress.");
    setNavigationMessage("Navigation is blocked while New Identity wipe is in progress.");

    const result = await runNewIdentityPlaceholder();
    setNewIdentityState(result.finalState);
    setNewIdentityStatus(result.statusMessage);
    setNewIdentityBusy(false);
  }

  return (
    <main className="app-shell" aria-label="L.T.O.R browser shell placeholder">
      <header className="top-bar">
        <div className="brand-block">
          <h1>L.T.O.R</h1>
          <p>
            L.T.O.R is an experimental Tor-first research browser. It is
            designed to minimize local browsing data and route browsing through
            Tor by default, but it does not guarantee total anonymity.
          </p>
        </div>
        <div className="status-strip" aria-label="Browser status">
          {statusItems.map((item) => (
            <div className="status-pill" key={item.label}>
              <span className={`status-dot status-dot-${item.tone}`} />
              <span className="status-label">{item.label}</span>
              <strong>{item.value}</strong>
            </div>
          ))}
        </div>
      </header>

      <section className="tor-status-panel" aria-label="Tor runtime status">
        <div className="tor-status-copy">
          <h2>Tor: {torStatusDisplayLabel(torStatusSnapshot.tor_status)}</h2>
          <p>{torStatusSnapshot.user_safe_message}</p>
        </div>
        <dl className="tor-status-details">
          <div>
            <dt>Bootstrap</dt>
            <dd>
              {torStatusSnapshot.bootstrap_percent}% ({torStatusSnapshot.bootstrap_phase})
            </dd>
          </div>
          <div>
            <dt>SOCKS proxy</dt>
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
          <p className="tor-browse-lock" role="status">
            Browsing locked until Tor is ready.
          </p>
        ) : null}
        {torStatusSnapshot.error_message ? (
          <p className="tor-error-message" role="alert">
            {torStatusSnapshot.error_message}
          </p>
        ) : null}
      </section>

      <section className="start-page-panel" aria-label="Tor-gated start page placeholder">
        <div className="start-page-copy">
          <h2>{startPageSnapshot.user_facing_title}</h2>
          <p>{startPageSnapshot.user_facing_message}</p>
          <p className="start-page-browse-lock" role="status">
            {startPageBrowsingLabel(startPageSnapshot)}
          </p>
        </div>
        <dl className="start-page-details">
          <div>
            <dt>Page state</dt>
            <dd>{startPageDisplayLabel(startPageSnapshot.page_state)}</dd>
          </div>
          <div>
            <dt>Security level</dt>
            <dd>{startPageSnapshot.security_level}</dd>
          </div>
          <div>
            <dt>New Identity</dt>
            <dd>{newIdentityStateLabel(newIdentityState)}</dd>
          </div>
          <div>
            <dt>Sample navigation</dt>
            <dd>
              {startPageSnapshot.navigation_sample.decision} (
              {startPageSnapshot.navigation_sample.internal_reason})
            </dd>
          </div>
        </dl>
        <div className="start-page-actions" role="group" aria-label="Start page actions">
          <button className="nav-button" disabled type="button">
            {startPageSnapshot.primary_action_label}
          </button>
          <button
            className="identity-button"
            disabled={newIdentityBusy || !newIdentitySnapshot.request_allowed}
            onClick={handleNewIdentityClick}
            type="button"
          >
            {startPageSnapshot.secondary_action_label}
          </button>
        </div>
        <p className="start-page-disclaimer">{startPageSnapshot.warning_disclaimer}</p>
      </section>

      <section className="browser-shell" aria-label="Browser chrome">
        <nav className="tab-strip" aria-label="Open tabs">
          {tabs.map((tab) => (
            <button
              aria-current={tab.active ? "page" : undefined}
              className={tab.active ? "tab tab-active" : "tab"}
              key={tab.title}
              type="button"
            >
              {tab.title}
            </button>
          ))}
        </nav>

        <form className="toolbar" aria-label="Navigation controls" onSubmit={handleAddressSubmit}>
          <button className="nav-button" disabled type="button">
            Back
          </button>
          <button className="nav-button" disabled type="button">
            Forward
          </button>
          <button className="nav-button" disabled type="button">
            Reload
          </button>
          <label className="address-bar-label" htmlFor="address-bar">
            Address
          </label>
          <input
            id="address-bar"
            className="address-bar"
            type="text"
            inputMode="url"
            value={addressBarValue}
            onChange={(event) => setAddressBarValue(event.target.value)}
            placeholder={
              newIdentityState === "wiping"
                ? "Navigation blocked while New Identity wipe is in progress"
                : !torStatusSnapshot.can_browse
                  ? "Browsing locked until Tor is ready"
                  : "Preview navigation policy placeholder"
            }
          />
          <button
            className="nav-button nav-go-button"
            disabled={navigationDecision.decision === "block"}
            type="submit"
          >
            Go
          </button>
          <button
            className="identity-button"
            disabled={newIdentityBusy || !newIdentitySnapshot.request_allowed}
            onClick={handleNewIdentityClick}
            title="Placeholder only: plans session wipe steps without real deletion"
            type="button"
          >
            New Identity
          </button>
        </form>
      </section>

      <section className="navigation-policy-panel" aria-label="Navigation policy placeholder">
        <div className="navigation-policy-copy">
          <h2>Navigation Policy</h2>
          <p role="status">{navigationMessage}</p>
        </div>
        <dl className="navigation-policy-details">
          <div>
            <dt>Decision</dt>
            <dd>{navigationDecisionLabel(navigationDecision.decision)}</dd>
          </div>
          <div>
            <dt>Scheme</dt>
            <dd>{navigationDecision.normalizedScheme || "n/a"}</dd>
          </div>
          <div>
            <dt>Block reason</dt>
            <dd>{navigationDecision.blockReason || "none"}</dd>
          </div>
        </dl>
        {!torStatusSnapshot.can_browse ? (
          <p className="tor-browse-lock" role="status">
            Browsing locked until Tor is ready.
          </p>
        ) : null}
        <p className="navigation-placeholder-note">
          Placeholder only: navigation policy is evaluated locally and does not load pages.
        </p>
      </section>

      <section className="download-policy-panel" aria-label="Download policy placeholder">
        <div className="download-policy-copy">
          <h2>Download Policy</h2>
          <p>{downloadPolicySnapshot.disclaimer}</p>
          <p role="status">{downloadMessage}</p>
        </div>
        <div className="download-policy-controls">
          <label className="address-bar-label" htmlFor="download-preview-url">
            Download URL preview
          </label>
          <input
            id="download-preview-url"
            className="address-bar"
            type="text"
            inputMode="url"
            value={downloadPreviewUrl}
            onChange={(event) => setDownloadPreviewUrl(event.target.value)}
            placeholder="Preview download policy placeholder"
          />
          <button className="nav-button nav-go-button" onClick={handleDownloadPreview} type="button">
            Preview
          </button>
        </div>
        <dl className="download-policy-details">
          <div>
            <dt>Decision</dt>
            <dd>{downloadDecisionLabel(downloadDecision.decision)}</dd>
          </div>
          <div>
            <dt>Risk</dt>
            <dd>{downloadDecision.riskLevel}</dd>
          </div>
          <div>
            <dt>Resume mode</dt>
            <dd>{downloadDecision.resumeMode}</dd>
          </div>
          <div>
            <dt>Metadata persisted</dt>
            <dd>{downloadDecision.metadataPersistenceAllowed ? "yes" : "no"}</dd>
          </div>
        </dl>
        <ul className="download-policy-notes">
          <li>Download metadata is not persisted by default.</li>
          <li>Resume after browser close is disabled by default.</li>
          <li>Partial-download tracking is wiped on New Identity and browser close.</li>
        </ul>
        <p className="navigation-placeholder-note">
          Placeholder only: download policy is evaluated locally and does not write files.
        </p>
      </section>

      <section
        className="new-identity-panel"
        aria-label="New Identity placeholder controls"
      >
        <div className="new-identity-copy">
          <h2>New Identity</h2>
          <p>{newIdentitySnapshot.user_safe_warning}</p>
          <p className="new-identity-status" role="status">
            Status: {newIdentityStateLabel(newIdentityState)} — {newIdentityStatus}
          </p>
        </div>
        <button
          className="identity-button"
          disabled={newIdentityBusy || !newIdentitySnapshot.request_allowed}
          onClick={handleNewIdentityClick}
          type="button"
        >
          Plan New Identity
        </button>
      </section>

      {showNewIdentityPanel ? (
        <section
          className="new-identity-modal-placeholder"
          aria-label="New Identity planned actions"
        >
          <h3>Planned New Identity actions (placeholder)</h3>
          <ul>
            {newIdentitySnapshot.planned_steps.map((step) => (
              <li key={step}>{formatNewIdentityStep(step)}</li>
            ))}
          </ul>
          <p>
            Storage wipe: {newIdentitySnapshot.requires_storage_wipe ? "yes" : "no"}
            {" · "}
            Site context wipe:{" "}
            {newIdentitySnapshot.requires_site_context_wipe ? "yes" : "no"}
            {" · "}
            Tor circuit reset placeholder:{" "}
            {newIdentitySnapshot.requires_tor_circuit_reset ? "yes" : "no"}
          </p>
          {newIdentitySnapshot.placeholder_only ? (
            <p className="new-identity-placeholder-note">
              Placeholder only: no real wiping occurred.
            </p>
          ) : null}
        </section>
      ) : null}

      <section
        className="security-level-panel"
        aria-label="Security level placeholder controls"
      >
        <div className="security-level-copy">
          <h2>Security Level</h2>
          <p>
            The default policy uses Standard. Safer and Safest are shown as
            placeholder controls only. Runtime switching is not implemented yet.
          </p>
        </div>
        <div
          className="security-level-options"
          role="group"
          aria-label="Security level options"
        >
          {securityLevelOptions.map((option) => (
            <button
              key={option.id}
              className={
                option.active
                  ? "security-level-button security-level-button-active"
                  : "security-level-button"
              }
              disabled={option.disabled}
              title={
                option.disabled
                  ? "Placeholder only: runtime security-level switching is not implemented yet"
                  : "Current default security level"
              }
              type="button"
            >
              {option.label}
            </button>
          ))}
        </div>
      </section>

      <section className="viewport-placeholder" aria-label="Browser viewport">
        <div>
          <h2>CEF browser viewport placeholder</h2>
          <p>
            Real browsing is blocked until CEF, Tor readiness, and policy
            enforcement are implemented.
          </p>
          <p>{startPageSnapshot.user_facing_title}</p>
          {!torStatusSnapshot.can_browse ? (
            <p>Browsing locked until Tor is ready.</p>
          ) : null}
          {newIdentityState === "wiping" ? (
            <p>Browsing locked while New Identity wipe is in progress.</p>
          ) : null}
        </div>
      </section>
    </main>
  );
}
