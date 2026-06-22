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

const statusItems: StatusItem[] = [
  { label: "Tor", value: "Waiting for bootstrap", tone: "waiting" },
  { label: "Security Level", value: "Standard placeholder", tone: "ready" },
];

const tabs: TabItem[] = [
  { title: "New private tab", active: true },
  { title: "Placeholder tab", active: false },
];

export function App() {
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

        <div className="toolbar" aria-label="Navigation controls">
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
            placeholder="Navigation disabled until CEF and Tor readiness are wired"
            readOnly
          />
          <button
            aria-disabled="true"
            className="identity-button"
            title="Placeholder only: session clearing is not implemented yet"
            type="button"
          >
            New Identity
          </button>
        </div>
      </section>

      <section className="viewport-placeholder" aria-label="Browser viewport">
        <div>
          <h2>CEF browser viewport placeholder</h2>
          <p>Real browsing is blocked until CEF, Tor readiness, and policy enforcement are implemented.</p>
        </div>
      </section>
    </main>
  );
}
