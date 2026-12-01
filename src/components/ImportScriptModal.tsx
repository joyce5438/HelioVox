import React from "react";
import { X } from "lucide-react";

interface ImportScriptModalProps {
  t: (key: string, vars?: Record<string, string | number>) => string;
  importMode: "both" | "tts_only" | "display_only";
  setImportMode: (m: "both" | "tts_only" | "display_only") => void;
  importText: string;
  setImportText: (v: string) => void;
  placeholder: string;
  onClose: () => void;
  onConfirm: () => void;
}

export const ImportScriptModal = React.memo(function ImportScriptModal({
  t,
  importMode,
  setImportMode,
  importText,
  setImportText,
  placeholder,
  onClose,
  onConfirm,
}: ImportScriptModalProps) {
  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="glass-strong modal-box" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <span>{t("import.title")}</span>
          <button className="btn btn-icon" onClick={onClose}>
            <X size={14} />
          </button>
        </div>

        <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
          <button
            className={`btn btn-sm ${importMode === "both" ? "btn-active" : ""}`}
            onClick={() => setImportMode("both")}
          >
            {t("import.modeBoth")}
          </button>
          <button
            className={`btn btn-sm ${importMode === "tts_only" ? "btn-active" : ""}`}
            onClick={() => setImportMode("tts_only")}
          >
            {t("import.modeTts")}
          </button>
          <button
            className={`btn btn-sm ${importMode === "display_only" ? "btn-active" : ""}`}
            onClick={() => setImportMode("display_only")}
          >
            {t("import.modeDisplay")}
          </button>
        </div>

        <div style={{ fontSize: 12, color: "var(--text-secondary)", lineHeight: 1.5 }}>
          {importMode === "both"
            ? t("import.descBoth")
            : importMode === "tts_only"
            ? t("import.descTts")
            : t("import.descDisplay")}
        </div>

        <textarea
          className="textarea-input"
          rows={11}
          value={importText}
          onChange={(e) => setImportText(e.target.value)}
          placeholder={placeholder}
        />
        <div style={{ display: "flex", justifyContent: "flex-end", gap: 8 }}>
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button className="btn btn-primary" onClick={onConfirm}>
            {t("import.confirm")}
          </button>
        </div>
      </div>
    </div>
  );
});
