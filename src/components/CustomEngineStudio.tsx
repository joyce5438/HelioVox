import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ArrowLeft,
  Check,
  ChevronDown,
  Play,
  Plus,
  RefreshCw,
  Settings,
  Star,
  Trash2,
} from "lucide-react";
import { useI18n } from "../i18n";
import { IS_MAC } from "../platform";
import type { CustomEngine, CustomVoice, Track } from "../types";
import "./custom-engines.css";

const templates: readonly CustomEngine["template"][] = IS_MAC
  ? ["kokoro", "mlx", "qwen", "custom"]
  : ["kokoro", "qwen", "custom"];
const names: Record<CustomEngine["template"], string> = {
  kokoro: "Kokoro",
  mlx: "MLX-Audio",
  qwen: "Qwen TTS Flash",
  openai: "OpenAI TTS",
  custom: "",
};

const QWEN_BUILT_IN_VOICES: CustomVoice[] = [
  { id: "Cherry", name: "Cherry · 芊悅（陽光親切女聲）" },
  { id: "Serena", name: "Serena · 蘇瑤（溫柔溫暖女聲）" },
  { id: "Ethan", name: "Ethan · 晨煦（陽光活力男聲）" },
  { id: "Chelsie", name: "Chelsie · 千雪（甜美輕快女聲）" },
  { id: "Dylan", name: "Dylan · 曉東（北京胡同男聲）" },
  { id: "Jada", name: "Jada · 阿珍（上海活力女聲）" },
  { id: "Sunny", name: "Sunny · 青兒（四川甜美女聲）" },
];

const QWEN_INTL_URL = "https://dashscope-intl.aliyuncs.com/api/v1";
const QWEN_CN_URL = "https://dashscope.aliyuncs.com/api/v1";

function createEngine(template: CustomEngine["template"]): CustomEngine {
  return {
    id: crypto.randomUUID(),
    name: names[template],
    template,
    location: template === "kokoro" || template === "mlx" ? "local" : "cloud",
    base_url:
      template === "kokoro"
        ? "http://127.0.0.1:8880/v1"
        : template === "mlx"
          ? "http://127.0.0.1:8000/v1"
          : template === "qwen"
            ? QWEN_INTL_URL
            : "",
    api_key: "",
    model:
      template === "kokoro"
        ? "kokoro"
        : template === "qwen"
          ? "qwen3-tts-flash"
          : "",
    voices: template === "qwen" ? [...QWEN_BUILT_IN_VOICES] : [],
    favorite_voice_ids:
      template === "qwen" ? ["Cherry", "Serena", "Ethan", "Chelsie"] : [],
  };
}

