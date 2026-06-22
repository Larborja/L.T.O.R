type StatusTone = "waiting" | "ready" | "blocked";

type StatusItem = {
  label: string;
  value: string;
  tone: StatusTone;
};

const statusItems: StatusItem[] = [
  { label: "Tor status", value: "Waiting for bootstrap", tone: "waiting" },
  { label: "Security level", value: "Standard placeholder", tone: "ready" },
  { label: "Network policy", value: "Tor required", tone: "ready" },
  { label: "Storage policy", value: "Ephemeral", tone: "ready" },
];

export function App() {
  return (
    <main className="app-shell" aria-label="L.T.O.R browser shell placeholder">
      <header className="top-bar">
        <div>
          <h1>L.T.O.R</h1>
          <p>
            L.T.O.R is an experimental Tor-first research browser. It is
            designed to minimize local browsing data and route browsing through
            Tor by default, but it does not guarantee total anonymity.
          </p>
        </div>
        <button className="identity-button" type="button">
          New Identity
        </button>
      </header>

      <section className="browser-chrome" aria-label="Browser controls">
        <label className="address-bar-label" htmlFor="address-bar">
          Address
        </label>
        <input
          id="address-bar"
          className="address-bar"
          type="text"
          inputMode="url"
          placeholder="Address bar placeholder"
          disabled
        />
      </section>

      <section className="status-grid" aria-label="Privacy status placeholders">
        {statusItems.map((item) => (
          <article className="status-card" key={item.label}>
            <span className={`status-dot status-dot-${item.tone}`} />
            <div>
              <h2>{item.label}</h2>
              <p>{item.value}</p>
            </div>
          </article>
        ))}
      </section>

      <section className="viewport-placeholder" aria-label="Browser viewport">
        <p>CEF browser viewport placeholder</p>
      </section>
    </main>
  );
}
