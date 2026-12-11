import React, { useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { ChevronDown, ChevronRight, Download, Image as ImageIcon, Trash2, X } from "lucide-react";

interface ExportModalProps {
  t: (key: string, vars?: Record<string, string | number>) => string;
  exportFormat: "mp3" | "m4a" | "wav";
  setExportFormat: (fmt: "mp3" | "m4a" | "wav") => void;
  exportLufs: boolean;
  setExportLufs: (v: boolean) => void;
  sampleClipName: string | null;
  auditionMode: "orig" | "broadcast" | "ai_denoise" | null;
  auditionLoading: boolean;
  onAudition: (mode: "orig" | "broadcast" | "ai_denoise") => void;
  onStopAudition: () => void;
  voiceEnhance: "off" | "broadcast" | "ai_denoise";
  setVoiceEnhance: (v: "off" | "broadcast" | "ai_denoise") => void;
  exportSrt: boolean;
  setExportSrt: (v: boolean) => void;
  srtMaxChars: number;
  setSrtMaxChars: (v: number) => void;
  srtStripPunct: boolean;
  setSrtStripPunct: (v: boolean) => void;
  exportStems: boolean;
  setExportStems: (v: boolean) => void;
  coverImagePath: string;
  onPickCoverImage: () => void;
  onClearCoverImage: () => void;
  metaTitle: string;
  setMetaTitle: (v: string) => void;
  metaArtist: string;
  setMetaArtist: (v: string) => void;
  metaAlbum: string;
  setMetaAlbum: (v: string) => void;
  metaAlbumArtist: string;
  setMetaAlbumArtist: (v: string) => void;
  metaGenre: string;
  setMetaGenre: (v: string) => void;
  metaYear: string;
  setMetaYear: (v: string) => void;
  metaTrack: string;
  setMetaTrack: (v: string) => void;
  metaComment: string;
  setMetaComment: (v: string) => void;
  onClose: () => void;
  onExport: () => void;
}

export const ExportModal = React.memo(function ExportModal({
  t,
  exportFormat,
  setExportFormat,
  exportLufs,
  setExportLufs,
  voiceEnhance,
  setVoiceEnhance,
  sampleClipName, auditionMode, auditionLoading, onAudition, onStopAudition,
  exportSrt,
  setExportSrt,
  srtMaxChars,
  setSrtMaxChars,
  srtStripPunct,
  setSrtStripPunct,
  exportStems,
  setExportStems,
  coverImagePath,
  onPickCoverImage,
  onClearCoverImage,
  metaTitle,
  setMetaTitle,
  metaArtist,
  setMetaArtist,
  metaAlbum,
  setMetaAlbum,
  metaAlbumArtist,
  setMetaAlbumArtist,
  metaGenre,
  setMetaGenre,
  metaYear,
  setMetaYear,
  metaTrack,
  setMetaTrack,
  metaComment,
  setMetaComment,
  onClose,
  onExport,
}: ExportModalProps) {
  const [showMoreId3, setShowMoreId3] = useState(false);
  const supportsCover = exportFormat === "mp3" || exportFormat === "m4a";

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="glass-strong modal-box"
        style={{ width: 500, maxWidth: "92vw", maxHeight: "88vh", overflowY: "auto" }}
        onClick={(e) => e.stopPropagation()}
      >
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
            onChange={(e) => setExportFormat(e.target.value as "mp3" | "m4a" | "wav")}
          >
            <option value="mp3">{t("export.mp3Opt")}</option>
            <option value="m4a">M4A / AAC (192kbps · Apple / Podcast)</option>
            <option value="wav">{t("export.wavOpt")}</option>
          </select>
        </div>

        {/* Cover Art & Full ID3 / M4A Metadata Card */}
        <div className="inspector-card" style={{ gap: 10 }}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
            <strong style={{ fontSize: 12.5 }}>{t("export.coverMetadata")}</strong>
            <span className="meta-pill">{supportsCover ? t("export.coverSupported") : t("export.coverWavUnsupported")}</span>
          </div>

          <div style={{ display: "flex", gap: 12, alignItems: "center" }}>
            <div
              onClick={onPickCoverImage}
              title={t("export.chooseCover")}
              style={{
                width: 68,
                height: 68,
                borderRadius: 10,
                border: "1px dashed var(--border-strong)",
                background: "var(--glass-subtle)",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                overflow: "hidden",
                cursor: "pointer",
                flexShrink: 0,
              }}
            >
              {coverImagePath ? (
                <img
                  src={convertFileSrc(coverImagePath)}
                  alt="Cover"
                  style={{ width: "100%", height: "100%", objectFit: "cover" }}
                />
              ) : (
                <ImageIcon size={22} color="var(--text-muted)" />
              )}
            </div>
            <div style={{ display: "flex", flexDirection: "column", gap: 6, flex: 1, minWidth: 0 }}>
              <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
                <button className="btn btn-sm" onClick={onPickCoverImage}>
                  <ImageIcon size={12} /> {coverImagePath ? t("export.changeCover") : t("export.chooseCover")}
                </button>
                {coverImagePath && (
                  <button className="btn btn-sm btn-icon" title={t("export.removeCover")} onClick={onClearCoverImage}>
                    <Trash2 size={12} />
                  </button>
                )}
              </div>
              <div
                style={{
                  fontSize: 11,
                  color: "var(--text-muted)",
                  whiteSpace: "nowrap",
                  overflow: "hidden",
                  textOverflow: "ellipsis",
                }}
              >
                {coverImagePath
                  ? coverImagePath.split(/[\\/]/).pop()
                  : t("export.coverHint")}
              </div>
            </div>
          </div>

          <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8 }}>
            <input
              className="text-input"
              style={{ fontSize: 12 }}
              value={metaTitle}
              onChange={(e) => setMetaTitle(e.target.value)}
              placeholder={t("export.metaTitle")}
            />
            <input
              className="text-input"
              style={{ fontSize: 12 }}
              value={metaArtist}
              onChange={(e) => setMetaArtist(e.target.value)}
              placeholder={t("export.metaArtist")}
            />
          </div>
          <input
            className="text-input"
            style={{ fontSize: 12 }}
            value={metaAlbum}
            onChange={(e) => setMetaAlbum(e.target.value)}
            placeholder={t("export.metaAlbum")}
          />

          <button
            type="button"
            className="btn btn-sm"
            style={{ alignSelf: "flex-start", fontSize: 11.5 }}
            onClick={() => setShowMoreId3((v) => !v)}
          >
            {showMoreId3 ? <ChevronDown size={12} /> : <ChevronRight size={12} />}
            {t("export.moreMetadata")}
          </button>

          {showMoreId3 && (
            <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
              <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8 }}>
                <input
                  className="text-input"
                  style={{ fontSize: 12 }}
                  value={metaAlbumArtist}
                  onChange={(e) => setMetaAlbumArtist(e.target.value)}
                  placeholder={t("export.metaAlbumArtist")}
                />
                <input
                  className="text-input"
                  style={{ fontSize: 12 }}
                  value={metaGenre}
                  onChange={(e) => setMetaGenre(e.target.value)}
                  placeholder={t("export.metaGenre")}
                />
              </div>
              <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8 }}>
                <input
                  className="text-input"
                  style={{ fontSize: 12 }}
                  value={metaYear}
                  onChange={(e) => setMetaYear(e.target.value)}
                  placeholder={t("export.metaYear")}
                />
                <input
                  className="text-input"
                  style={{ fontSize: 12 }}
                  value={metaTrack}
                  onChange={(e) => setMetaTrack(e.target.value)}
                  placeholder={t("export.metaTrack")}
                />
              </div>
              <textarea
                className="textarea-input"
                rows={2}
                style={{ fontSize: 12 }}
                value={metaComment}
                onChange={(e) => setMetaComment(e.target.value)}
                placeholder={t("export.metaComment")}
              />
            </div>
          )}
        </div>

        <label style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 13 }}>
          <input
            type="checkbox"
            checked={exportLufs}
            onChange={(e) => setExportLufs(e.target.checked)}
          />
          {t("export.lufs")}
        </label>
        <div className="slider-row">
          <span>{t("export.voiceEnhance")}</span>
          <select className="select-input" value={voiceEnhance} onChange={(e) => setVoiceEnhance(e.target.value as "off" | "broadcast" | "ai_denoise")}>
            <option value="off">{t("export.voiceEnhanceOff")}</option>
            <option value="broadcast">{t("export.voiceEnhanceBroadcast")}</option>
            <option value="ai_denoise">{t("export.voiceEnhanceAi")}</option>
          </select>
        </div>
        <div style={{ fontSize: 11, color: "var(--text-muted)" }}>{t("export.voiceEnhanceHint")}</div>
        {voiceEnhance !== "off" && sampleClipName !== null && (
          <div
            className="inspector-card"
            style={{
              display: "flex",
              flexDirection: "row",
              flexWrap: "wrap",
              alignItems: "center",
              gap: 6,
              padding: "8px 10px",
              fontSize: 12,
            }}
          >
            <span style={{ fontWeight: 600, marginRight: 4, maxWidth: 180, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
              {t("export.abPreviewLabel")} · {sampleClipName}
            </span>
            <button
              type="button"
              className={`tag-chip ${auditionMode === "orig" ? "btn-active" : ""}`}
              onClick={() => onAudition("orig")}
            >
              {t("export.abOriginal")}
            </button>
            <button
              type="button"
              className={`tag-chip ${auditionMode === voiceEnhance ? "btn-active" : ""}`}
              onClick={() => onAudition(voiceEnhance)}
            >
              {t("export.abEnhanced")}
            </button>
            {auditionMode !== null && (
              <button type="button" className="btn btn-sm" onClick={onStopAudition}>
                {t("export.abStop")}
              </button>
            )}
            {auditionLoading && (
              <span style={{ fontSize: 11, color: "var(--text-muted)" }}>{t("export.abLoading")}</span>
            )}
          </div>
        )}
        <label style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 13 }}>
          <input
            type="checkbox"
            checked={exportSrt}
            onChange={(e) => setExportSrt(e.target.checked)}
          />
          {t("export.srt")}
        </label>
        {exportSrt && (
          <div
            className="inspector-card"
            style={{ gap: 8, padding: "10px 12px", marginTop: -2 }}
          >
            <div className="slider-row">
              <span>{t("export.srtSplit")}</span>
              <select
                className="select-input"
                style={{ fontSize: 12 }}
                value={srtMaxChars}
                onChange={(e) => setSrtMaxChars(Number(e.target.value))}
              >
                <option value={14}>{t("export.srtShort")}</option>
                <option value={20}>{t("export.srtStandard")}</option>
                <option value={0}>{t("export.srtNoSplit")}</option>
              </select>
            </div>
            <label style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 12, cursor: "pointer" }}>
              <input
                type="checkbox"
                checked={srtStripPunct}
                onChange={(e) => setSrtStripPunct(e.target.checked)}
              />
              <span>{t("export.srtStrip")}</span>
            </label>
          </div>
        )}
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
