import React from "react";

interface State {
  hasError: boolean;
  message: string;
}

export class ErrorBoundary extends React.Component<
  { children: React.ReactNode },
  State
> {
  constructor(props: { children: React.ReactNode }) {
    super(props);
    this.state = { hasError: false, message: "" };
  }

  static getDerivedStateFromError(error: Error): State {
    return {
      hasError: true,
      message: error?.message || "An unexpected interface error occurred.",
    };
  }

  render() {
    if (this.state.hasError) {
      return (
        <div
          style={{
            minHeight: "100vh",
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            background: "var(--bg-obsidian)",
            padding: 24,
          }}
        >
          <div className="card" style={{ maxWidth: 520, textAlign: "center" }}>
            <h2 style={{ fontFamily: "var(--font-display)", color: "var(--gold-bright)" }}>
              Titan Quest Toolkit Recovered from an Error
            </h2>
            <p style={{ color: "var(--text-muted)", fontSize: 13 }}>
              {this.state.message}
            </p>
            <button
              className="primary"
              onClick={() => this.setState({ hasError: false, message: "" })}
            >
              Reload Interface
            </button>
          </div>
        </div>
      );
    }
    return this.props.children;
  }
}
