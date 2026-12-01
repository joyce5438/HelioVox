import React from "react";
import { Download, X } from "lucide-react";

interface ExportModalProps {
  t: (key: string, vars?: Record<string, string | number>) => string;
  exportFormat: "mp3" | "wav";
  setExportFormat: (fmt: "mp3" | "wav") => void;
  exportLufs: boolean;
  setExportLufs: (v: boolean) => void;
  exportSrt: boolean;
  setExportSrt: (v: boolean) => void;
  exportStems: boolean;
  setExportStems: (v: boolean) => void;
  onClose: () => void;
  onExport: () => void;
}

export const ExportModal = React.memo(function ExportModal({
  t,
  exportFormat,
  setExportFormat,
  exportLufs,
  setExportLufs,
  exportSrt,
  setExportSrt,
  exportStems,
  setExportStems,
  onClose,
  onExport,
}: ExportModalProps) {
  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="glass-strong modal-box" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <span>{t("export.title")}</span>
          <button className="btn btn-icon" onClick={onClose}>
            <X size={14} />
          </button>
        </div>
        <div className="slider-row">
          <span>{t("export.format")}</span>
          <select
            className="select-input"
            value={exportFormat}
            onChange={(e) => setExportFormat(e.target.value as "mp3" | "wav")}
          >
            <option value="mp3">{t("export.mp3Opt")}</option>
            <option value="wav">{t("export.wavOpt")}</option>
          </select>
        </div>
        <label style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 13 }}>
          <input
            type="checkbox"
            checked={exportLufs}
            onChange={(e) => setExportLufs(e.target.checked)}
          />
          {t("export.lufs")}
        </label>
        <label style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 13 }}>
          <input
            type="checkbox"
            checked={exportSrt}
            onChange={(e) => setExportSrt(e.target.checked)}
          />
          {t("export.srt")}
        </label>
        <label style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 13 }}>
          <input
            type="checkbox"
            checked={exportStems}
            onChange={(e) => setExportStems(e.target.checked)}
          />
          {t("export.stems")}
        </label>
        <div style={{ display: "flex", justifyContent: "flex-end", gap: 8, marginTop: 4 }}>
          <button className="btn" onClick={onClose}>
            {t("common.cancel")}
          </button>
          <button className="btn btn-primary" onClick={onExport}>
            <Download size={13} /> {t("export.confirm")}
          </button>
        </div>
      </div>
    </div>
  );
});