export function CustomEngineStudio({
  engine,
  tracks,
  auditionText,
  auditionPlaceholder,
  onAuditionTextChange,
  onSave,
  onDelete,
  onAudition,
  onApply,
}: {
  engine?: CustomEngine;
  tracks: Track[];
  auditionText: string;
  auditionPlaceholder: string;
  onAuditionTextChange: (text: string) => void;
  onSave: (engine: CustomEngine) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
  onAudition: (id: string, provider: string) => void;
  onApply: (engine: CustomEngine, voice: CustomVoice, trackId: string) => void;
}) {
  const { t } = useI18n();
  const [draft, setDraft] = useState<CustomEngine | undefined>(engine);
  const [expanded, setExpanded] = useState(!engine);
  const [status, setStatus] = useState("");
  const [busy, setBusy] = useState(false);
  const [voiceName, setVoiceName] = useState("");
  const [voiceId, setVoiceId] = useState("");
  const [favoritesOnly, setFavoritesOnly] = useState(false);
  const [openApplyId, setOpenApplyId] = useState<string | null>(null);

  useEffect(() => {
    setDraft(engine);
    setExpanded(!engine);
    setStatus("");
    setFavoritesOnly(false);
    setOpenApplyId(null);
  }, [engine?.id]);

  const run = async (action: () => Promise<void>) => {
    setBusy(true);
    setStatus("");
    try {
      await action();
    } catch (e) {
      setStatus(String(e));
    } finally {
      setBusy(false);
    }
  };

  const persist = async (next: CustomEngine) => {
    await onSave(next);
    setDraft(next);
  };

  if (!draft) {
    return (
      <section className="custom-engine-studio">
        <h3>{t("engines.add")}</h3>
        <p>{t("engines.chooseTemplate")}</p>
        <div className="engine-template-list">
          {templates.map((template) => (
            <button
              className="engine-template"
              key={template}
              onClick={() => {
                const next = createEngine(template);
                if (!next.name) next.name = t("engines.custom");
                setDraft(next);
                setExpanded(true);
              }}
            >
              <div className="engine-template-heading">
                <strong>{names[template] || t("engines.custom")}</strong>
                <span className="engine-template-badge">
                  {t(
                    template === "kokoro" || template === "mlx"
                      ? "engines.local"
                      : "engines.cloud",
                  )}
                </span>
              </div>
              <span>{t(`engines.template.${template}`)}</span>
            </button>
          ))}
        </div>
      </section>
    );
  }

  const patch = (next: Partial<CustomEngine>) =>
    setDraft({ ...draft, ...next });
  const configured = !!engine;
  const valid =
    !!draft.name.trim() && !!draft.base_url.trim() && !!draft.model.trim();
  const shown = draft.voices.filter(
    (v) => !favoritesOnly || draft.favorite_voice_ids.includes(v.id),
  );

  return (
    <section
      className="custom-engine-studio"
      onClick={() => {
        if (openApplyId) setOpenApplyId(null);
      }}
    >
      <div className="engine-heading">
        <div style={{ display: "flex", alignItems: "center", gap: 8, minWidth: 0 }}>
          {!configured && (
            <button
              className="btn btn-sm btn-icon"
              title={t("common.cancel")}
              onClick={() => {
                setDraft(undefined);
                setStatus("");
              }}
            >
              <ArrowLeft size={13} />
            </button>
          )}
          <h3 style={{ margin: 0 }}>{draft.name}</h3>
          <span className="meta-pill">{t(`engines.${draft.location}`)}</span>
        </div>
        {configured && (
          <button
            className="btn btn-sm"
            aria-expanded={expanded}
            onClick={() => setExpanded(!expanded)}
          >
            <Settings size={13} />
            {t("engines.connection")}
          </button>
        )}
      </div>

      {expanded && (
        <div className="engine-connection">
          <p>{t("engines.compatibility")}</p>
          <div className="engine-fields">
            <label>
              {t("engines.name")}
              <input
                className="text-input"
                value={draft.name}
                onChange={(e) => patch({ name: e.target.value })}
              />
            </label>
            <label>
              {t("engines.location")}
              <select
                className="select-input"
                value={draft.location}
                onChange={(e) =>
                  patch({ location: e.target.value as "local" | "cloud" })
                }
              >
                <option value="local">{t("engines.local")}</option>
                <option value="cloud">{t("engines.cloud")}</option>
              </select>
            </label>
            <label className="engine-wide">
              <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
                <span>{t("engines.baseUrl")}</span>
                {draft.template === "qwen" && (
                  <div style={{ display: "flex", gap: 6 }}>
                    <button
                      type="button"
                      className={`btn btn-xs ${draft.base_url.includes("dashscope-intl") ? "btn-primary" : ""}`}
                      onClick={() => patch({ base_url: QWEN_INTL_URL })}
                    >
                      國際站（新加坡）
                    </button>
                    <button
                      type="button"
                      className={`btn btn-xs ${draft.base_url.includes("dashscope.aliyuncs.com") ? "btn-primary" : ""}`}
                      onClick={() => patch({ base_url: QWEN_CN_URL })}
                    >
                      中國站（北京）
                    </button>
                  </div>
                )}
              </div>
              <input
                className="text-input"
                type="url"
                placeholder={draft.template === "qwen" ? QWEN_INTL_URL : "http://127.0.0.1:8880/v1"}
                value={draft.base_url}
                onChange={(e) => patch({ base_url: e.target.value })}
              />
            </label>
            <label>
              {t("engines.apiKey")}
              <input
                className="text-input"
                type="password"
                autoComplete="off"
                value={draft.api_key}
                onChange={(e) => patch({ api_key: e.target.value })}
              />
            </label>
            <label>
              {t("engines.model")}
              <input
                className="text-input"
                value={draft.model}
                onChange={(e) => patch({ model: e.target.value })}
              />
            </label>
          </div>
          <p className="engine-help">{t("engines.keyStorage")}</p>
          <div className="engine-actions">
            <button
              className="btn btn-sm btn-primary"
              disabled={busy || !valid}
              onClick={() =>
                void run(async () => {
                  await persist(draft);
                  setExpanded(false);
                  setStatus(t("engines.saved"));
                })
              }
            >
              {t("engines.save")}
            </button>
            <button
              className="btn btn-sm"
              disabled={busy || !valid}
              onClick={() =>
                void run(async () => {
                  await invoke<string>("custom_engine_test", { engine: draft });
                  setStatus(t("engines.testSuccess"));
                })
              }
            >
              {t("engines.test")}
            </button>
            {!configured ? (
              <button
                className="btn btn-sm"
                onClick={() => {
                  setDraft(undefined);
                  setStatus("");
                }}
              >
                {t("common.cancel")}
              </button>
            ) : (
              <button
                className="btn btn-sm"
                style={{ color: "#dc2626" }}
                onClick={() => {
                  if (window.confirm(t("engines.deleteConfirm")))
                    void run(() => onDelete(draft.id));
                }}
              >
                <Trash2 size={13} />
                {t("engines.delete")}
              </button>
            )}
          </div>
        </div>
      )}

      {configured && (
        <>
          <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
            <input
              className="text-input"
              value={auditionText}
              onChange={(e) => onAuditionTextChange(e.target.value)}
              placeholder={auditionPlaceholder}
            />
            {draft.template === "kokoro" && (
              <button
                className="btn btn-sm"
                disabled={busy}
                onClick={() =>
                  void run(async () => {
                    const voices = await invoke<CustomVoice[]>(
                      "custom_engine_voices",
                      { engine: draft },
                    );
                    await persist({
                      ...draft,
                      voices: [
                        ...draft.voices,
                        ...voices.filter(
                          (v) =>
                            !draft.voices.some(
                              (existing) => existing.id === v.id,
                            ),
                        ),
                      ],
                    });
                    setStatus(t("engines.discovered"));
                  })
                }
              >
                <RefreshCw size={12} />
                {t("engines.discover")}
              </button>
            )}
          </div>

          <div className="voice-filter-row">
            <div className="voice-filter-chips">
              <button
                className={`tag-chip ${!favoritesOnly ? "btn-active" : ""}`}
                onClick={() => setFavoritesOnly(false)}
              >
                {t("voices.filterAll")}
              </button>
              <button
                className={`tag-chip ${favoritesOnly ? "btn-active" : ""}`}
                onClick={() => setFavoritesOnly(true)}
              >
                ★ {t("voices.filterFav")} ({draft.favorite_voice_ids.length}/8)
              </button>
            </div>
          </div>

          <div className="voice-card-list" style={{ maxHeight: 250 }}>
            {shown.length === 0 && (
              <div
                className="inspector-card"
                style={{ padding: 14, fontSize: 12, color: "var(--text-muted)" }}
              >
                {t("engines.noVoices")}
              </div>
            )}
            {shown.map((voice) => {
              const isFav = draft.favorite_voice_ids.includes(voice.id);
              const isOpen = openApplyId === voice.id;
              return (
                <div className="voice-item-card" key={voice.id}>
                  <div className="voice-item-info">
                    <span className="voice-gender-badge custom">★</span>
                    <div style={{ minWidth: 0 }}>
                      <div className="voice-item-top">
                        <strong>{voice.name}</strong>
                        <span className="voice-lang-badge">
                          {t(`engines.${draft.location}`)}
                        </span>
                      </div>
                      <div className="voice-item-desc">{voice.id}</div>
                    </div>
                  </div>
                  <div className="voice-item-actions">
                    <button
                      className="btn btn-sm"
                      onClick={() => onAudition(voice.id, `custom:${draft.id}`)}
                    >
                      <Play size={11} />
                      {t("engines.audition")}
                    </button>
                    <button
                      className={`btn btn-sm btn-icon ${isFav ? "btn-active" : ""}`}
                      disabled={busy}
                      title={t("voices.favTooltip")}
                      aria-label={t("engines.favorite")}
                      aria-pressed={isFav}
                      onClick={() =>
                        void run(async () => {
                          if (!isFav && draft.favorite_voice_ids.length >= 8) {
                            setStatus(t("voices.favLimitReached"));
                            return;
                          }
                          await persist({
                            ...draft,
                            favorite_voice_ids: isFav
                              ? draft.favorite_voice_ids.filter(
                                  (id) => id !== voice.id,
                                )
                              : [...draft.favorite_voice_ids, voice.id],
                          });
                        })
                      }
                    >
                      <Star size={12} fill={isFav ? "currentColor" : "none"} />
                    </button>
                    <div
                      className="popover-anchor"
                      onClick={(e) => e.stopPropagation()}
                    >
                      <button
                        className="btn btn-sm btn-primary"
                        onClick={() =>
                          setOpenApplyId(isOpen ? null : voice.id)
                        }
                      >
                        {t("engines.apply")} <ChevronDown size={11} />
                      </button>
                      {isOpen && (
                        <div
                          className="glass-strong apple-popover-menu align-right"
                          style={{ minWidth: 190 }}
                        >
                          {tracks.map((tr) => {
                            const isSame =
                              tr.tts_provider === `custom:${draft.id}` &&
                              tr.custom_voice_id === voice.id;
                            return (
                              <button
                                key={tr.id}
                                className="ctx-item"
                                onClick={() => {
                                  onApply(draft, voice, tr.id);
                                  setOpenApplyId(null);
                                }}
                              >
                                <span
                                  style={{
                                    display: "inline-flex",
                                    alignItems: "center",
                                    gap: 6,
                                  }}
                                >
                                  <span
                                    className="color-dot"
                                    style={{ background: tr.color }}
                                  />
                                  {tr.name}
                                </span>
                                {isSame && (
                                  <Check
                                    size={12}
                                    color="var(--accent-strong)"
                                  />
                                )}
                              </button>
                            );
                          })}
                          <div
                            style={{
                              height: 1,
                              background: "var(--glass-stroke)",
                              margin: "3px 4px",
                            }}
                          />
                          <button
                            className="ctx-item"
                            onClick={() => {
                              onApply(draft, voice, "__NEW__");
                              setOpenApplyId(null);
                            }}
                          >
                            <span
                              style={{
                                display: "inline-flex",
                                alignItems: "center",
                                gap: 6,
                                color: "var(--accent-strong)",
                                fontWeight: 700,
                              }}
                            >
                              <Plus size={12} /> {t("engines.newTrack")}
                            </span>
                          </button>
                        </div>
                      )}
                    </div>
                    <button
                      className="btn btn-sm btn-icon"
                      disabled={busy}
                      aria-label={t("engines.removeVoice")}
                      onClick={() =>
                        void run(() =>
                          persist({
                            ...draft,
                            voices: draft.voices.filter(
                              (v) => v.id !== voice.id,
                            ),
                            favorite_voice_ids:
                              draft.favorite_voice_ids.filter(
                                (id) => id !== voice.id,
                              ),
                          }),
                        )
                      }
                    >
                      <Trash2 size={12} />
                    </button>
                  </div>
                </div>
              );
            })}
          </div>

          <form
            style={{
              display: "grid",
              gridTemplateColumns: "1fr 1fr auto",
              gap: 6,
              paddingTop: 6,
              borderTop: "1px solid var(--glass-stroke)",
            }}
            onSubmit={(e) => {
              e.preventDefault();
              if (!voiceId.trim() || !voiceName.trim()) return;
              if (draft.voices.some((v) => v.id === voiceId.trim())) {
                setStatus(t("engines.duplicateVoice"));
                return;
              }
              void run(async () => {
                await persist({
                  ...draft,
                  voices: [
                    ...draft.voices,
                    { id: voiceId.trim(), name: voiceName.trim() },
                  ],
                });
                setVoiceName("");
                setVoiceId("");
              });
            }}
          >
            <input
              className="text-input"
              aria-label={t("engines.voiceName")}
              placeholder={t("engines.voiceName")}
              value={voiceName}
              onChange={(e) => setVoiceName(e.target.value)}
            />
            <input
              className="text-input"
              aria-label={t("engines.voiceId")}
              placeholder={t("engines.voiceId")}
              value={voiceId}
              onChange={(e) => setVoiceId(e.target.value)}
            />
            <button
              className="btn btn-sm btn-primary"
              disabled={busy || !voiceId.trim() || !voiceName.trim()}
            >
              <Plus size={12} />
              {t("engines.addVoice")}
            </button>
          </form>
        </>
      )}

      {status && (
        <p className="engine-status" role="status">
          {status}
        </p>
      )}
      {busy && <p role="status">{t("engines.working")}</p>}
    </section>
  );
}
