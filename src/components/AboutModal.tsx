import React from "react";
import { ExternalLink, RefreshCw, Sun, X } from "lucide-react";
import { IS_MAC } from "../platform";
import type { UpdateCheckResult } from "../types";

interface AboutModalProps {
  t: (key: string, vars?: Record<string, string | number>) => string;
  version: string;
  checkingUpdate: boolean;
  updateResult: UpdateCheckResult | null;
  onCheckUpdates: () => void;
  onOpenExternal: (url: string) => void;
  onClose: () => void;
}

export const AboutModal = React.memo(function AboutModal({
  t,
  version,
  checkingUpdate,
  updateResult,
  onCheckUpdates,
  onOpenExternal,
  onClose,
}: AboutModalProps) {
  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="glass-strong modal-box"
        style={{ width: "min(520px, 94vw)" }}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="modal-header">
          <span>{t("about.title")}</span>
          <button className="btn btn-icon" onClick={onClose}>
            <X size={14} />
          </button>
        </div>

        <div className="about-hero">
          <div className="about-sunflower">
            <Sun size={34} strokeWidth={2.4} />
          </div>
          <div style={{ fontSize: 22, fontWeight: 800, letterSpacing: "-0.02em" }}>HelioVox</div>
          <div style={{ fontSize: 12.5, color: "var(--text-muted)", fontWeight: 600 }}>
            Version {version} ({IS_MAC ? "macOS Native · Apple Silicon / Universal" : "Windows Native · x64"})
          </div>
          <div style={{ fontSize: 14, fontWeight: 700, color: "var(--text-primary)", marginTop: 2 }}>
            {t("app.tagline")}
          </div>
          <div style={{ fontSize: 12, color: "var(--text-secondary)", lineHeight: 1.65, maxWidth: 420 }}>
            {t("app.aboutDesc")}
          </div>
        </div>

        <div className="inspector-card" style={{ gap: 8 }}>
          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
            <span style={{ fontWeight: 700, fontSize: 12.5 }}>{t("about.updateTitle")}</span>
            <button
              className="btn btn-sm btn-primary"
              disabled={checkingUpdate}
              onClick={onCheckUpdates}
            >
              <RefreshCw size={12} /> {checkingUpdate ? t("settings.checking") : t("settings.checkUpdate")}
            </button>
          </div>
          {updateResult ? (
            <div style={{ fontSize: 12, color: "var(--text-secondary)", lineHeight: 1.55 }}>
              <div
                style={{
                  fontWeight: 700,
                  color: updateResult.update_available ? "var(--accent-text)" : "var(--text-primary)",
                }}
              >
                {updateResult.status_message}
              </div>
              {updateResult.release_notes && (
                <div style={{ marginTop: 4, fontSize: 11.5, color: "var(--text-muted)" }}>
                  {updateResult.release_notes}
                </div>
              )}
              {updateResult.update_available && updateResult.download_url && (
                <button
                  className="btn btn-sm btn-primary"
                  style={{ marginTop: 8 }}
                  onClick={() => onOpenExternal(updateResult.download_url)}
                >
                  <ExternalLink size={12} /> Download v{updateResult.latest_version}
                </button>
              )}
            </div>
          ) : (
            <div style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
              點選「檢查更新」即可比對最新 Release 版本；亦可於「偏好設定 → 軟體更新」自訂發佈伺服器網址。
            </div>
          )}
        </div>

        <div
          style={{
            textAlign: "center",
            fontSize: 11.5,
            color: "var(--text-muted)",
            display: "flex",
            flexDirection: "column",
            gap: 4,
          }}
        >
          <div>
            Created by <strong>Austin</strong> ·{" "}
            <button
              className="tag-chip"
              style={{ display: "inline-flex", padding: "2px 8px", fontSize: 11 }}
              onClick={() => onOpenExternal("https://x.com/austinsayhi")}
            >
              𝕏 @austinsayhi
            </button>
          </div>
          <div>© 2026 Austin (HelioVox Studio) · Non-Commercial License (禁止商用)</div>
        </div>
      </div>
    </div>
  );
});
