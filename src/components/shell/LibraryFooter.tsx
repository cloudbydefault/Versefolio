import type { AppInitStatus, ThemeMode } from "../../types";
import { Select } from "../ui";

export function LibraryFooter({
  init,
  onAbout,
  theme,
  onThemeChange,
}: {
  init: AppInitStatus | null;
  onAbout: () => void;
  theme: ThemeMode;
  onThemeChange: (t: ThemeMode) => void;
}) {
  return (
    <footer className="sidebar__footer">
      {init?.demo_workspace ? (
        <div className="vf-badge vf-badge--demo" style={{ marginBottom: 8, width: "100%" }}>
          DEMO WORKSPACE — fictional content only
        </div>
      ) : init?.is_demo_fixture ? (
        <div className="vf-badge vf-badge--demo" style={{ marginBottom: 8, width: "100%" }}>
          Demo corpus — incomplete
        </div>
      ) : (
        <div className="vf-badge vf-badge--success" style={{ marginBottom: 8, width: "100%" }}>
          Offline library · BSB & LSG
        </div>
      )}
      <button
        type="button"
        className="sidebar__nav-item"
        style={{ padding: "6px 8px", fontSize: 12 }}
        onClick={onAbout}
      >
        Library & diagnostics
      </button>
      <div className="vf-label" style={{ marginTop: 10 }}>
        <label htmlFor="theme-select">Appearance</label>
      </div>
      <Select
        id="theme-select"
        value={theme}
        onChange={(e) => onThemeChange(e.target.value as ThemeMode)}
        style={{ marginTop: 4 }}
      >
        <option value="system">System</option>
        <option value="dark">Dark</option>
        <option value="light">Light</option>
      </Select>
      {init && (
        <p style={{ margin: "8px 0 0", fontSize: 11, color: "var(--color-text-tertiary)", lineHeight: 1.4 }}>
          {init.is_demo_fixture ? "Fixture" : "Full corpus"} · FTS5 {init.fts5_available ? "on" : "off"}
        </p>
      )}
    </footer>
  );
}