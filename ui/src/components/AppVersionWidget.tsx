import { useCallback, useEffect, useState } from "react";
import { checkForUpdates, getAppVersion, openReleaseUrl } from "../api";
import type { ReleaseCheckResult } from "../types";

export function AppVersionWidget() {
  const [version, setVersion] = useState<string | null>(null);
  const [checking, setChecking] = useState(false);
  const [result, setResult] = useState<ReleaseCheckResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [dismissed, setDismissed] = useState(false);

  const runCheck = useCallback(async (silent: boolean) => {
    setChecking(true);
    if (!silent) {
      setError(null);
      setDismissed(false);
    }
    try {
      const res = await checkForUpdates();
      setVersion(res.current_version);
      if (!silent || res.status === "update_available") {
        setResult(res);
        setDismissed(false);
      }
    } catch (err) {
      if (!silent) {
        setResult(null);
        setError(String(err));
      }
    } finally {
      setChecking(false);
    }
  }, []);

  useEffect(() => {
    let active = true;
    void getAppVersion()
      .then((v) => {
        if (active) setVersion(v);
      })
      .catch(() => {});
    void runCheck(true);
    return () => {
      active = false;
    };
  }, [runCheck]);

  const handleOpenRelease = () => {
    if (!result?.release_url) return;
    void openReleaseUrl(result.release_url).catch((err) => {
      setError(String(err));
    });
  };

  return (
    <div className="app-version-block">
      <div className="app-version-row">
        <span className="app-version-tag">
          {version ? `v${version}` : "v…"}
        </span>
        <button
          type="button"
          className="app-update-btn"
          disabled={checking}
          onClick={() => void runCheck(false)}
          title="Check GitHub Releases for a newer version"
        >
          {checking ? "Checking…" : "Check for updates"}
        </button>
      </div>

      {!dismissed && result && (
        <div
          className={`app-update-status ${
            result.status === "update_available" ? "available" : ""
          }`}
        >
          <div className="app-update-status-text">
            {result.status === "update_available" && (
              <>
                <strong>v{result.latest_version} available</strong>
                {result.release_url && (
                  <button
                    type="button"
                    className="app-update-link-btn"
                    onClick={handleOpenRelease}
                  >
                    View Release
                  </button>
                )}
              </>
            )}
            {result.status === "up_to_date" && (
              <span>Up to date (v{result.current_version})</span>
            )}
            {result.status === "no_releases" && (
              <span>No releases published yet</span>
            )}
          </div>
          <button
            type="button"
            className="app-update-dismiss"
            onClick={() => setDismissed(true)}
            aria-label="Dismiss update status"
            title="Dismiss"
          >
            ×
          </button>
        </div>
      )}

      {!dismissed && error && (
        <div className="app-update-status error" title={error}>
          <div className="app-update-status-text">{error}</div>
          <button
            type="button"
            className="app-update-dismiss"
            onClick={() => setDismissed(true)}
            aria-label="Dismiss update error"
            title="Dismiss"
          >
            ×
          </button>
        </div>
      )}
    </div>
  );
}
