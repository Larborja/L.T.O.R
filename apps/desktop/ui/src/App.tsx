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
import { StatusDashboard } from "./StatusDashboard";
import { torStatusSnapshot } from "./torStatus";

type TabItem = {
  title: string;
  active: boolean;
};

const tabs: TabItem[] = [
  { title: "New private tab", active: true },
  { title: "Placeholder tab", active: false },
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
    <main className="app-shell" aria-label="Lethe Browser shell placeholder">
      <header className="top-bar">
        <div className="brand-block">
          <div className="brand-header">
            <img
              alt=""
              aria-hidden="true"
              className="brand-mark"
              height={40}
              src="/favicon.svg"
              width={40}
            />
            <div>
              <h1>Lethe Browser</h1>
              <p className="tagline">
                Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.
              </p>
            </div>
          </div>
          <p>
            Lethe Browser is an experimental Tor-first research browser prototype. It is
            designed to minimize local browsing data and route browsing through Tor by
            default, but it does not guarantee total anonymity.
          </p>
        </div>
      </header>

      <StatusDashboard newIdentityState={newIdentityState} />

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
        <p className="navigation-placeholder-note">
          Placeholder only: download policy is evaluated locally and does not write files.
        </p>
      </section>

      {showNewIdentityPanel ? (
        <section
          className="new-identity-modal-placeholder"
          aria-label="New Identity planned actions"
        >
          <h3>Planned New Identity actions (placeholder)</h3>
          <p className="new-identity-status" role="status">
            Status: {newIdentityStateLabel(newIdentityState)} — {newIdentityStatus}
          </p>
          <ul>
            {newIdentitySnapshot.planned_steps.map((step) => (
              <li key={step}>{formatNewIdentityStep(step)}</li>
            ))}
          </ul>
          <p className="new-identity-placeholder-note">
            Placeholder only: no real wiping occurred.
          </p>
        </section>
      ) : null}

      <section className="viewport-placeholder" aria-label="Browser viewport">
        <div>
          <h2>CEF browser viewport placeholder</h2>
          <p>
            Real browsing is blocked until CEF, Tor readiness, and policy enforcement are
            implemented. CEF runtime enforcement is not active yet.
          </p>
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
