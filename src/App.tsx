import { IS_MAC, MOD_KEY, ALT_KEY } from "./platform";
import React, { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  ArrowLeft,
  ArrowUpDown,
  Check,
  ChevronDown,
  Clock,
  Copy,
  Download,
  ExternalLink,
  FileText,
  FolderOpen,
  FolderPlus,
  Globe,
  GripVertical,
  Layers,
  LayoutGrid,
  List,
  Mic,
  Magnet,
  Moon,
  Music,
  PanelRight,
  Pause,
  Pencil,
  Play,
  Plus,
  Redo2,
  RefreshCw,
  Scissors,
  Search,
  Settings,
  SkipBack,
  Sparkles,
  Star,
  Sun,
  Terminal,
  Trash2,
  Undo2,
  Volume2,
  X,
} from "lucide-react";
import { I18nProvider, SUPPORTED_LOCALES, useI18n, type LocaleCode } from "./i18n";
import {
  DEFAULT_FAV_GEMINI_VOICES,
  DEFAULT_FAV_SEED_VOICES,
  DEFAULT_FAV_FISH_VOICES,
  DEFAULT_FAV_ELEVENLABS_VOICES,
  GEMINI_24_LANGS_TOOLTIP,
  getVoiceMeta,
} from "./i18n/voicesMeta";
import { EngineRail } from "./EngineRail";
import { CustomEngineStudio } from "./components/CustomEngineStudio";
import { AboutModal } from "./components/AboutModal";
import { CostEstimateModal } from "./components/CostEstimateModal";
import { ExportModal } from "./components/ExportModal";
import { ImportScriptModal } from "./components/ImportScriptModal";
import { PronunciationModal } from "./components/PronunciationModal";
import { WaveformCanvas } from "./components/WaveformCanvas";
import type {
  AppSettings,
  CostEstimate,
  ExportResult,
  Project,
  ProjectSummary,
  ScriptLine,
  SoundAsset,
  TimelineClip,
  Track,
  UpdateCheckResult,
  VoiceProfile,
  FishCatalogVoice,
  FishCatalogPage,
  ElevenLabsVoiceItem,
} from "./types";

// Official ElevenLabs v3 Audio Tags (natural-language performance cues inside square brackets)
const ELEVENLABS_V3_TAG_GROUPS: {
  group: string;
  zhLabel: string;
  tags: { tag: string; label: string }[];
}[] = [
  {
    group: "Emotion",
    zhLabel: "情緒語氣",
    tags: [
      { tag: "[happy]", label: "開心" },
      { tag: "[excited]", label: "興奮" },
      { tag: "[sad]", label: "難過" },
      { tag: "[angry]", label: "生氣" },
      { tag: "[nervous]", label: "緊張" },
      { tag: "[frustrated]", label: "懊惱" },
      { tag: "[tired]", label: "疲憊" },
      { tag: "[sarcastically]", label: "諷刺" },
      { tag: "[curious]", label: "好奇" },
      { tag: "[warmly]", label: "溫暖" },
    ],
  },
  {
    group: "Volume & Pacing",
    zhLabel: "音量節奏",
    tags: [
      { tag: "[whispers]", label: "耳語低聲" },
      { tag: "[quietly]", label: "輕聲細語" },
      { tag: "[shouts]", label: "大喊" },
      { tag: "[loudly]", label: "大聲強調" },
      { tag: "[pauses]", label: "停頓" },
      { tag: "[rushed]", label: "急促加快" },
      { tag: "[slowly]", label: "放慢語速" },
      { tag: "[dramatically]", label: "戲劇張力" },
    ],
  },
  {
    group: "Reactions",
    zhLabel: "笑聲反應",
    tags: [
      { tag: "[laughs]", label: "大笑" },
      { tag: "[chuckles]", label: "輕笑" },
      { tag: "[giggles]", label: "咯咯笑" },
      { tag: "[sighs]", label: "嘆氣" },
      { tag: "[gasps]", label: "驚訝倒抽氣" },
      { tag: "[clears throat]", label: "清喉嚨" },
      { tag: "[sobs]", label: "啜泣" },
      { tag: "[stammers]", label: "結巴" },
      { tag: "[exhales]", label: "長吐氣" },
    ],
  },
];

declare const __APP_VERSION__: string;

// Official Gemini 3.8 Flash TTS Inline Vocal Tags (Point-in-time events inside transcript)
const OFFICIAL_TAG_GROUPS: {
  group: string;
  tags: { tag: string; label: string }[];
}[] = [
  {
    group: "笑聲",
    tags: [
      { tag: "<chuckle>", label: "輕笑" },
      { tag: "<laugh>", label: "大笑" },
      { tag: "<giggle>", label: "咯咯笑" },
      { tag: "<snicker>", label: "偷笑" },
      { tag: "<cheer>", label: "歡呼" },
    ],
  },
  {
    group: "停頓與呼吸",
    tags: [
      { tag: "<short pause>", label: "短停頓" },
      { tag: "<long pause>", label: "長停頓" },
      { tag: "<breath>", label: "吸氣" },
      { tag: "<heavy breath>", label: "深呼吸" },
      { tag: "<exhales>", label: "吐氣" },
      { tag: "<sigh>", label: "嘆氣" },
      { tag: "<phew>", label: "鬆口氣" },
      { tag: "<yawn>", label: "打哈欠" },
    ],
  },
  {
    group: "情緒反應",
    tags: [
      { tag: "<gasp>", label: "驚訝倒抽氣" },
      { tag: "<tsk>", label: "嘖一聲" },
      { tag: "<pff>", label: "噗嗤不屑" },
      { tag: "<groan>", label: "無奈呻吟" },
      { tag: "<snort>", label: "嗤鼻" },
      { tag: "<argh>", label: "懊惱" },
      { tag: "<sob>", label: "啜泣" },
    ],
  },
  {
    group: "喉嚨與聲量",
    tags: [
      { tag: "<throat-clearing>", label: "清喉嚨" },
      { tag: "<cough>", label: "咳嗽" },
      { tag: "<sneeze>", label: "打噴嚏" },
      { tag: "<whispers>", label: "壓低耳語" },
      { tag: "<shout>", label: "大喊" },
    ],
  },
];

// Universal cross-topic Turn-level Delivery Styles (speech_metadata.style)
const UNIVERSAL_STYLE_PRESETS: { label: string; value: string }[] = [
  { label: "自然聊天", value: "warm, relaxed conversational tone, natural pacing" },
  { label: "專業說書", value: "clear, articulate storytelling tone, engaging and steady" },
  { label: "沉穩播報", value: "calm, authoritative broadcast news anchor tone" },
  { label: "好奇追問", value: "curious, inquisitive tone with slightly rising intonation" },
  { label: "幽默調侃", value: "playful, light-hearted, slightly teasing with a smile" },
  { label: "溫柔感性", value: "gentle, empathetic, nostalgic and warm tone" },
  { label: "激動興奮", value: "energetic, excited, enthusiastic and fast-paced" },
  { label: "低聲神秘", value: "hushed, suspenseful, intimate whispering tone" },
];

const CONSENT_PHRASE =
  "I am the owner of this voice and I consent to Google using this voice to create a synthetic voice model.";

function formatTimecode(sec: number): string {
  const s = Math.max(0, sec);
  const mins = Math.floor(s / 60);
  const rem = s % 60;
  const whole = Math.floor(rem);
  const centi = Math.floor((rem - whole) * 100);
  return `${String(mins).padStart(2, "0")}:${String(whole).padStart(2, "0")}.${String(centi).padStart(2, "0")}`;
}

const SEED_TTS_TAG_GROUPS: { group: string; zhLabel: string; tags: { tag: string; label: string }[] }[] = [
  {
    group: "Emotion (31)",
    zhLabel: "情緒 (31)",
    tags: [
      { tag: "[happy]", label: "開心" },
      { tag: "[excited]", label: "興奮" },
      { tag: "[bored]", label: "無聊" },
      { tag: "[sad]", label: "難過" },
      { tag: "[distressed]", label: "苦惱" },
      { tag: "[angry]", label: "生氣" },
      { tag: "[nervous]", label: "緊張" },
      { tag: "[fearful]", label: "恐懼" },
      { tag: "[panicked]", label: "驚慌" },
      { tag: "[surprised]", label: "驚訝" },
      { tag: "[disgusted]", label: "厭惡" },
      { tag: "[curious]", label: "好奇" },
      { tag: "[puzzled]", label: "疑惑" },
      { tag: "[confident]", label: "自信" },
      { tag: "[serious]", label: "嚴肅" },
      { tag: "[commanding]", label: "命令威嚴" },
      { tag: "[pleading]", label: "懇求" },
      { tag: "[reassuring]", label: "安撫" },
      { tag: "[sarcastic]", label: "吐槽諷刺" },
      { tag: "[laughing]", label: "邊笑邊說" },
      { tag: "[crying]", label: "哭腔說話" },
      { tag: "[disappointed]", label: "失望" },
      { tag: "[hopeless]", label: "絕望" },
      { tag: "[desperate]", label: "焦急無奈" },
      { tag: "[frustrated]", label: "沮喪挫折" },
      { tag: "[worried]", label: "擔憂" },
      { tag: "[embarrassed]", label: "尷尬害羞" },
      { tag: "[guilty]", label: "內疚" },
      { tag: "[thoughtful]", label: "若有所思" },
      { tag: "[sympathetic]", label: "同情體貼" },
      { tag: "[indifferent]", label: "冷漠不在乎" },
    ],
  },
  {
    group: "Delivery (23)",
    zhLabel: "語氣節奏 (23)",
    tags: [
      { tag: "[very low pitch]", label: "極低音調" },
      { tag: "[low pitch]", label: "低沉音調" },
      { tag: "[high pitch]", label: "高音調" },
      { tag: "[very high pitch]", label: "極高音調" },
      { tag: "[very slow]", label: "極慢語速" },
      { tag: "[slow]", label: "放慢語速" },
      { tag: "[fast]", label: "加快語速" },
      { tag: "[very fast]", label: "極快語速" },
      { tag: "[hurried]", label: "匆忙急促" },
      { tag: "[stammering]", label: "結巴猶豫" },
      { tag: "[very quiet]", label: "極小聲" },
      { tag: "[quiet]", label: "小聲" },
      { tag: "[loud]", label: "大聲" },
      { tag: "[very loud]", label: "極大聲" },
      { tag: "[whispering]", label: "耳語低聲" },
      { tag: "[soft]", label: "輕柔" },
      { tag: "[shouting]", label: "大喊" },
      { tag: "[muttering]", label: "喃喃自語" },
      { tag: "[weak]", label: "虛弱無力" },
      { tag: "[tired]", label: "疲憊" },
      { tag: "[in pain]", label: "痛苦吃力" },
      { tag: "[panting]", label: "喘氣說話" },
      { tag: "[trembling]", label: "顫抖" },
    ],
  },
  {
    group: "Vocal (28)",
    zhLabel: "人聲動作 (28)",
    tags: [
      { tag: "[laughs]", label: "大笑" },
      { tag: "[chuckles]", label: "輕笑" },
      { tag: "[giggles]", label: "咯咯笑" },
      { tag: "[laughing hysterically]", label: "狂笑" },
      { tag: "[whimpers]", label: "嗚咽" },
      { tag: "[cries]", label: "哭泣" },
      { tag: "[sobs]", label: "抽泣" },
      { tag: "[wails]", label: "痛哭" },
      { tag: "[inhales]", label: "吸氣" },
      { tag: "[inhales deeply]", label: "深吸氣" },
      { tag: "[gasps]", label: "倒抽氣" },
      { tag: "[exhales]", label: "呼氣" },
      { tag: "[exhales sharply]", label: "急呼氣" },
      { tag: "[sighs]", label: "嘆氣" },
      { tag: "[pants]", label: "喘息" },
      { tag: "[wheezing]", label: "氣喘" },
      { tag: "[screams]", label: "尖叫" },
      { tag: "[scoffs]", label: "嗤笑" },
      { tag: "[clears throat]", label: "清喉嚨" },
      { tag: "[coughs]", label: "咳嗽" },
      { tag: "[grunts]", label: "哼聲" },
      { tag: "[groans]", label: "呻吟嘆息" },
      { tag: "[sniffs]", label: "吸鼻子" },
      { tag: "[sneezes]", label: "打噴嚏" },
      { tag: "[smacks lips]", label: "砸嘴" },
      { tag: "[clicks tongue]", label: "嘖舌" },
      { tag: "[yawns]", label: "打哈欠" },
      { tag: "[swallows]", label: "吞口水" },
    ],
  },
];

const SEED_CONTEXT_PRESETS = [
  { label: "Warm Podcast", zh: "輕鬆對談播客", value: "Two friends chatting naturally on a cozy podcast" },
  { label: "Storytelling", zh: "沉浸說書", value: "Engaging late-night storytelling with rich dynamics" },
  { label: "News Anchor", zh: "俐落新聞播報", value: "Crisp, confident modern broadcast anchor" },
  { label: "Playful Banter", zh: "幽默吐槽", value: "Playful, witty conversational banter" },
];

const TTS_TRANSLATE_LANGUAGES = [
  { code: "en-US", tag: "EN", label: "English (US)", englishName: "English (US)" },
  { code: "en-GB", tag: "EN-UK", label: "English (UK)", englishName: "English (UK)" },
  { code: "zh-TW", tag: "ZH-TW", label: "繁體中文（台灣）", englishName: "Traditional Chinese (Taiwan Mandarin)" },
  { code: "zh-CN", tag: "ZH-CN", label: "简体中文", englishName: "Simplified Chinese (Mandarin)" },
  { code: "ja-JP", tag: "JA", label: "日本語", englishName: "Japanese" },
  { code: "ko-KR", tag: "KO", label: "한국어", englishName: "Korean" },
  { code: "es-ES", tag: "ES", label: "Español", englishName: "Spanish" },
  { code: "fr-FR", tag: "FR", label: "Français", englishName: "French" },
  { code: "de-DE", tag: "DE", label: "Deutsch", englishName: "German" },
  { code: "it-IT", tag: "IT", label: "Italiano", englishName: "Italian" },
  { code: "pt-BR", tag: "PT", label: "Português (Brasil)", englishName: "Portuguese (Brazil)" },
  { code: "th-TH", tag: "TH", label: "ไทย", englishName: "Thai" },
  { code: "vi-VN", tag: "VI", label: "Tiếng Việt", englishName: "Vietnamese" },
  { code: "id-ID", tag: "ID", label: "Bahasa Indonesia", englishName: "Indonesian" },
  { code: "hi-IN", tag: "HI", label: "हिन्दी", englishName: "Hindi" },
  { code: "ar-EG", tag: "AR", label: "العربية", englishName: "Arabic" },
  { code: "ru-RU", tag: "RU", label: "Русский", englishName: "Russian" },
  { code: "nl-NL", tag: "NL", label: "Nederlands", englishName: "Dutch" },
  { code: "pl-PL", tag: "PL", label: "Polski", englishName: "Polish" },
  { code: "tr-TR", tag: "TR", label: "Türkçe", englishName: "Turkish" },
  { code: "sv-SE", tag: "SV", label: "Svenska", englishName: "Swedish" },
  { code: "uk-UA", tag: "UK", label: "Українська", englishName: "Ukrainian" },
  { code: "ro-RO", tag: "RO", label: "Română", englishName: "Romanian" },
  { code: "ta-IN", tag: "TA", label: "தமிழ்", englishName: "Tamil" },
];

export default function App() {
  const [settings, setSettings] = useState<AppSettings | null>(null);

  useEffect(() => {
    invoke<AppSettings>("get_settings").then((s) => {
      setSettings(s);
      document.documentElement.setAttribute("data-theme", s.theme || "light");
    });
    const unlisten = listen<AppSettings>("settings-updated", (evt) => {
      setSettings(evt.payload);
      document.documentElement.setAttribute("data-theme", evt.payload.theme || "light");
    });
    return () => {
      unlisten.then((u) => u());
    };
  }, []);

  if (!settings) {
    return (
      <div className="app-shell" style={{ justifyContent: "center", alignItems: "center" }}>
        <div className="glass" style={{ padding: "24px 32px", fontWeight: 700 }}>
          正在載入 HelioVox v{__APP_VERSION__}...
        </div>
      </div>
    );
  }

  return (
    <I18nProvider locale={(settings.locale as LocaleCode) || "zh-TW"}>
      <HelioVoxInner settings={settings} setSettings={setSettings} />
    </I18nProvider>
  );
}

function HelioVoxInner({
  settings,
  setSettings,
}: {
  settings: AppSettings;
  setSettings: React.Dispatch<React.SetStateAction<AppSettings | null>>;
}) {
  const { locale, t, presets } = useI18n();
  const [viewMode, setViewMode] = useState<"hub" | "studio">("hub");
  const [project, setProject] = useState<Project | null>(null);
  const [voices, setVoices] = useState<VoiceProfile[]>([]);
  const [selectedLineId, setSelectedLineId] = useState<string | null>(null);
  const [selectedClipId, setSelectedClipId] = useState<string | null>(null);
  const [tagGroupIdx, setTagGroupIdx] = useState<number>(0);
  const [pxPerSec, setPxPerSec] = useState<number>(80);
  const [snapEnabled, setSnapEnabled] = useState(true);
  const [snapGuidePx, setSnapGuidePx] = useState<number | null>(null);
  const [playheadSec, setPlayheadSec] = useState<number>(0);
  const [isPlaying, setIsPlaying] = useState<boolean>(false);
  const [busyMsg, setBusyMsg] = useState<string | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  // GPU-accelerated 60-120fps playhead refs (zero React re-renders during playback!)
  const playheadSecRef = useRef<number>(0);
  const pxPerSecRef = useRef<number>(80);
  const playheadElRef = useRef<HTMLDivElement | null>(null);
  const timecodeElRef = useRef<HTMLSpanElement | null>(null);
  const lanesScrollRef = useRef<HTMLDivElement | null>(null);
  const trackHeadersRef = useRef<HTMLDivElement | null>(null);
  const scriptListScrollRef = useRef<HTMLDivElement | null>(null);
  const rowHeightsRef = useRef(new Map<string, number>());
  const rowObserverRef = useRef<ResizeObserver | null>(null);
  const [rowVersion, setRowVersion] = useState(0);
  const [scriptViewport, setScriptViewport] = useState({ top: 0, height: 600 });
  const [visible, setVisible] = useState({ left: 0, right: 1200 });
  const scrollFrameRef = useRef(0);
  const scriptFrameRef = useRef(0);
  const clipsByTrack = useMemo(() => {
    const groups = new Map<string, TimelineClip[]>();
    for (const clip of project?.clips ?? []) { const group = groups.get(clip.track_id) ?? []; group.push(clip); groups.set(clip.track_id, group); }
    return groups;
  }, [project?.clips]);
  const offsets = useMemo(() => {
    const result = [0];
    for (const line of project?.lines ?? []) result.push(result[result.length - 1] + (rowHeightsRef.current.get(line.id) ?? 140) + 8);
    return result;
  }, [project?.lines, rowVersion]);
  const offsetsRef = useRef(offsets);
  offsetsRef.current = offsets;
  const virtualScript = (project?.lines.length ?? 0) > 40;
  const startIndex = offsets.findIndex((x) => x > scriptViewport.top);
  const scriptStart = virtualScript ? Math.max(0, (startIndex < 0 ? offsets.length - 1 : startIndex - 1) - 8) : 0;
  const endIndex = offsets.findIndex((x) => x > scriptViewport.top + scriptViewport.height);
  const scriptEnd = virtualScript ? Math.min(project?.lines.length ?? 0, (endIndex < 0 ? offsets.length - 1 : endIndex) + 8) : (project?.lines.length ?? 0);
  useEffect(() => {
    const lanes = lanesScrollRef.current, list = scriptListScrollRef.current;
    const updateLanes = () => { if (lanes) setVisible(v => Math.abs(v.left - lanes.scrollLeft) > 40 || v.right - v.left !== lanes.clientWidth ? { left: lanes.scrollLeft, right: lanes.scrollLeft + lanes.clientWidth } : v); };
    const updateList = () => { if (list) setScriptViewport({ top: list.scrollTop, height: list.clientHeight }); };
    const observer = new ResizeObserver(() => { updateLanes(); updateList(); });
    if (lanes) observer.observe(lanes); if (list) observer.observe(list);
    rowObserverRef.current = new ResizeObserver(entries => { let changed = false; for (const entry of entries) { const id = (entry.target as HTMLElement).dataset.lineId; const h = entry.borderBoxSize?.[0]?.blockSize ?? entry.contentRect.height; if (id && Math.abs((rowHeightsRef.current.get(id) ?? 0) - h) > 0.5) { rowHeightsRef.current.set(id, h); changed = true; } } if (changed) setRowVersion(v => v + 1); });
    updateLanes(); updateList();
    return () => { observer.disconnect(); rowObserverRef.current?.disconnect(); rowObserverRef.current = null; cancelAnimationFrame(scrollFrameRef.current); cancelAnimationFrame(scriptFrameRef.current); };
  }, [viewMode, !!project]);

  useEffect(() => {
    const observer = rowObserverRef.current;
    if (!observer) return;
    observer.disconnect();
    scriptListScrollRef.current?.querySelectorAll("[data-line-id]").forEach(node => observer.observe(node));
  });
  const [settingsSavedVisible, setSettingsSavedVisible] = useState<boolean>(false);
  const [settingsSavedFading, setSettingsSavedFading] = useState<boolean>(false);
  const settingsSavedTimerRef = useRef<number | null>(null);
  const settingsFadeTimerRef = useRef<number | null>(null);

  useEffect(() => {
    pxPerSecRef.current = pxPerSec;
    if (playheadElRef.current) {
      playheadElRef.current.style.transform = `translate3d(${playheadSecRef.current * pxPerSec}px, 0, 0)`;
    }
  }, [pxPerSec]);

  const zoomAtPlayhead = (next: number) => {
    const old = pxPerSecRef.current;
    const sc = lanesScrollRef.current;
    const target = sc ? Math.max(0, sc.scrollLeft + playheadSecRef.current * (next - old)) : 0;
    pxPerSecRef.current = next;
    setPxPerSec(next);
    requestAnimationFrame(() => {
      if (sc) { programmaticScrollAtRef.current = performance.now(); sc.scrollLeft = target; lastScrollLeftRef.current = sc.scrollLeft; }
    });
  };

  // Keep the last pointer position alive while scrolling changes timeline coordinates.
  const edgeDrag = (initialX: number, update: (x: number, alt: boolean) => void) => {
    let x = initialX, alt = false, frame = 0;
    const tick = () => {
      const sc = lanesScrollRef.current;
      if (sc) {
        const rect = sc.getBoundingClientRect();
        const distance = x < rect.left + 48 ? x - (rect.left + 48) : x > rect.right - 48 ? x - (rect.right - 48) : 0;
        if (distance) {
          programmaticScrollAtRef.current = performance.now();
          sc.scrollLeft += Math.sign(distance) * Math.min(28, Math.abs(distance) * 0.25);
          lastScrollLeftRef.current = sc.scrollLeft;
          update(x, alt);
        }
      }
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return {
      move: (event: MouseEvent) => { x = event.clientX; alt = event.altKey; update(x, alt); },
      stop: () => cancelAnimationFrame(frame),
    };
  };

  const seekPlayhead = useCallback((sec: number) => {
    const clamped = Math.max(0, sec);
    playheadSecRef.current = clamped;
    setPlayheadSec(clamped);
    if (playheadElRef.current) {
      playheadElRef.current.style.transform = `translate3d(${clamped * pxPerSecRef.current}px, 0, 0)`;
    }
    if (timecodeElRef.current) {
      timecodeElRef.current.textContent = formatTimecode(clamped);
    }
  }, []);

  // Undo/Redo stacks (up to 100 steps)
  const [undoStack, setUndoStack] = useState<Project[]>([]);
  const [redoStack, setRedoStack] = useState<Project[]>([]);

  // 2-Tab Right Inspector + Collapsible State + Invisible Edge-Drag Panel Sizes
  const [inspectorTab, setInspectorTab] = useState<"director" | "clip">("director");
  const [inspectorOpen, setInspectorOpen] = useState<boolean>(true);
  const [inspectorWidth, setInspectorWidth] = useState<number>(370);
  const [timelineHeight, setTimelineHeight] = useState<number>(305);

  // Apple-style popover menus & v1.5.1 signature polish states
  const [hubViewMode, setHubViewMode] = useState<"grid" | "list">(() => {
    try {
      return localStorage.getItem("heliovox_hub_view") === "list" ? "list" : "grid";
    } catch {
      return "grid";
    }
  });
  const [hubSortBy, setHubSortBy] = useState<"newest" | "oldest" | "name_asc" | "name_desc">(() => {
    try {
      const saved = localStorage.getItem("heliovox_hub_sort");
      if (saved === "oldest" || saved === "name_asc" || saved === "name_desc") return saved;
    } catch {
      // ignore
    }
    return "newest";
  });
  const [addTrackMenuOpen, setAddTrackMenuOpen] = useState<boolean>(false);
  const [smartEditMenuOpen, setSmartEditMenuOpen] = useState<boolean>(false);
  const [aiCoPilotBanner, setAiCoPilotBanner] = useState<string | null>(null);
  const [aiGlowingId, setAiGlowingId] = useState<string | null>(null);
  const [activeSpeakingLineId, setActiveSpeakingLineId] = useState<string | null>(null);
  const activeSpeakingLineRef = useRef<string | null>(null);
  const isPlayingRef = useRef<boolean>(false);
  const autoFollowRef = useRef<boolean>(true);
  const programmaticScrollAtRef = useRef<number>(0);
  const lastScrollLeftRef = useRef<number>(0);
  const prevZoomRef = useRef<number | null>(null);
  const aiBannerTimerRef = useRef<number | null>(null);
  const aiGlowTimerRef = useRef<number | null>(null);

  useEffect(() => {
    isPlayingRef.current = isPlaying;
  }, [isPlaying]);

  // Native non-passive wheel + WebKit gesture listeners for silky macOS Trackpad pinch-to-zoom & Option+Wheel zoom
  useEffect(() => {
    const el = lanesScrollRef.current;
    if (!el || viewMode !== "studio" || !project) return;

    let gestureActive = false;
    let gestureBasePx = pxPerSecRef.current;
    let gestureAnchorSec = 0;
    let gestureCursorX = 0;

    const applyZoom = (nextPx: number, anchorSec: number, cursorX: number) => {
      const clamped = Math.max(24, Math.min(160, Math.round(nextPx * 100) / 100));
      if (Math.abs(clamped - pxPerSecRef.current) < 0.02) return;
      pxPerSecRef.current = clamped;
      setPxPerSec(clamped);
      const nextScrollLeft = Math.max(0, anchorSec * clamped - cursorX);
      programmaticScrollAtRef.current = performance.now();
      requestAnimationFrame(() => {
        if (lanesScrollRef.current) {
          lanesScrollRef.current.scrollLeft = nextScrollLeft;
          lastScrollLeftRef.current = nextScrollLeft;
        }
      });
    };

    const onGestureStart = (ev: Event) => {
      const e = ev as unknown as { preventDefault: () => void; clientX?: number; scale?: number };
      e.preventDefault();
      gestureActive = true;
      gestureBasePx = pxPerSecRef.current;
      const rect = el.getBoundingClientRect();
      gestureCursorX = typeof e.clientX === "number" ? e.clientX - rect.left : rect.width * 0.5;
      gestureAnchorSec = (el.scrollLeft + gestureCursorX) / gestureBasePx;
    };

    const onGestureChange = (ev: Event) => {
      const e = ev as unknown as { preventDefault: () => void; scale?: number };
      e.preventDefault();
      if (!gestureActive || typeof e.scale !== "number") return;
      // 1:1 natural finger tracking with gentle damping (pow 0.75) so zoom feels controlled like Logic Pro
      const dampedScale = Math.pow(Math.max(0.2, e.scale), 0.75);
      applyZoom(gestureBasePx * dampedScale, gestureAnchorSec, gestureCursorX);
    };

    const onGestureEnd = () => {
      gestureActive = false;
    };

    const onNativeWheel = (e: WheelEvent) => {
      if (e.ctrlKey || e.altKey) {
        e.preventDefault();
        if (gestureActive && e.ctrlKey) return; // avoid double-scaling if WebKit emits both gesture & ctrl+wheel
        const rect = el.getBoundingClientRect();
        const cursorX = e.clientX - rect.left;
        const curPx = pxPerSecRef.current;
        const anchorSec = (el.scrollLeft + cursorX) / curPx;
        // Proportional exponential curve: gentle for trackpad pinch, smooth for Option+Wheel
        const sensitivity = e.ctrlKey ? 0.0045 : 0.0025;
        const clampedDelta = Math.max(-28, Math.min(28, e.deltaY));
        const factor = Math.exp(-clampedDelta * sensitivity);
        applyZoom(curPx * factor, anchorSec, cursorX);
      } else if (
        isPlayingRef.current &&
        (Math.abs(e.deltaX) > 1.5 || (e.shiftKey && Math.abs(e.deltaY) > 1.5))
      ) {
        autoFollowRef.current = false;
      }
    };

    el.addEventListener("gesturestart", onGestureStart, { passive: false } as AddEventListenerOptions);
    el.addEventListener("gesturechange", onGestureChange, { passive: false } as AddEventListenerOptions);
    el.addEventListener("gestureend", onGestureEnd);
    el.addEventListener("wheel", onNativeWheel, { passive: false });
    return () => {
      el.removeEventListener("gesturestart", onGestureStart);
      el.removeEventListener("gesturechange", onGestureChange);
      el.removeEventListener("gestureend", onGestureEnd);
      el.removeEventListener("wheel", onNativeWheel);
    };
  }, [viewMode, project?.id]);

  useEffect(() => {
    if (!addTrackMenuOpen && !smartEditMenuOpen) return;
    const close = () => {
      setAddTrackMenuOpen(false);
      setSmartEditMenuOpen(false);
    };
    window.addEventListener("click", close);
    return () => window.removeEventListener("click", close);
  }, [addTrackMenuOpen, smartEditMenuOpen]);

  // Clip Clipboard & Custom Liquid Glass Context Menu (replaces WebKit default Reload)
  const [clipboardClip, setClipboardClip] = useState<TimelineClip | null>(null);
  const [contextMenu, setContextMenu] = useState<
    | null
    | {
        x: number;
        y: number;
        openUp: boolean;
        kind: "clip" | "lane";
        clipId?: string;
        trackId: string;
        atSec: number;
      }
  >(null);

  useEffect(() => {
    if (!contextMenu) return;
    const close = () => setContextMenu(null);
    const onEsc = (e: KeyboardEvent) => {
      if (e.key === "Escape") setContextMenu(null);
    };
    window.addEventListener("click", close);
    window.addEventListener("keydown", onEsc);
    return () => {
      window.removeEventListener("click", close);
      window.removeEventListener("keydown", onEsc);
    };
  }, [contextMenu]);

  // Modals
  const [activeModal, setActiveModal] = useState<
    null | "projects" | "voices" | "sounds" | "import" | "settings" | "export" | "cost" | "about" | "translate" | "pronunciation"
  >(null);

  // Translate / Multi-language Dub Modal state
  const [translateSource, setTranslateSource] = useState<{ projectDir: string | null; name: string } | null>(null);
  const [translateTargetCode, setTranslateTargetCode] = useState<string>("en-US");
  const [translateNewName, setTranslateNewName] = useState<string>("");
  const [translateKeepBgm, setTranslateKeepBgm] = useState<boolean>(true);
  const [translateAutoTts, setTranslateAutoTts] = useState<boolean>(false);
  const [translating, setTranslating] = useState<boolean>(false);

  // Settings & Updater state
  const [settingsTab, setSettingsTab] = useState<"general" | "ai" | "audio_api" | "mcp" | "updates">("general");
  const [mcpSnippetTab, setMcpSnippetTab] = useState<"json" | "prompt">("json");
  const [showMcpToken, setShowMcpToken] = useState<boolean>(false);
  const [mcpBinaryPath, setMcpBinaryPath] = useState<string>("heliovox-mcp");
  const [updateResult, setUpdateResult] = useState<UpdateCheckResult | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState<boolean>(false);
  const [updateBannerDismissed, setUpdateBannerDismissed] = useState<boolean>(false);
  const autoCheckedUpdatesRef = useRef<boolean>(false);

  // Silent background update check once on startup (2.5s delay, never blocks launch or shows errors)
  useEffect(() => {
    if (autoCheckedUpdatesRef.current) return;
    if (settings.auto_check_updates === false) return;
    const timer = window.setTimeout(() => {
      if (autoCheckedUpdatesRef.current) return;
      autoCheckedUpdatesRef.current = true;
      void invoke<UpdateCheckResult>("check_for_updates")
        .then((res) => {
          setUpdateResult(res);
          if (res.update_available) {
            try {
              const skipped = window.localStorage.getItem("heliovox_skipped_update_version");
              if (skipped && skipped === res.latest_version) {
                setUpdateBannerDismissed(true);
              }
            } catch {
              // ignore storage errors
            }
          }
        })
        .catch(() => {
          // silent fail on offline / rate-limit
        });
    }, 2500);
    return () => window.clearTimeout(timer);
  }, [settings.auto_check_updates]);

  // Voice Studio Provider + Subtab + Filters + Quick-Slot Favorites
  const [voiceProvider, setVoiceProvider] = useState<string>("gemini");
  const [voiceSubTab, setVoiceSubTab] = useState<"browse" | "clone">("browse");
  const [voiceSearch, setVoiceSearch] = useState<string>("");
  const [voiceGenderFilter, setVoiceGenderFilter] = useState<"all" | "female" | "male" | "fav" | "cloned">("all");
  const [seedLangFilter, setSeedLangFilter] = useState<"all" | "multi" | "zh" | "en">("all");
  const [voiceTargetTrackId, setVoiceTargetTrackId] = useState<string | null>(null);
  const [applyPopoverVoiceId, setApplyPopoverVoiceId] = useState<string | null>(null);
  const [seedVoices, setSeedVoices] = useState<VoiceProfile[]>([]);
  const [fishVoices, setFishVoices] = useState<VoiceProfile[]>([]);
  const [elevenlabsVoices, setElevenlabsVoices] = useState<VoiceProfile[]>([]);
  const [elMyVoices, setElMyVoices] = useState<ElevenLabsVoiceItem[]>([]);
  const [elSharedVoices, setElSharedVoices] = useState<ElevenLabsVoiceItem[]>([]);
  const [elCategory, setElCategory] = useState<
    "all" | "preset_female" | "preset_male" | "fav" | "my_voices" | "shared"
  >("all");
  const [elSearchQuery, setElSearchQuery] = useState<string>("");
  const [elLoading, setElLoading] = useState<boolean>(false);
  const [showElKey, setShowElKey] = useState<boolean>(false);
  const [newElVoiceId, setNewElVoiceId] = useState<string>("");
  const [newElVoiceName, setNewElVoiceName] = useState<string>("");
  const [elTagGroupIdx, setElTagGroupIdx] = useState<number>(0);
  const [seedTagGroupIdx, setSeedTagGroupIdx] = useState<number>(0);
  const [showSeedKey, setShowSeedKey] = useState<boolean>(false);
  const [showFishKey, setShowFishKey] = useState<boolean>(false);
  const [newSeedSpeakerId, setNewSeedSpeakerId] = useState<string>("");
  const [newSeedSpeakerName, setNewSeedSpeakerName] = useState<string>("");
  const [newFishVoiceId, setNewFishVoiceId] = useState<string>("");
  const [newFishVoiceName, setNewFishVoiceName] = useState<string>("");
  const [fishCategory, setFishCategory] = useState<
    "all" | "preset_female" | "preset_male" | "fav" | "cloned" | "community" | "trending"
  >("all");
  const [fishCatalogItems, setFishCatalogItems] = useState<FishCatalogVoice[]>([]);
  const [fishCatalogTotal, setFishCatalogTotal] = useState<number>(0);
  const [fishCatalogPage, setFishCatalogPage] = useState<number>(1);
  const [fishCatalogLoading, setFishCatalogLoading] = useState<boolean>(false);
  const [fishQuery, setFishQuery] = useState<string>("");
  const [fishLangFilter, setFishLangFilter] = useState<string>("all");
  const [fishTagFilter, setFishTagFilter] = useState<string>("all");
  const [fishClonedRemote, setFishClonedRemote] = useState<FishCatalogVoice[]>([]);

  const activeTtsProvider: "gemini" | "seed" | "fish" | "elevenlabs" =
    settings.tts_provider === "seed"
      ? "seed"
      : settings.tts_provider === "fish"
      ? "fish"
      : settings.tts_provider === "elevenlabs"
      ? "elevenlabs"
      : "gemini";
  const favGeminiIds = useMemo(
    () => (Array.isArray(settings.favorite_gemini_voices) ? settings.favorite_gemini_voices : DEFAULT_FAV_GEMINI_VOICES),
    [settings.favorite_gemini_voices]
  );
  const favSeedIds = useMemo(
    () => (Array.isArray(settings.favorite_seed_voices) ? settings.favorite_seed_voices : DEFAULT_FAV_SEED_VOICES),
    [settings.favorite_seed_voices]
  );
  const favFishIds = useMemo(
    () => (Array.isArray(settings.favorite_fish_voices) ? settings.favorite_fish_voices : DEFAULT_FAV_FISH_VOICES),
    [settings.favorite_fish_voices]
  );
  const favElevenlabsIds = useMemo(
    () =>
      Array.isArray(settings.favorite_elevenlabs_voices)
        ? settings.favorite_elevenlabs_voices
        : DEFAULT_FAV_ELEVENLABS_VOICES,
    [settings.favorite_elevenlabs_voices]
  );

  const toggleFavVoice = useCallback(
    async (provider: "gemini" | "seed" | "fish" | "elevenlabs", voiceId: string) => {
      const cur =
        provider === "seed"
          ? favSeedIds
          : provider === "fish"
          ? favFishIds
          : provider === "elevenlabs"
          ? favElevenlabsIds
          : favGeminiIds;
      const exists = cur.includes(voiceId);
      if (!exists && cur.length >= 8) {
        setToast(t("voices.favLimitReached"));
        window.setTimeout(() => setToast(null), 2600);
        return;
      }
      const nextList = exists ? cur.filter((x) => x !== voiceId) : [...cur, voiceId];
      const nextSettings: AppSettings =
        provider === "seed"
          ? { ...settings, favorite_seed_voices: nextList }
          : provider === "fish"
          ? { ...settings, favorite_fish_voices: nextList }
          : provider === "elevenlabs"
          ? { ...settings, favorite_elevenlabs_voices: nextList }
          : { ...settings, favorite_gemini_voices: nextList };
      setSettings(nextSettings);
      await invoke("update_settings", { settings: nextSettings }).catch(() => {});
    },
    [favGeminiIds, favSeedIds, favFishIds, favElevenlabsIds, settings, setSettings, t]
  );

  const loadSeedVoices = useCallback(async () => {
    try {
      const list = await invoke<VoiceProfile[]>("list_seed_voices");
      setSeedVoices(list);
    } catch {
      // ignore
    }
  }, []);

  const loadFishVoices = useCallback(async () => {
    try {
      const list = await invoke<VoiceProfile[]>("list_fish_voices");
      setFishVoices(list);
    } catch {
      // ignore
    }
  }, []);

  const loadElevenlabsVoices = useCallback(async () => {
    try {
      const list = await invoke<VoiceProfile[]>("list_elevenlabs_voices");
      setElevenlabsVoices(list);
    } catch {
      // ignore
    }
  }, []);

  const fetchElMyVoices = useCallback(async () => {
    if (!(settings.elevenlabs_api_key || "").trim()) return;
    setElLoading(true);
    try {
      const list = await invoke<ElevenLabsVoiceItem[]>("fetch_elevenlabs_my_voices");
      setElMyVoices(list);
    } catch (e) {
      setToast(String(e));
      window.setTimeout(() => setToast(null), 3000);
    } finally {
      setElLoading(false);
    }
  }, [settings.elevenlabs_api_key]);

  const fetchElSharedVoices = useCallback(
    async (queryOverride?: string) => {
      if (!(settings.elevenlabs_api_key || "").trim()) return;
      setElLoading(true);
      try {
        const list = await invoke<ElevenLabsVoiceItem[]>("search_elevenlabs_shared_voices", {
          query: queryOverride ?? elSearchQuery,
          pageSize: 24,
        });
        setElSharedVoices(list);
      } catch (e) {
        setToast(String(e));
        window.setTimeout(() => setToast(null), 3000);
      } finally {
        setElLoading(false);
      }
    },
    [settings.elevenlabs_api_key, elSearchQuery]
  );

  const fetchFishCatalog = useCallback(
    async (opts: {
      mode: "community" | "trending" | "cloned";
      page?: number;
      append?: boolean;
      query?: string;
      lang?: string;
      tag?: string;
    }) => {
      if (!(settings.fish_api_key || "").trim()) return;
      const page = opts.page ?? 1;
      setFishCatalogLoading(true);
      try {
        const res = await invoke<FishCatalogPage>("sync_fish_voices", {
          pageNumber: page,
          pageSize: 24,
          sortBy: opts.mode === "cloned" ? "created_at" : "task_count",
          selfOnly: opts.mode === "cloned",
          query: opts.mode === "community" ? (opts.query ?? fishQuery) : undefined,
          language: opts.mode === "cloned" ? undefined : (opts.lang ?? fishLangFilter),
          tag: opts.mode === "cloned" ? undefined : (opts.tag ?? fishTagFilter),
        });
        if (opts.mode === "cloned") {
          setFishClonedRemote(res.items);
        } else {
          setFishCatalogTotal(res.total);
          setFishCatalogPage(res.page_number);
          setFishCatalogItems((prev) =>
            opts.append
              ? [
                  ...prev,
                  ...res.items.filter((x) => !prev.some((p) => p.id === x.id)),
                ]
              : res.items
          );
        }
      } catch (e) {
        setToast(String(e));
        window.setTimeout(() => setToast(null), 2800);
      } finally {
        setFishCatalogLoading(false);
      }
    },
    [settings.fish_api_key, fishQuery, fishLangFilter, fishTagFilter]
  );

  const ensureFishVoiceSaved = useCallback(
    async (voiceId: string, title: string, lang: string) => {
      if (fishVoices.some((v) => v.google_voice_id === voiceId)) return;
      const item: VoiceProfile = {
        id: `fish_saved_${voiceId}`,
        display_name: title || voiceId,
        kind: "fish_community",
        google_voice_id: voiceId,
        language_code: lang || "multi",
      };
      const nextCustom = [item, ...(settings.fish_custom_voices || [])];
      const nextSettings: AppSettings = { ...settings, fish_custom_voices: nextCustom };
      setSettings(nextSettings);
      await invoke("update_settings", { settings: nextSettings }).catch(() => {});
      await loadFishVoices();
    },
    [fishVoices, settings, setSettings, loadFishVoices]
  );

  useEffect(() => {
    if (activeModal === "voices" && voiceProvider === "fish" && (settings.fish_api_key || "").trim()) {
      if (fishCategory === "trending") {
        void fetchFishCatalog({ mode: "trending", page: 1, append: false, lang: fishLangFilter, tag: fishTagFilter });
      } else if (fishCategory === "community") {
        void fetchFishCatalog({ mode: "community", page: 1, append: false, query: fishQuery, lang: fishLangFilter, tag: fishTagFilter });
      } else if (fishCategory === "cloned") {
        void fetchFishCatalog({ mode: "cloned", page: 1, append: false });
      }
    }
  }, [activeModal, voiceProvider, fishCategory, fishLangFilter, fishTagFilter, settings.fish_api_key]);

  useEffect(() => {
    void loadSeedVoices();
  }, [loadSeedVoices, settings.seed_custom_voices]);

  useEffect(() => {
    void loadFishVoices();
  }, [loadFishVoices, settings.fish_custom_voices]);

  useEffect(() => {
    void loadElevenlabsVoices();
  }, [loadElevenlabsVoices, settings.elevenlabs_custom_voices]);

  const switchTtsProvider = useCallback(
    async (nextProvider: "gemini" | "seed" | "fish" | "elevenlabs") => {
      if (nextProvider === activeTtsProvider) return;
      const next: AppSettings = { ...settings, tts_provider: nextProvider };
      setSettings(next);
      try {
        const saved = await invoke<AppSettings>("update_settings", { settings: next });
        setSettings(saved);
      } catch {
        // ignore
      }
      setToast(
        nextProvider === "seed"
          ? t("engine.switchedSeed")
          : nextProvider === "fish"
          ? t("engine.switchedFish")
          : nextProvider === "elevenlabs"
          ? "已切換預設引擎為 ElevenLabs"
          : t("engine.switchedGemini")
      );
      window.setTimeout(() => setToast(null), 2800);
    },
    [activeTtsProvider, settings, setSettings, t]
  );

  // Projects state
  const [projectList, setProjectList] = useState<ProjectSummary[]>([]);
  const [renamingProjectDir, setRenamingProjectDir] = useState<string | null>(null);
  const [renamingProjectName, setRenamingProjectName] = useState("");
  const renamePendingRef = useRef(false);
  const [newProjName, setNewProjName] = useState<string>("");

  // Import state
  const [importText, setImportText] = useState<string>("");
  const [importMode, setImportMode] = useState<"both" | "tts_only" | "display_only">("both");

  // Cost state
  const [costEst, setCostEst] = useState<CostEstimate | null>(null);
  const [costOnlyMissing, setCostOnlyMissing] = useState<boolean>(true);

  // Sound Library state (8 tabs: favorites | ai | builtin | jplab | mixkit | unminus | openverse | online)
  const [soundTab, setSoundTab] = useState<"favorites" | "ai" | "builtin" | "jplab" | "mixkit" | "unminus" | "openverse" | "online">("builtin");
  const [builtinSounds, setBuiltinSounds] = useState<SoundAsset[]>([]);
  const [builtinCategory, setBuiltinCategory] = useState<string>("all");
  const [builtinFilter, setBuiltinFilter] = useState<string>("");
  const [jpCategory, setJpCategory] = useState<string>("anime");
  const [jpQuery, setJpQuery] = useState<string>("");
  const [jpSounds, setJpSounds] = useState<SoundAsset[]>([]);
  const [mixkitKind, setMixkitKind] = useState<"music" | "sfx">("music");
  const [mixkitQuery, setMixkitQuery] = useState<string>("");
  const [mixkitSounds, setMixkitSounds] = useState<SoundAsset[]>([]);
  const [unminusQuery, setUnminusQuery] = useState<string>("");
  const [unminusSounds, setUnminusSounds] = useState<SoundAsset[]>([]);
  const [openverseCategory, setOpenverseCategory] = useState<"all" | "music" | "sfx">("all");
  const [openverseQuery, setOpenverseQuery] = useState<string>("piano");
  const [openverseSounds, setOpenverseSounds] = useState<SoundAsset[]>([]);
  const [onlineSounds, setOnlineSounds] = useState<SoundAsset[]>([]);
  const [aiMusicList, setAiMusicList] = useState<SoundAsset[]>([]);
  const [aiPrompt, setAiPrompt] = useState<string>("");
  const [aiModel, setAiModel] = useState<"lyria-3-clip-preview" | "lyria-3.5" | "elevenlabs_music_v2">("lyria-3-clip-preview");
  const [aiDurationSec, setAiDurationSec] = useState<string>("30");
  const [aiInstrumental, setAiInstrumental] = useState<boolean>(true);
  const [aiGenerating, setAiGenerating] = useState<boolean>(false);
  const [renamingAiId, setRenamingAiId] = useState<string | null>(null);
  const [renamingAiText, setRenamingAiText] = useState<string>("");
  const [soundQuery, setSoundQuery] = useState<string>("whoosh");
  const [soundPage, setSoundPage] = useState<number>(1);
  const [soundTargetTrackId, setSoundTargetTrackId] = useState<string>("");
  const previewAudioRef = useRef<HTMLAudioElement | null>(null);
  const previewReqIdRef = useRef<number>(0);
  const [previewingSoundId, setPreviewingSoundId] = useState<string | null>(null);
  const [clipDragHud, setClipDragHud] = useState<string | null>(null);

  // Track vertical drag-to-reorder state
  const [draggingTrackId, setDraggingTrackId] = useState<string | null>(null);
  const [dragOverTrackId, setDragOverTrackId] = useState<string | null>(null);
  const [dragOverPosition, setDragOverPosition] = useState<"before" | "after">("before");

  // Voice replication form
  const [newVoiceName, setNewVoiceName] = useState("");
  const [newVoiceLang, setNewVoiceLang] = useState("en-US");
  const [newVoiceSource, setNewVoiceSource] = useState("");
  const [newVoiceConsent, setNewVoiceConsent] = useState("");
  const [auditionText, setAuditionText] = useState(presets.auditionSample);
  const [auditionEdited, setAuditionEdited] = useState(false);

  // Auto-adapt audition sample when user switches UI language (unless they customized it)
  useEffect(() => {
    if (!auditionEdited) {
      setAuditionText(presets.auditionSample);
    }
  }, [locale, presets.auditionSample, auditionEdited]);

  // Export & Settings form
  const [exportFormat, setExportFormat] = useState<"mp3" | "m4a" | "wav">("mp3");
  const [exportLufs, setExportLufs] = useState(true);
  const enhancePreviewCacheRef = useRef(new Map<string, string>());
  const enhanceAudioRef = useRef<HTMLAudioElement | null>(null);
  const enhanceRequestRef = useRef(0);
  const [auditionEnhanceMode, setAuditionEnhanceMode] = useState<"orig" | "broadcast" | "ai_denoise" | null>(null);
  const [auditionEnhanceLoading, setAuditionEnhanceLoading] = useState(false);
  const [voiceEnhance, setVoiceEnhance] = useState<"off" | "broadcast" | "ai_denoise">("off");
  const [exportSrt, setExportSrt] = useState(true);
  const [srtMaxChars, setSrtMaxChars] = useState(14);
  const [srtStripPunct, setSrtStripPunct] = useState(true);
  const [exportStems, setExportStems] = useState(false);
  const [showApiKey, setShowApiKey] = useState(false);

  // Playback engine refs
  const audioPoolRef = useRef<HTMLAudioElement[]>([]);
  const rafRef = useRef<number | null>(null);
  const playStartWallRef = useRef<number>(0);
  const playStartSecRef = useRef<number>(0);
  const triggeredClipsRef = useRef<Set<string>>(new Set());

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    setTimeout(() => setToast((cur) => (cur === msg ? null : cur)), 4200);
  }, []);

  const refreshProjects = useCallback(async () => {
    const list = await invoke<ProjectSummary[]>("list_projects");
    setProjectList(list);
  }, []);

  const saveProjectName = async (projectDir: string) => {
    if (renamePendingRef.current) return;
    renamePendingRef.current = true;
    try {
      const name = await invoke<string>("rename_project", { projectDir, newName: renamingProjectName });
      setProject((current) => current?.project_dir === projectDir ? { ...current, name } : current);
      setRenamingProjectDir(null);
      await refreshProjects();
      showToast(t("hub.renamed", { name }));
    } catch (err) {
      showToast(String(err));
    } finally {
      renamePendingRef.current = false;
    }
  };

  const projectNameEditor = (ps: ProjectSummary) => (
    <span style={{ display: "flex", alignItems: "center", gap: 4, minWidth: 0, width: "100%" }} onDoubleClick={(e) => e.stopPropagation()}>
      <input
        className="input"
        style={{ minWidth: 0, width: "100%" }}
        autoFocus
        value={renamingProjectName}
        onChange={(e) => setRenamingProjectName(e.target.value)}
        onClick={(e) => e.stopPropagation()}
        onKeyDown={(e) => {
          e.stopPropagation();
          if (e.key === "Enter") { e.preventDefault(); void saveProjectName(ps.project_dir); }
          if (e.key === "Escape") setRenamingProjectDir(null);
        }}
      />
      <button className="btn btn-sm btn-icon" title={t("hub.rename")} onClick={(e) => { e.stopPropagation(); void saveProjectName(ps.project_dir); }}>
        <Check size={13} />
      </button>
    </span>
  );

  const renameProjectButton = (ps: ProjectSummary) => (
    <button className="btn btn-sm btn-icon" title={t("hub.rename")} onClick={(e) => {
      e.stopPropagation();
      setRenamingProjectName(ps.name);
      setRenamingProjectDir(ps.project_dir);
    }} onDoubleClick={(e) => e.stopPropagation()}>
      <Pencil size={13} />
    </button>
  );

  // Initial load
  useEffect(() => {
    (async () => {
      try {
        const [list, v, bs, mcpBin] = await Promise.all([
          invoke<ProjectSummary[]>("list_projects"),
          invoke<VoiceProfile[]>("list_voices"),
          invoke<SoundAsset[]>("list_builtin_sounds"),
          invoke<string>("get_mcp_binary_path"),
        ]);
        setProjectList(list);
        setVoices(v);
        setBuiltinSounds(bs);
        setMcpBinaryPath(mcpBin);
      } catch (e) {
        showToast(`初始化失敗：${String(e)}`);
      }
    })();

    const unlistenProj = listen<Project>("project-updated", (evt) => {
      setProject(evt.payload);
      showToast("已即時同步 MCP 更新");
    });
    return () => {
      unlistenProj.then((u) => u());
    };
  }, [showToast]);

  const enterProject = useCallback((p: Project) => {
    setProject(p);
    setUndoStack([]);
    setRedoStack([]);
    setSelectedLineId(p.lines[0]?.id || null);
    setSelectedClipId(null);
    setPlayheadSec(0);
    const bgm = p.tracks.find((tr) => tr.kind !== "speaker") || p.tracks[0];
    if (bgm) setSoundTargetTrackId(bgm.id);
    setViewMode("studio");
  }, []);

  const pendingSaveRef = useRef<Project | null>(null);
  const saveDebounceRef = useRef<number | null>(null);

  const flushProjectSave = useCallback(async () => {
    if (saveDebounceRef.current) {
      window.clearTimeout(saveDebounceRef.current);
      saveDebounceRef.current = null;
    }
    const pending = pendingSaveRef.current;
    if (!pending) return;
    pendingSaveRef.current = null;
    try {
      await invoke("update_project", { project: pending });
    } catch (e) {
      showToast(`存檔失敗：${String(e)}`);
    }
  }, [showToast]);

  useEffect(() => {
    const onBeforeUnload = () => {
      const pending = pendingSaveRef.current;
      if (pending) {
        pendingSaveRef.current = null;
        void invoke("update_project", { project: pending });
      }
    };
    window.addEventListener("beforeunload", onBeforeUnload);
    return () => window.removeEventListener("beforeunload", onBeforeUnload);
  }, []);

  const closeCurrentProject = useCallback(async () => {
    await flushProjectSave();
    if (project) {
      await invoke("update_project", { project }).catch(() => {});
    }
    await refreshProjects();
    setViewMode("hub");
    setActiveModal(null);
  }, [project, refreshProjects, flushProjectSave]);

  const commitProject = useCallback(
    async (next: Project, recordUndo = true) => {
      if (recordUndo && project) {
        setUndoStack((prev) => [...prev.slice(-99), project]);
        setRedoStack([]);
      }
      setProject(next);
      pendingSaveRef.current = next;
      if (saveDebounceRef.current) {
        window.clearTimeout(saveDebounceRef.current);
        saveDebounceRef.current = null;
      }
      if (recordUndo) {
        await flushProjectSave();
      } else {
        saveDebounceRef.current = window.setTimeout(() => {
          void flushProjectSave();
        }, 350);
      }
    },
    [project, flushProjectSave]
  );

  const handleUndo = useCallback(() => {
    if (undoStack.length === 0 || !project) return;
    if (saveDebounceRef.current) {
      window.clearTimeout(saveDebounceRef.current);
      saveDebounceRef.current = null;
    }
    pendingSaveRef.current = null;
    const prev = undoStack[undoStack.length - 1];
    setUndoStack((s) => s.slice(0, -1));
    setRedoStack((s) => [...s, project]);
    setProject(prev);
    void invoke("update_project", { project: prev });
  }, [undoStack, project]);

  const handleRedo = useCallback(() => {
    if (redoStack.length === 0 || !project) return;
    if (saveDebounceRef.current) {
      window.clearTimeout(saveDebounceRef.current);
      saveDebounceRef.current = null;
    }
    pendingSaveRef.current = null;
    const next = redoStack[redoStack.length - 1];
    setRedoStack((s) => s.slice(0, -1));
    setUndoStack((s) => [...s, project]);
    setProject(next);
    void invoke("update_project", { project: next });
  }, [redoStack, project]);

  const handleSplitSelectedClip = useCallback(async () => {
    if (!project || !selectedClipId) {
      showToast("請先點選時間軸上的片段，再將紅色播放頭移到切割位置按 Cmd+B");
      return;
    }
    try {
      setUndoStack((prev) => [...prev.slice(-29), project]);
      setRedoStack([]);
      const updated = await invoke<Project>("split_clip", {
        clipId: selectedClipId,
        splitAtSec: playheadSec,
      });
      setProject(updated);
      showToast(`已在 ${formatTimecode(playheadSec)} 分割片段`);
    } catch (e) {
      showToast(String(e));
    }
  }, [project, selectedClipId, playheadSec, showToast]);

  const handleDeleteSelectedClip = useCallback(() => {
    if (!project || !selectedClipId) return;
    const clips = project.clips.filter((c) => c.id !== selectedClipId);
    setSelectedClipId(null);
    void commitProject({ ...project, clips });
    showToast("已刪除選中片段");
  }, [project, selectedClipId, commitProject, showToast]);

  const releaseWindowsAudio = (audio: HTMLAudioElement) => {
    if (!IS_MAC) {
      audio.pause();
      audio.removeAttribute("src");
      audio.load();
    }
  };

  const stopEnhanceAudition = () => {
    enhanceRequestRef.current++;
    const audio = enhanceAudioRef.current;
    if (audio) { audio.pause(); releaseWindowsAudio(audio); if (IS_MAC) audio.src = ""; }
    enhanceAudioRef.current = null; setAuditionEnhanceMode(null); setAuditionEnhanceLoading(false);
  };
  const handleAuditionVoiceEnhance = async (clip: TimelineClip, mode: "orig" | "broadcast" | "ai_denoise") => {
    stopEnhanceAudition(); const request = enhanceRequestRef.current;
    setAuditionEnhanceMode(mode); setAuditionEnhanceLoading(true);
    try {
      const speed = getClipEffSpeed(clip);
      const key = JSON.stringify([clip.id, clip.file_path, mode, clip.trim_start_sec, clip.trim_end_sec, clip.source_duration_sec, speed]);
      let path = clip.file_path;
      if (mode !== "orig") {
        path = enhancePreviewCacheRef.current.get(key) ?? await invoke<string>("preview_voice_enhance", { clipPath: clip.file_path, mode, trimStartSec: clip.trim_start_sec, trimEndSec: clip.trim_end_sec, sourceDurationSec: clip.source_duration_sec, speed });
        enhancePreviewCacheRef.current.set(key, path);
      }
      if (request !== enhanceRequestRef.current) return;
      const audio = new Audio(convertFileSrc(path)); enhanceAudioRef.current = audio;
      if (mode === "orig") { audio.currentTime = clip.trim_start_sec; audio.playbackRate = speed; audio.ontimeupdate = () => { if (audio.currentTime >= Math.min(clip.source_duration_sec - clip.trim_end_sec, clip.trim_start_sec + 12 * speed)) stopEnhanceAudition(); }; }
      audio.onended = () => stopEnhanceAudition();
      await audio.play(); if (request === enhanceRequestRef.current) setAuditionEnhanceLoading(false);
    } catch (error) { if (request === enhanceRequestRef.current) { stopEnhanceAudition(); showToast(String(error)); } }
  };

  const stopPlayback = useCallback(() => {
    isPlayingRef.current = false;
    setIsPlaying(false);
    if (rafRef.current) cancelAnimationFrame(rafRef.current);
    rafRef.current = null;
    for (const a of audioPoolRef.current) {
      a.pause();
      if (IS_MAC) a.src = "";
      else releaseWindowsAudio(a);
    }
    audioPoolRef.current = [];
    triggeredClipsRef.current.clear();
    activeSpeakingLineRef.current = null;
    setActiveSpeakingLineId(null);
    setPlayheadSec(playheadSecRef.current);
  }, []);

  const getClipEffSpeed = useCallback(
    (clip: TimelineClip, track?: Track) => {
      const tr = track || project?.tracks.find((t) => t.id === clip.track_id);
      return Math.min(2.0, Math.max(0.5, (clip.speed ?? 1.0) * (tr?.speed ?? 1.0)));
    },
    [project]
  );

  const getClipEffDur = useCallback(
    (clip: TimelineClip, track?: Track) => {
      const raw = Math.max(0.05, clip.source_duration_sec - clip.trim_start_sec - clip.trim_end_sec);
      return Math.max(0.05, raw / getClipEffSpeed(clip, track));
    },
    [getClipEffSpeed]
  );

  const handleCopyClip = useCallback(
    (clipId?: string) => {
      if (!project) return;
      const cid = clipId || selectedClipId;
      const c = project.clips.find((x) => x.id === cid);
      if (!c) return;
      setClipboardClip({ ...c });
      showToast(`已複製片段「${c.label}」(${MOD_KEY}V 貼上)`);
    },
    [project, selectedClipId, showToast]
  );

  const handleCutClip = useCallback(
    (clipId?: string) => {
      if (!project) return;
      const cid = clipId || selectedClipId;
      const c = project.clips.find((x) => x.id === cid);
      if (!c) return;
      setClipboardClip({ ...c });
      const clips = project.clips.filter((x) => x.id !== cid);
      setSelectedClipId(null);
      void commitProject({ ...project, clips });
      showToast(`已剪下片段「${c.label}」`);
    },
    [project, selectedClipId, commitProject, showToast]
  );

  const handlePasteClip = useCallback(
    (targetTrackId?: string, atSec?: number) => {
      if (!project || !clipboardClip) return;
      const tid = targetTrackId || clipboardClip.track_id;
      const validTrack = project.tracks.some((t) => t.id === tid) ? tid : project.tracks[0]?.id;
      if (!validTrack) return;
      const newClip: TimelineClip = {
        ...clipboardClip,
        id: `clip-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 6)}`,
        track_id: validTrack,
        line_id: null,
        label: `${clipboardClip.label} (複製)`,
        start_sec: Math.max(0, atSec !== undefined ? atSec : playheadSec),
      };
      setSelectedClipId(newClip.id);
      void commitProject({ ...project, clips: [...project.clips, newClip] });
      showToast(`已貼上片段於 ${formatTimecode(newClip.start_sec)}`);
    },
    [project, clipboardClip, playheadSec, commitProject, showToast]
  );

  const handleDuplicateClip = useCallback(
    (clipId?: string) => {
      if (!project) return;
      const cid = clipId || selectedClipId;
      const c = project.clips.find((x) => x.id === cid);
      if (!c) return;
      const dur = getClipEffDur(c);
      const dup: TimelineClip = {
        ...c,
        id: `clip-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 6)}`,
        line_id: null,
        label: `${c.label} (副本)`,
        start_sec: c.start_sec + dur + 0.15,
      };
      setSelectedClipId(dup.id);
      void commitProject({ ...project, clips: [...project.clips, dup] });
      showToast(`已原地複製「${c.label}」`);
    },
    [project, selectedClipId, getClipEffDur, commitProject, showToast]
  );

  const handleSetClipSpeed = useCallback(
    (clipId: string, speed: number) => {
      if (!project) return;
      const clamped = Math.min(2.0, Math.max(0.5, Math.round(speed * 100) / 100));
      const clips = project.clips.map((c) => (c.id === clipId ? { ...c, speed: clamped } : c));
      void commitProject({ ...project, clips });
    },
    [project, commitProject]
  );

  const handleSetTrackSpeed = useCallback(
    (trackId: string, speed: number) => {
      if (!project) return;
      const clamped = Math.min(2.0, Math.max(0.5, Math.round(speed * 100) / 100));
      const tracks = project.tracks.map((t) => (t.id === trackId ? { ...t, speed: clamped } : t));
      void commitProject({ ...project, tracks });
    },
    [project, commitProject]
  );

  const handleResetClipAudio = useCallback(
    (clipId: string) => {
      if (!project) return;
      const clips = project.clips.map((c) =>
        c.id === clipId
          ? { ...c, speed: 1.0, gain: 1.0, trim_start_sec: 0, trim_end_sec: 0, fade_in_sec: 0.02, fade_out_sec: 0.03 }
          : c
      );
      void commitProject({ ...project, clips });
      showToast("已重設片段速度、修剪與音量");
    },
    [project, commitProject, showToast]
  );

  const handlePreviewSingleClip = useCallback(
    (clip: TimelineClip) => {
      if (previewAudioRef.current) {
        previewAudioRef.current.pause();
        releaseWindowsAudio(previewAudioRef.current);
      }
      const tr = project?.tracks.find((t) => t.id === clip.track_id);
      const effSpeed = getClipEffSpeed(clip, tr);
      const a = new Audio(convertFileSrc(clip.file_path));
      a.currentTime = clip.trim_start_sec;
      a.volume = Math.min(1, Math.max(0, clip.gain * (tr?.volume ?? 1.0)));
      a.playbackRate = effSpeed;
      (a as unknown as { preservesPitch?: boolean }).preservesPitch = true;
      previewAudioRef.current = a;
      a.play().catch(() => {});
      const stopMs = Math.max(60, getClipEffDur(clip, tr) * 1000);
      setTimeout(() => { a.pause(); releaseWindowsAudio(a); }, stopMs);
    },
    [project, getClipEffSpeed, getClipEffDur]
  );

  const totalDurationSec = useMemo(() => {
    if (!project || project.clips.length === 0) return 30;
    const maxEnd = Math.max(...project.clips.map((c) => c.start_sec + getClipEffDur(c)));
    return Math.max(30, maxEnd + 8);
  }, [project, getClipEffDur]);

  const startPlayback = useCallback(() => {
    if (!project) return;
    stopPlayback();
    isPlayingRef.current = true;
    setIsPlaying(true);
    playStartWallRef.current = performance.now();
    playStartSecRef.current = playheadSecRef.current;
    triggeredClipsRef.current = new Set();

    const anySolo = project.tracks.some((t) => t.solo);
    const trackMap = new Map(project.tracks.map((t) => [t.id, t]));

    autoFollowRef.current = true;
    const tick = () => {
      const elapsed = (performance.now() - playStartWallRef.current) / 1000;
      const cur = playStartSecRef.current + elapsed;
      playheadSecRef.current = cur;

      // Direct GPU transform + LED timecode update at 60-120fps (zero React re-renders!)
      const xPx = cur * pxPerSecRef.current;
      if (playheadElRef.current) {
        playheadElRef.current.style.transform = `translate3d(${xPx}px, 0, 0)`;
      }
      if (timecodeElRef.current) {
        timecodeElRef.current.textContent = formatTimecode(cur);
      }
      if (autoFollowRef.current && lanesScrollRef.current) {
        const sc = lanesScrollRef.current;
        if (xPx > sc.scrollLeft + sc.clientWidth * 0.82) {
          programmaticScrollAtRef.current = performance.now();
          const targetLeft = Math.max(0, xPx - sc.clientWidth * 0.22);
          sc.scrollLeft = targetLeft;
          lastScrollLeftRef.current = targetLeft;
        }
      }

      let speakingNow: string | null = null;
      for (const clip of project.clips) {
        const track = trackMap.get(clip.track_id);
        if (!track || track.muted || (anySolo && !track.solo)) continue;
        const effSpeed = getClipEffSpeed(clip, track);
        const effDur = getClipEffDur(clip, track);
        const clipEnd = clip.start_sec + effDur;
        if (cur >= clip.start_sec && cur < clipEnd) {
          if (clip.line_id && track.kind === "speaker") {
            speakingNow = clip.line_id;
          }
          if (!triggeredClipsRef.current.has(clip.id)) {
            triggeredClipsRef.current.add(clip.id);
            const audio = new Audio(convertFileSrc(clip.file_path));
            audio.currentTime =
              clip.trim_start_sec + Math.max(0, cur - clip.start_sec) * effSpeed;
            audio.volume = Math.min(1, Math.max(0, clip.gain * track.volume));
            audio.playbackRate = effSpeed;
            (audio as unknown as { preservesPitch?: boolean }).preservesPitch = true;
            audio.play().catch(() => {});
            audioPoolRef.current.push(audio);
            const stopDelayMs = Math.max(20, (clipEnd - cur) * 1000);
            setTimeout(() => {
              audio.pause();
              releaseWindowsAudio(audio);
            }, stopDelayMs);
          }
        }
      }

      // Live Teleprompter sync: only re-render when the active spoken line actually changes
      if (speakingNow !== activeSpeakingLineRef.current) {
        activeSpeakingLineRef.current = speakingNow;
        setActiveSpeakingLineId(speakingNow);
        if (speakingNow) {
          const list = scriptListScrollRef.current;
          const index = project.lines.findIndex(line => line.id === speakingNow);
          if (list && index >= 0) { const top = offsetsRef.current[index]; const bottom = offsetsRef.current[index + 1]; if (top < list.scrollTop || bottom > list.scrollTop + list.clientHeight) list.scrollTo({ top: Math.max(0, top - list.clientHeight / 3), behavior: "smooth" }); }
        }
      }

      if (cur >= totalDurationSec) {
        stopPlayback();
        seekPlayhead(0);
        return;
      }
      rafRef.current = requestAnimationFrame(tick);
    };
    rafRef.current = requestAnimationFrame(tick);
  }, [project, totalDurationSec, stopPlayback, seekPlayhead, getClipEffSpeed, getClipEffDur]);

  const liveSeek = (sec: number) => {
    seekPlayhead(sec);
    if (isPlayingRef.current) {
      for (const audio of audioPoolRef.current) {
        audio.pause();
        if (IS_MAC) audio.src = ""; else releaseWindowsAudio(audio);
      }
      audioPoolRef.current = [];
      triggeredClipsRef.current.clear();
      playStartWallRef.current = performance.now();
      playStartSecRef.current = playheadSecRef.current;
    }
  };

  const toggleTheme = useCallback(async () => {
    if (!settings) return;
    const nextTheme = settings.theme === "light" ? "dark" : "light";
    const next = { ...settings, theme: nextTheme as "light" | "dark" };
    document.documentElement.setAttribute("data-theme", nextTheme);
    setSettings(next);
    await invoke("update_settings", { settings: next });
  }, [settings]);

  // Listen to MCP live playback control events (heliovox_playback_control)
  useEffect(() => {
    const unlistenPlay = listen<{ action: string; sec?: number | null }>(
      "playback-control",
      (evt) => {
        const { action, sec } = evt.payload || {};
        if (typeof sec === "number" && Number.isFinite(sec)) {
          seekPlayhead(Math.max(0, sec));
        }
        if (action === "play") {
          stopPlayback();
          window.setTimeout(() => startPlayback(), 40);
        } else if (action === "pause" || action === "stop") {
          stopPlayback();
          if (action === "stop" && typeof sec !== "number") {
            seekPlayhead(0);
          }
        }
      }
    );
    return () => {
      void unlistenPlay.then((f) => f());
    };
  }, [seekPlayhead, startPlayback, stopPlayback]);

  // Listen to Live AI Co-Pilot MCP activity events (floating pill + golden shimmer on touched clip/line)
  useEffect(() => {
    const unlistenAi = listen<{ label: string; target_id?: string | null }>(
      "ai-activity",
      (evt) => {
        const { label, target_id } = evt.payload || {};
        if (label) {
          setAiCoPilotBanner(label);
          if (aiBannerTimerRef.current) window.clearTimeout(aiBannerTimerRef.current);
          aiBannerTimerRef.current = window.setTimeout(() => setAiCoPilotBanner(null), 2800);
        }
        if (target_id) {
          setAiGlowingId(target_id);
          if (aiGlowTimerRef.current) window.clearTimeout(aiGlowTimerRef.current);
          aiGlowTimerRef.current = window.setTimeout(() => setAiGlowingId(null), 1500);
        }
      }
    );
    return () => {
      void unlistenAi.then((f) => f());
    };
  }, []);

  const handleTrimSilence = useCallback(
    async (clipId?: string | null) => {
      if (!project) return;
      await flushProjectSave();
      setUndoStack((prev) => [...prev.slice(-99), project]);
      setRedoStack([]);
      try {
        const updated = await invoke<Project>("trim_clip_silence", {
          clipId: clipId ?? null,
          thresholdDb: -38.0,
          padSec: 0.05,
        });
        setProject(updated);
        showToast(clipId ? t("clip.trimmedOne") : t("clip.trimmedAll"));
      } catch (e) {
        showToast(String(e));
      }
    },
    [project, flushProjectSave, showToast, t]
  );

  const handleAutoDuckBgm = useCallback(async () => {
    if (!project) return;
    await flushProjectSave();
    setUndoStack((prev) => [...prev.slice(-99), project]);
    setRedoStack([]);
    try {
      const updated = await invoke<Project>("auto_duck_bgm", {
        duckGain: 0.22,
        normalGain: 0.65,
        fadeSec: 0.35,
        mergeGapSec: 0.9,
      });
      setProject(updated);
      showToast(t("timeline.autoDuckDone"));
    } catch (e) {
      showToast(String(e));
    }
  }, [project, flushProjectSave, showToast, t]);

  // Listen to native macOS Menu Bar events!
  useEffect(() => {
    const unlistenMenu = listen<string>("menu-action", (evt) => {
      switch (evt.payload) {
        case "open_about":
          setActiveModal("about");
          break;
        case "check_updates":
          setActiveModal("about");
          setCheckingUpdate(true);
          void invoke<UpdateCheckResult>("check_for_updates")
            .then((res) => setUpdateResult(res))
            .catch((e) => showToast(String(e)))
            .finally(() => setCheckingUpdate(false));
          break;
        case "open_settings":
          setActiveModal("settings");
          break;
        case "new_project":
        case "open_project":
          void refreshProjects();
          setViewMode("hub");
          break;
        case "close_project":
          stopPlayback();
          void closeCurrentProject();
          break;
        case "save_project":
          if (project) {
            void invoke("update_project", { project }).then(() =>
              showToast(`專案「${project.name}」已儲存`)
            );
          }
          break;
        case "import_script":
          setActiveModal("import");
          break;
        case "export_master":
          setActiveModal("export");
          break;
        case "undo":
          handleUndo();
          break;
        case "redo":
          handleRedo();
          break;
        case "split_clip":
          void handleSplitSelectedClip();
          break;
        case "delete_clip":
          handleDeleteSelectedClip();
          break;
        case "open_sounds":
          setActiveModal("sounds");
          break;
        case "open_voices":
          setActiveModal("voices");
          break;
        case "toggle_theme":
          void toggleTheme();
          break;
        case "zoom_in":
          zoomAtPlayhead(Math.min(160, pxPerSecRef.current + 16));
          break;
        case "zoom_out":
          zoomAtPlayhead(Math.max(24, pxPerSecRef.current - 16));
          break;
        case "toggle_play":
          if (isPlaying) stopPlayback();
          else startPlayback();
          break;
        case "jump_start":
          seekPlayhead(0);
          break;
      }
    });
    return () => {
      unlistenMenu.then((u) => u());
    };
  }, [
    project,
    isPlaying,
    refreshProjects,
    handleUndo,
    handleRedo,
    handleSplitSelectedClip,
    handleDeleteSelectedClip,
    toggleTheme,
    startPlayback,
    stopPlayback,
    closeCurrentProject,
    showToast,
  ]);

  // Keyboard shortcuts
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement)?.tagName;
      const inInput = tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";
      const key = e.key.toLowerCase();
      if (!IS_MAC && !import.meta.env.DEV && (key === "f5" || (e.ctrlKey && key === "r"))) {
        e.preventDefault();
        return;
      }
      if (!IS_MAC && e.ctrlKey && !e.altKey && !e.metaKey &&
          (["=", "+", "-", "0"].includes(key) || (key === "arrowleft" && !inInput && viewMode === "studio"))) {
        e.preventDefault();
        if (viewMode === "studio" && (key === "=" || key === "+")) zoomAtPlayhead(Math.min(160, pxPerSecRef.current + 16));
        else if (viewMode === "studio" && key === "-") zoomAtPlayhead(Math.max(24, pxPerSecRef.current - 16));
        else if (key === "arrowleft") seekPlayhead(0);
        return;
      }
      if (!IS_MAC && e.ctrlKey && !e.altKey && !e.metaKey &&
          (["n", "o", "i", "e", "k", "l", ","].includes(key) || (key === "y" && !inInput))) {
        e.preventDefault();
        if (key === "n" || key === "o") { void refreshProjects(); setViewMode("hub"); }
        else if (key === "i") setActiveModal("import");
        else if (key === "e") setActiveModal("export");
        else if (key === "k") setActiveModal("sounds");
        else if (key === "l" && e.shiftKey) void toggleTheme();
        else if (key === "l") setActiveModal("voices");
        else if (key === ",") setActiveModal("settings");
        else if (key === "y") handleRedo();
      } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "w" && viewMode === "studio") {
        e.preventDefault();
        void closeCurrentProject();
      } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "b") {
        e.preventDefault();
        void handleSplitSelectedClip();
      } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        if (project) {
          void invoke("update_project", { project }).then(() =>
            showToast(`專案「${project.name}」已儲存`)
          );
        }
      } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "z" && !inInput) {
        e.preventDefault();
        if (e.shiftKey) handleRedo();
        else handleUndo();
      } else if (e.code === "Space" && !inInput) {
        e.preventDefault();
        if (isPlaying) stopPlayback();
        else startPlayback();
      } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "c" && !inInput && selectedClipId) {
        e.preventDefault();
        handleCopyClip();
      } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "x" && !inInput && selectedClipId) {
        e.preventDefault();
        handleCutClip();
      } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "v" && !inInput && clipboardClip) {
        e.preventDefault();
        handlePasteClip();
      } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "d" && !inInput && selectedClipId) {
        e.preventDefault();
        handleDuplicateClip();
      } else if ((e.metaKey || e.ctrlKey) && e.altKey && e.key.toLowerCase() === "i" && viewMode === "studio") {
        e.preventDefault();
        setInspectorOpen((v) => !v);
      } else if (e.key.toLowerCase() === "z" && !e.metaKey && !e.ctrlKey && !e.altKey && !inInput && viewMode === "studio") {
        e.preventDefault();
        const sc = lanesScrollRef.current;
        if (prevZoomRef.current !== null) {
          setPxPerSec(prevZoomRef.current);
          prevZoomRef.current = null;
        } else if (sc && project) {
          prevZoomRef.current = pxPerSec;
          const sel = project.clips.find((c) => c.id === selectedClipId);
          if (sel) {
            const effDur = getClipEffDur(sel);
            const targetPx = Math.max(28, Math.min(160, Math.floor((sc.clientWidth * 0.72) / Math.max(0.5, effDur))));
            setPxPerSec(targetPx);
            window.setTimeout(() => {
              if (lanesScrollRef.current) {
                lanesScrollRef.current.scrollLeft = Math.max(0, sel.start_sec * targetPx - sc.clientWidth * 0.12);
              }
            }, 20);
          } else {
            const fitPx = Math.max(24, Math.min(160, Math.floor((sc.clientWidth * 0.92) / Math.max(5, totalDurationSec))));
            setPxPerSec(fitPx);
            sc.scrollLeft = 0;
          }
        }
      } else if (e.key === "Enter" && !e.metaKey && !e.ctrlKey && !e.altKey && !inInput && viewMode === "studio") {
        e.preventDefault();
        if (isPlaying) stopPlayback();
        seekPlayhead(0);
        if (lanesScrollRef.current) lanesScrollRef.current.scrollLeft = 0;
      } else if (e.key === "," && !e.metaKey && !e.ctrlKey && !inInput && viewMode === "studio") {
        e.preventDefault();
        seekPlayhead(Math.max(0, playheadSecRef.current - 0.5));
      } else if (e.key === "." && !e.metaKey && !e.ctrlKey && !inInput && viewMode === "studio") {
        e.preventDefault();
        seekPlayhead(Math.min(totalDurationSec, playheadSecRef.current + 0.5));
      } else if ((e.key === "Backspace" || e.key === "Delete") && !inInput && selectedClipId) {
        e.preventDefault();
        handleDeleteSelectedClip();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [
    viewMode,
    project,
    isPlaying,
    selectedClipId,
    clipboardClip,
    startPlayback,
    stopPlayback,
    closeCurrentProject,
    handleUndo,
    handleRedo,
    handleSplitSelectedClip,
    handleDeleteSelectedClip,
    handleCopyClip,
    handleCutClip,
    handlePasteClip,
    handleDuplicateClip,
    refreshProjects,
    toggleTheme,
    showToast,
  ]);

  const handleGenerateLine = async (lineId: string) => {
    setBusyMsg("正在呼叫 Gemini 3.8 Flash TTS 生成單句並自動排軌...");
    try {
      const updated = await invoke<Project>("generate_line_audio", { lineId });
      setProject(updated);
      showToast("單句生成完成，已自動交錯排上時間軸");
    } catch (e) {
      showToast(`生成失敗：${String(e)}`);
    } finally {
      setBusyMsg(null);
    }
  };

  const openCostModal = async (onlyMissing: boolean) => {
    if (!project) return;
    setCostOnlyMissing(onlyMissing);
    const ids = project.lines
      .filter((l) => !onlyMissing || l.takes.length === 0)
      .map((l) => l.id);
    if (ids.length === 0) {
      showToast("所有台詞都已有音訊；如需重跑請點單句 Re-roll 或選擇全部重跑");
      return;
    }
    const est = await invoke<CostEstimate>("estimate_generation_cost", { lineIds: ids });
    setCostEst(est);
    setActiveModal("cost");
  };

  const confirmBatchGenerate = async () => {
    setActiveModal(null);
    setBusyMsg("正在逐句合成並自動交錯排列到雙軌時間軸...");
    try {
      const updated = await invoke<Project>("generate_all_lines", {
        onlyMissing: costOnlyMissing,
      });
      setProject(updated);
      showToast("整集生成完成，已自動按字稿順序交錯排好！");
    } catch (e) {
      showToast(`批次生成失敗：${String(e)}`);
    } finally {
      setBusyMsg(null);
    }
  };

  const handleRestagger = async (gap: number) => {
    try {
      const updated = await invoke<Project>("restagger_timeline", { gapSec: gap });
      setProject(updated);
      showToast(`已依 ${gap.toFixed(2)}s 間隔重新交錯排列雙軌`);
    } catch (e) {
      showToast(String(e));
    }
  };

  const handleAddTrack = (kind: "speaker" | "bgm" | "sfx") => {
    if (!project) return;
    const colors = ["#10B981", "#8B5CF6", "#0EA5E9", "#F97316", "#F59E0B", "#EC4899"];
    const name =
      kind === "speaker"
        ? `來賓 ${project.tracks.filter((t) => t.kind === "speaker").length + 1}`
        : kind === "bgm"
        ? `BGM ${project.tracks.filter((t) => t.kind === "bgm").length + 1}`
        : `音效 SFX ${project.tracks.filter((t) => t.kind === "sfx").length + 1}`;
    const nextTrack: Track = {
      id: `track-${Date.now()}`,
      name,
      kind,
      voice_id: kind === "speaker" ? "Kore" : null,
      seed_voice_id: kind === "speaker" ? "zh_female_vv_uranus_bigtts" : null,
      tts_provider: kind === "speaker" ? activeTtsProvider : null,
      color: colors[project.tracks.length % colors.length],
      volume: kind === "bgm" ? 0.35 : 1.0,
      muted: false,
      solo: false,
    };
    void commitProject({ ...project, tracks: [...project.tracks, nextTrack] });
  };

  const handleAddLocalAudio = async (trackId: string) => {
    const picked = await open({
      multiple: false,
      filters: [{ name: "Audio", extensions: ["wav", "mp3", "m4a", "aac", "flac"] }],
    });
    if (!picked || typeof picked !== "string") return;
    setBusyMsg("正在匯入音訊並計算波形...");
    try {
      const updated = await invoke<Project>("add_local_audio_clip", {
        trackId,
        sourcePath: picked,
        startSec: playheadSec,
      });
      setProject(updated);
      showToast("本機音訊已匯入時間軸");
    } catch (e) {
      showToast(`匯入失敗：${String(e)}`);
    } finally {
      setBusyMsg(null);
    }
  };

  const stopPreviewAudio = useCallback(() => {
    previewReqIdRef.current += 1;
    if (previewAudioRef.current) {
      previewAudioRef.current.onended = null;
      previewAudioRef.current.onerror = null;
      previewAudioRef.current.pause();
      previewAudioRef.current.currentTime = 0;
      if (IS_MAC) previewAudioRef.current.src = "";
      else releaseWindowsAudio(previewAudioRef.current);
      previewAudioRef.current = null;
    }
    setPreviewingSoundId(null);
  }, []);

  useEffect(() => {
    if (activeModal !== "sounds") {
      stopPreviewAudio();
    }
  }, [activeModal, stopPreviewAudio]);

  const handlePreviewSound = async (asset: SoundAsset) => {
    if (previewingSoundId === asset.id) {
      stopPreviewAudio();
      return;
    }
    stopPreviewAudio();
    const reqId = ++previewReqIdRef.current;
    setPreviewingSoundId(asset.id);
    try {
      const localPath = await invoke<string>("prepare_sound_preview", { asset });
      if (previewReqIdRef.current !== reqId) return;
      const a = new Audio(convertFileSrc(localPath));
      a.onended = () => {
        releaseWindowsAudio(a);
        if (previewReqIdRef.current === reqId) {
          previewAudioRef.current = null;
          setPreviewingSoundId(null);
        }
      };
      a.onerror = () => {
        releaseWindowsAudio(a);
        if (previewReqIdRef.current === reqId) {
          previewAudioRef.current = null;
          setPreviewingSoundId(null);
        }
      };
      previewAudioRef.current = a;
      await a.play();
    } catch (e) {
      if (previewReqIdRef.current === reqId) {
        setPreviewingSoundId(null);
        showToast(`試聽失敗：${String(e)}`);
      }
    }
  };

  const toggleFavoriteSound = async (asset: SoundAsset) => {
    const cur = settings.favorite_sounds || [];
    const exists = cur.some((x) => x.id === asset.id);
    const nextFavs = exists ? cur.filter((x) => x.id !== asset.id) : [asset, ...cur];
    const nextSettings: AppSettings = { ...settings, favorite_sounds: nextFavs };
    setSettings(nextSettings);
    await invoke("update_settings", { settings: nextSettings }).catch(() => {});
    showToast(exists ? `已取消收藏「${asset.name}」` : `★ 已加入常用喜愛「${asset.name}」`);
  };

  const loadJpSounds = async (cat: string, q: string) => {
    setBusyMsg("正在載入日本「効果音ラボ」商用免費音效...");
    try {
      const res = await invoke<SoundAsset[]>("browse_jp_sounds", { category: cat, query: q });
      setJpSounds(res);
      setSoundPage(1);
      if (res.length === 0) showToast("此分類找不到符合關鍵字的音效");
    } catch (e) {
      showToast(String(e));
    } finally {
      setBusyMsg(null);
    }
  };

  const loadUnminusSounds = async (q: string) => {
    setBusyMsg("Loading Unminus curated free BGM...");
    try {
      const res = await invoke<SoundAsset[]>("search_unminus_sounds", { query: q });
      setUnminusSounds(res);
      setSoundPage(1);
      if (res.length === 0) showToast("No matching Unminus tracks found");
    } catch (e) {
      showToast(String(e));
    } finally {
      setBusyMsg(null);
    }
  };

  const loadOpenverseSounds = async (q: string, cat: "all" | "music" | "sfx") => {
    setBusyMsg("Searching Openverse official CC0/PDM audio API...");
    try {
      const res = await invoke<SoundAsset[]>("search_openverse_sounds", { query: q, category: cat });
      setOpenverseSounds(res);
      setSoundPage(1);
      if (res.length === 0) showToast("No matching Openverse CC0 audio found");
    } catch (e) {
      showToast(String(e));
    } finally {
      setBusyMsg(null);
    }
  };

  const loadMixkitSounds = async (kind: "music" | "sfx", q: string) => {
    setBusyMsg(kind === "music" ? "Loading Mixkit Stock Music..." : "Loading Mixkit Video SFX...");
    try {
      const res = await invoke<SoundAsset[]>("search_mixkit_sounds", { kind, query: q });
      setMixkitSounds(res);
      setSoundPage(1);
      if (res.length === 0) showToast("No matching Mixkit tracks found");
    } catch (e) {
      showToast(String(e));
    } finally {
      setBusyMsg(null);
    }
  };

  const handleInsertSound = async (asset: SoundAsset) => {
    if (!project) return;
    const targetTid =
      soundTargetTrackId ||
      project.tracks.find((t) => t.kind !== "speaker")?.id ||
      project.tracks[0]?.id;
    if (!targetTid) return;
    setBusyMsg(`正在將「${asset.name}」插入時間軸...`);
    try {
      const updated = await invoke<Project>("insert_sound_asset", {
        asset,
        trackId: targetTid,
        startSec: playheadSec,
      });
      setProject(updated);
      setActiveModal(null);
      showToast(`已插入「${asset.name}」於 ${formatTimecode(playheadSec)}`);
    } catch (e) {
      showToast(`插入失敗：${String(e)}`);
    } finally {
      setBusyMsg(null);
    }
  };

  const handleAddLine = () => {
    if (!project) return;
    const speakerTracks = project.tracks.filter((t) => t.kind === "speaker");
    const lastLine = project.lines[project.lines.length - 1];
    let nextTrack = speakerTracks[0];
    if (speakerTracks.length >= 2 && lastLine) {
      nextTrack = speakerTracks.find((t) => t.id !== lastLine.track_id) || speakerTracks[0];
    }
    const nl: ScriptLine = {
      id: `line-${Date.now()}`,
      track_id: nextTrack?.id || project.tracks[0]?.id || "",
      speaker_name: nextTrack?.name || "主持人 A",
      scene: lastLine?.scene || "場次 1",
      display_text: "",
      tts_text: "",
      style: "",
      takes: [],
      active_take_id: null,
    };
    void commitProject({ ...project, lines: [...project.lines, nl] });
    setSelectedLineId(nl.id);
  };

  const updateLineField = (
    lineId: string,
    patch: Partial<ScriptLine>,
    syncClipDisplay = false
  ) => {
    if (!project) return;
    const lines = project.lines.map((l) => (l.id === lineId ? { ...l, ...patch } : l));
    let clips = project.clips;
    if (syncClipDisplay && patch.display_text !== undefined) {
      clips = clips.map((c) =>
        c.line_id === lineId ? { ...c, display_text: patch.display_text! } : c
      );
    }
    if (patch.track_id) {
      clips = clips.map((c) =>
        c.line_id === lineId ? { ...c, track_id: patch.track_id! } : c
      );
    }
    void commitProject({ ...project, lines, clips }, false);
  };

  const selectTake = (lineId: string, takeId: string) => {
    if (!project) return;
    const line = project.lines.find((l) => l.id === lineId);
    const take = line?.takes.find((t) => t.id === takeId);
    if (!line || !take) return;
    const lines = project.lines.map((l) =>
      l.id === lineId ? { ...l, active_take_id: takeId } : l
    );
    const clips = project.clips.map((c) =>
      c.line_id === lineId
        ? {
            ...c,
            file_path: take.file_path,
            source_duration_sec: take.duration_sec,
            trim_start_sec: 0,
            trim_end_sec: 0,
            peaks: take.peaks,
          }
        : c
    );
    void commitProject({ ...project, lines, clips });
  };

  const startEdgeResize = (axis: "timeline" | "inspector", e: React.MouseEvent) => {
    e.preventDefault();
    e.stopPropagation();
    const startX = e.clientX;
    const startY = e.clientY;
    const origW = inspectorWidth;
    const origH = timelineHeight;
    const onMove = (ev: MouseEvent) => {
      if (axis === "timeline") {
        const nextH = Math.max(190, Math.min(window.innerHeight * 0.64, origH + (startY - ev.clientY)));
        setTimelineHeight(Math.round(nextH));
      } else {
        const nextW = Math.max(280, Math.min(580, origW + (startX - ev.clientX)));
        setInspectorWidth(Math.round(nextW));
      }
    };
    const onUp = () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };

  const startFadeDrag = (
    e: React.MouseEvent,
    clip: TimelineClip,
    side: "in" | "out" | "gain"
  ) => {
    e.stopPropagation();
    e.preventDefault();
    if (!project) return;
    setSelectedClipId(clip.id);
    setSelectedLineId(clip.line_id ?? null);
    setInspectorTab("clip");
    const startX = e.clientX;
    const startY = e.clientY;
    const clipEl = (e.currentTarget as HTMLElement).closest(".clip-block") as HTMLElement | null;
    const clipHeight = Math.max(36, clipEl?.getBoundingClientRect().height || 54);
    const effDur = getClipEffDur(clip);
    const origIn = clip.fade_in_sec;
    const origOut = clip.fade_out_sec;
    const origGain = clip.gain;
    let latestProject = project;

    const onMove = (ev: MouseEvent) => {
      const dxSec = (ev.clientX - startX) / pxPerSec;
      const dyPx = ev.clientY - startY;
      // Moving up (negative dy) increases gain; full clip height maps 0..1.5 gain
      const dGain = (-dyPx / (clipHeight * 0.86)) * 1.5;
      const nextGain = Math.round(Math.min(1.5, Math.max(0, origGain + dGain)) * 100) / 100;

      let hud = `音量 ${Math.round(nextGain * 100)}%`;
      const clips = project.clips.map((c) => {
        if (c.id !== clip.id) return c;
        if (side === "gain") {
          return { ...c, gain: nextGain };
        }
        if (side === "in") {
          const maxIn = Math.max(0, effDur - c.fade_out_sec - 0.05);
          const nextIn = Math.round(Math.min(maxIn, Math.max(0, origIn + dxSec)) * 20) / 20;
          hud = `淡入 ${nextIn.toFixed(2)}s · 音量 ${Math.round(nextGain * 100)}%`;
          return { ...c, fade_in_sec: nextIn, gain: nextGain };
        } else {
          const maxOut = Math.max(0, effDur - c.fade_in_sec - 0.05);
          const nextOut = Math.round(Math.min(maxOut, Math.max(0, origOut - dxSec)) * 20) / 20;
          hud = `淡出 ${nextOut.toFixed(2)}s · 音量 ${Math.round(nextGain * 100)}%`;
          return { ...c, fade_out_sec: nextOut, gain: nextGain };
        }
      });
      setClipDragHud(hud);
      latestProject = { ...project, clips };
      setProject(latestProject);
    };

    const onUp = () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      setClipDragHud(null);
      void commitProject(latestProject);
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };

  const startClipDrag = (
    e: React.MouseEvent,
    clip: TimelineClip,
    mode: "move" | "trim-left" | "trim-right"
  ) => {
    e.stopPropagation();
    if (!project) return;
    setSelectedClipId(clip.id);
    setSelectedLineId(clip.line_id ?? null);
    setInspectorTab("clip");

    const startX = e.clientX;
    const startScroll = lanesScrollRef.current?.scrollLeft ?? 0;
    const origStart = clip.start_sec;
    const origTrimStart = clip.trim_start_sec;
    const origTrimEnd = clip.trim_end_sec;
    const snapshot = project;

    const updateDrag = (clientX: number, alt: boolean) => {
      let dxSec = (clientX - startX + (lanesScrollRef.current?.scrollLeft ?? 0) - startScroll) / pxPerSec;
      const speed = getClipEffSpeed(clip);
      const duration = getClipEffDur(clip);
      const rawEdge = mode === "trim-right" ? origStart + duration + dxSec : origStart + dxSec;
      let adjustment = 0;
      let guide: number | null = null;
      if (snapEnabled && !alt) {
        const targets = [0, playheadSecRef.current, ...snapshot.clips.filter(c => c.id !== clip.id).flatMap(c => {
          const end = c.start_sec + getClipEffDur(c);
          return [c.start_sec, end, end + (snapshot.default_gap_sec || 0)];
        })];
        const edges = mode === "move" ? [rawEdge, rawEdge + duration] : [rawEdge];
        let best = 8 / pxPerSec;
        for (const edge of edges) for (const target of targets) {
          const delta = target - edge;
          const proposedDx = dxSec + delta;
          const valid = mode === "move" ? origStart + proposedDx >= 0
            : mode === "trim-left" ? origStart + proposedDx >= 0 && origTrimStart + proposedDx >= 0 && origTrimStart + proposedDx <= clip.source_duration_sec - origTrimEnd - 0.1
            : origTrimEnd - proposedDx * speed >= 0 && origTrimEnd - proposedDx * speed <= clip.source_duration_sec - origTrimStart - 0.1;
          if (Math.abs(delta) <= best && valid) { best = Math.abs(delta); adjustment = delta; guide = target; }
        }
      }
      dxSec += adjustment;
      setSnapGuidePx(guide === null ? null : guide * pxPerSec);
      setProject((cur) => {
        if (!cur) return cur;
        if (mode === "move") {
          const newStart = Math.max(0, origStart + dxSec);
          const delta = newStart - origStart;
          const clips = cur.clips.map((c) => {
            if (c.id === clip.id) return { ...c, start_sec: newStart };
            if (
              cur.ripple_edit &&
              clip.line_id &&
              c.line_id &&
              snapshot.clips.find((sc) => sc.id === c.id)!.start_sec > origStart
            ) {
              const origC = snapshot.clips.find((sc) => sc.id === c.id)!;
              return { ...c, start_sec: Math.max(0, origC.start_sec + delta) };
            }
            return c;
          });
          return { ...cur, clips };
        }
        if (mode === "trim-left") {
          const maxTrim = clip.source_duration_sec - origTrimEnd - 0.1;
          const nextTrim = Math.min(maxTrim, Math.max(0, origTrimStart + dxSec));
          const appliedDelta = nextTrim - origTrimStart;
          const clips = cur.clips.map((c) =>
            c.id === clip.id
              ? {
                  ...c,
                  trim_start_sec: nextTrim,
                  start_sec: Math.max(0, origStart + appliedDelta),
                }
              : c
          );
          return { ...cur, clips };
        }
        const maxTrim = clip.source_duration_sec - origTrimStart - 0.1;
        const nextTrim = Math.min(maxTrim, Math.max(0, origTrimEnd - dxSec * speed));
        const clips = cur.clips.map((c) =>
          c.id === clip.id ? { ...c, trim_end_sec: nextTrim } : c
        );
        return { ...cur, clips };
      });
    };

    const drag = edgeDrag(e.clientX, updateDrag);
    const onMove = (event: MouseEvent) => drag.move(event);
    const onUp = () => {
      drag.stop();
      setSnapGuidePx(null);
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      setProject((cur) => {
        if (cur) {
          setUndoStack((prev) => [...prev.slice(-29), snapshot]);
          setRedoStack([]);
          void invoke("update_project", { project: cur });
        }
        return cur;
      });
    };

    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };

  const handleCreateVoice = async () => {
    if (!newVoiceName.trim() || !newVoiceSource || !newVoiceConsent) {
      showToast("請填寫聲線名稱，並選擇「說話樣本」與「授權錄音」");
      return;
    }
    setBusyMsg("正在轉檔並向 Google 建立專屬複製聲線...");
    try {
      const created = await invoke<VoiceProfile>("create_voice", {
        displayName: newVoiceName.trim(),
        languageCode: newVoiceLang,
        sourcePath: newVoiceSource,
        consentPath: newVoiceConsent,
      });
      setVoices((v) => [...v, created]);
      setNewVoiceName("");
      setNewVoiceSource("");
      setNewVoiceConsent("");
      showToast(`聲線「${created.display_name}」建立成功！`);
    } catch (e) {
      showToast(`聲線建立失敗：${String(e)}`);
    } finally {
      setBusyMsg(null);
    }
  };

  const handleAuditionVoice = async (googleVoiceId: string, provider?: string) => {
    stopPreviewAudio();
    const reqId = ++previewReqIdRef.current;
    const prov = provider || activeTtsProvider;
    setBusyMsg(
      prov.startsWith("custom:") ? t("engines.working") : prov === "seed"
        ? "正在用 Seed TTS 3.0 試唸..."
        : prov === "fish"
        ? "正在用 Fish Audio S3 Pro 試唸..."
        : prov === "elevenlabs"
        ? "正在用 ElevenLabs 試唸..."
        : "正在用 Gemini 3.8 Flash TTS 試唸..."
    );
    try {
      const wavPath = await invoke<string>("audition_voice", {
        googleVoiceId,
        sampleText: auditionText,
        provider: prov,
      });
      if (previewReqIdRef.current !== reqId) return;
      const a = new Audio(convertFileSrc(wavPath));
      a.onended = () => {
        releaseWindowsAudio(a);
        if (previewReqIdRef.current === reqId) previewAudioRef.current = null;
      };
      previewAudioRef.current = a;
      await a.play();
      showToast(prov.startsWith("custom:") ? t("engines.previewPlaying") : "正在播放試聽");
    } catch (e) {
      showToast(prov.startsWith("custom:") ? t("engines.previewFailed", {error:String(e)}) : `試聽失敗：${String(e)}`);
    } finally {
      setBusyMsg(null);
    }
  };

  const handleExport = async () => {
    if (!project) return;
    const outPath = await save({
      defaultPath: `${project.name.replace(/[\\/:*?"<>|]/g, "_")}.${exportFormat}`,
      filters: [{ name: exportFormat.toUpperCase(), extensions: [exportFormat] }],
    });
    if (!outPath) return;
    setActiveModal(null);
    setBusyMsg("正在用 FFmpeg 進行多軌混音與母帶輸出...");
    try {
      const res = await invoke<ExportResult>("export_master", {
        req: {
          output_path: outPath,
          format: exportFormat,
          normalize_lufs: exportLufs,
          voice_enhance: voiceEnhance,
          export_srt: exportSrt,
          export_stems: exportStems,
          srt_max_chars: srtMaxChars,
          srt_strip_trailing_punct: srtStripPunct,
          cover_image_path: project.cover_image_path || null,
          meta_title: project.meta_title || project.name,
          meta_artist: project.meta_artist || null,
          meta_album: project.meta_album || null,
          meta_album_artist: project.meta_album_artist || null,
          meta_genre: project.meta_genre || null,
          meta_year: project.meta_year || null,
          meta_track: project.meta_track || null,
          meta_comment: project.meta_comment || null,
        },
      });
      showToast(
        `匯出完成！主檔：${res.audio_path}${res.srt_path ? "（含 SRT 字幕）" : ""}`
      );
    } catch (e) {
      showToast(`匯出失敗：${String(e)}`);
    } finally {
      setBusyMsg(null);
    }
  };

  const loadAiMusic = useCallback(async () => {
    try {
      const list = await invoke<SoundAsset[]>("list_ai_music");
      setAiMusicList(list);
    } catch {
      // ignore
    }
  }, []);

  useEffect(() => {
    void loadAiMusic();
  }, [loadAiMusic]);

  useEffect(() => {
    if (activeModal === "sounds") {
      void loadAiMusic();
    }
  }, [activeModal, loadAiMusic]);

  const handleGenerateAiMusic = async () => {
    const prompt = aiPrompt.trim();
    if (!prompt) {
      showToast(t("sounds.aiPromptRequired"));
      return;
    }
    const parsedDur = parseFloat(aiDurationSec);
    const targetDur = Number.isFinite(parsedDur) && parsedDur >= 2 ? Math.min(300, parsedDur) : null;
    setAiGenerating(true);
    setBusyMsg(t("sounds.aiGeneratingMsg"));
    try {
      const created = await invoke<SoundAsset>("generate_ai_music", {
        prompt,
        model: aiModel,
        title: null,
        instrumental: aiInstrumental,
        durationSec: targetDur,
      });
      await loadAiMusic();
      setSoundPage(1);
      showToast(t("sounds.aiGeneratedOk", { name: created.name, sec: created.duration_sec.toFixed(1) }));
    } catch (e) {
      showToast(String(e));
    } finally {
      setAiGenerating(false);
      setBusyMsg(null);
    }
  };

  const handleRenameAiMusic = async (id: string) => {
    const nextName = renamingAiText.trim();
    if (!nextName) {
      setRenamingAiId(null);
      return;
    }
    try {
      const updated = await invoke<SoundAsset>("rename_ai_music", { id, newName: nextName });
      setAiMusicList((prev) => prev.map((a) => (a.id === id ? updated : a)));
      // Also keep favorite entry name synced if starred
      const favs = settings.favorite_sounds || [];
      if (favs.some((f) => f.id === id)) {
        const nextSettings = {
          ...settings,
          favorite_sounds: favs.map((f) => (f.id === id ? { ...f, name: updated.name } : f)),
        };
        setSettings(nextSettings);
        void invoke("update_settings", { settings: nextSettings });
      }
      setRenamingAiId(null);
      showToast(t("sounds.aiRenamedOk"));
    } catch (e) {
      showToast(String(e));
    }
  };

  const handleDeleteAiMusic = async (asset: SoundAsset) => {
    try {
      if (!IS_MAC) { stopPreviewAudio(); stopPlayback(); }
      await invoke("delete_ai_music", { id: asset.id });
      setAiMusicList((prev) => prev.filter((a) => a.id !== asset.id));
      // Remove from favorites if starred
      const favs = settings.favorite_sounds || [];
      if (favs.some((f) => f.id === asset.id)) {
        const nextSettings = {
          ...settings,
          favorite_sounds: favs.filter((f) => f.id !== asset.id),
        };
        setSettings(nextSettings);
        void invoke("update_settings", { settings: nextSettings });
      }
      showToast(t("sounds.aiDeletedOk", { name: asset.name }));
    } catch (e) {
      showToast(String(e));
    }
  };

  const startTrackReorderDrag = (e: React.MouseEvent, sourceTrackId: string) => {
    if (!project || project.tracks.length < 2) return;
    const tag = (e.target as HTMLElement)?.tagName;
    if (tag === "INPUT" || tag === "SELECT" || tag === "BUTTON" || tag === "OPTION") return;
    if ((e.target as HTMLElement)?.closest("button, input, select")) return;

    e.preventDefault();
    setDraggingTrackId(sourceTrackId);
    let currentTargetId: string | null = sourceTrackId;
    let currentPos: "before" | "after" = "before";

    const onMove = (ev: MouseEvent) => {
      const container = trackHeadersRef.current;
      if (!container) return;
      const rows = Array.from(container.querySelectorAll<HTMLElement>("[data-track-id]"));
      let bestId: string | null = null;
      let bestPos: "before" | "after" = "before";
      for (const row of rows) {
        const rect = row.getBoundingClientRect();
        if (ev.clientY >= rect.top && ev.clientY <= rect.bottom) {
          bestId = row.dataset.trackId || null;
          bestPos = ev.clientY < rect.top + rect.height / 2 ? "before" : "after";
          break;
        }
      }
      if (!bestId && rows.length > 0) {
        const firstRect = rows[0].getBoundingClientRect();
        const lastRect = rows[rows.length - 1].getBoundingClientRect();
        if (ev.clientY < firstRect.top) {
          bestId = rows[0].dataset.trackId || null;
          bestPos = "before";
        } else if (ev.clientY > lastRect.bottom) {
          bestId = rows[rows.length - 1].dataset.trackId || null;
          bestPos = "after";
        }
      }
      currentTargetId = bestId;
      currentPos = bestPos;
      setDragOverTrackId(bestId);
      setDragOverPosition(bestPos);
    };

    const onUp = () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      setDraggingTrackId(null);
      setDragOverTrackId(null);

      if (!currentTargetId || currentTargetId === sourceTrackId) return;
      const fromIdx = project.tracks.findIndex((t) => t.id === sourceTrackId);
      const toIdx = project.tracks.findIndex((t) => t.id === currentTargetId);
      if (fromIdx < 0 || toIdx < 0 || fromIdx === toIdx) return;

      const reordered = [...project.tracks];
      const [moved] = reordered.splice(fromIdx, 1);
      let insertIdx = reordered.findIndex((t) => t.id === currentTargetId);
      if (currentPos === "after") insertIdx += 1;
      reordered.splice(insertIdx, 0, moved);
      void commitProject({ ...project, tracks: reordered });
    };

    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };

  const selectedLine = useMemo(
    () => project?.lines.find((l) => l.id === selectedLineId) || null,
    [project, selectedLineId]
  );

  const selectedClip = useMemo(() => {
    if (!project) return null;
    if (selectedClipId) {
      const exact = project.clips.find((c) => c.id === selectedClipId);
      if (exact) return exact;
    }
    if (selectedLineId) {
      return project.clips.find((c) => c.line_id === selectedLineId) || null;
    }
    return null;
  }, [project, selectedClipId, selectedLineId]);

  const changeLocale = async (nextLocale: LocaleCode) => {
    const next = { ...settings, locale: nextLocale };
    setSettings(next);
    await invoke("update_settings", { settings: next });
  };

  const filteredVoices = useMemo(() => {
    const q = voiceSearch.trim().toLowerCase();
    if (!q) return voices;
    return voices.filter(
      (v) =>
        v.display_name.toLowerCase().includes(q) ||
        v.google_voice_id.toLowerCase().includes(q) ||
        v.kind.toLowerCase().includes(q)
    );
  }, [voices, voiceSearch]);

  // Extensible 2-Column Multi-Provider Voice Studio (Per-Track Apply Popover + Full-Field Search + Unified Filters)
  const renderVoiceStudioModal = () => {
    const speakerTracks = project ? project.tracks.filter((tr) => tr.kind === "speaker") : [];

    const applyVoiceToSpecificTrack = (
      provider: "gemini" | "seed" | "fish" | "elevenlabs",
      voiceId: string,
      label: string,
      trackId: string | "__NEW__"
    ) => {
      if (!project) return;
      if (trackId === "__NEW__") {
        const colors = ["#10B981", "#8B5CF6", "#0EA5E9", "#F97316", "#F59E0B", "#EC4899"];
        const newTr: Track = {
          id: `track-${Date.now()}`,
          name: label,
          kind: "speaker",
          voice_id: provider === "gemini" ? voiceId : "Kore",
          seed_voice_id: provider === "seed" ? voiceId : "zh_female_vv_uranus_bigtts",
          fish_voice_id: provider === "fish" ? voiceId : "default",
          elevenlabs_voice_id: provider === "elevenlabs" ? voiceId : "EXAVITQu4vr4xnSDxMaL",
          tts_provider: provider,
          color: colors[project.tracks.length % colors.length],
          volume: 1.0,
          muted: false,
          solo: false,
        };
        void commitProject({ ...project, tracks: [...project.tracks, newTr] });
        showToast(t("voices.appliedToTrack", { voice: label, track: newTr.name }));
      } else {
        const target = project.tracks.find((tr) => tr.id === trackId);
        const tracks = project.tracks.map((tr) =>
          tr.id === trackId
            ? provider === "seed"
              ? { ...tr, tts_provider: "seed" as const, seed_voice_id: voiceId }
              : provider === "fish"
              ? { ...tr, tts_provider: "fish" as const, fish_voice_id: voiceId }
              : provider === "elevenlabs"
              ? { ...tr, tts_provider: "elevenlabs" as const, elevenlabs_voice_id: voiceId }
              : { ...tr, tts_provider: "gemini" as const, voice_id: voiceId }
            : tr
        );
        void commitProject({ ...project, tracks }, false);
        showToast(t("voices.appliedToTrack", { voice: label, track: target?.name || "" }));
      }
      setApplyPopoverVoiceId(null);
      if (voiceTargetTrackId) {
        setVoiceTargetTrackId(null);
        setActiveModal(null);
      }
    };

    const geminiDisplayed = voices.filter((v) => {
      const meta = getVoiceMeta(v.google_voice_id, v.display_name, "gemini", locale);
      if (voiceGenderFilter === "female") return meta.gender === "female";
      if (voiceGenderFilter === "male") return meta.gender === "male";
      if (voiceGenderFilter === "fav") return favGeminiIds.includes(v.google_voice_id);
      if (voiceGenderFilter === "cloned") return v.kind === "replicated";
      return true;
    });

    const seedDisplayed = seedVoices.filter((v) => {
      const meta = getVoiceMeta(v.google_voice_id, v.display_name, "seed", locale);
      if (voiceGenderFilter === "female") return meta.gender === "female";
      if (voiceGenderFilter === "male") return meta.gender === "male";
      if (voiceGenderFilter === "fav") return favSeedIds.includes(v.google_voice_id);
      if (voiceGenderFilter === "cloned") return v.kind === "replicated";
      return true;
    });

    const fishDisplayed = fishVoices.filter((v) => {
      const meta = getVoiceMeta(v.google_voice_id, v.display_name, "fish", locale);
      if (fishCategory === "preset_female") return v.kind === "fish_prebuilt" && meta.gender === "female";
      if (fishCategory === "preset_male") return v.kind === "fish_prebuilt" && meta.gender === "male";
      if (fishCategory === "fav") return favFishIds.includes(v.google_voice_id);
      if (fishCategory === "cloned") return v.kind === "replicated";
      return true;
    });

    const formatCount = (n: number) =>
      n >= 1000000 ? `${(n / 1000000).toFixed(1)}M` : n >= 1000 ? `${(n / 1000).toFixed(1)}K` : String(n);

    const renderApplyControl = (provider: "gemini" | "seed" | "fish" | "elevenlabs", voiceId: string, label: string) => {
      if (!project) return null;
      const key = `${provider}:${voiceId}`;
      const isOpen = applyPopoverVoiceId === key;
      return (
        <div className="popover-anchor" onClick={(e) => e.stopPropagation()}>
          <button
            className="btn btn-sm btn-primary"
            onClick={() => setApplyPopoverVoiceId(isOpen ? null : key)}
          >
            {t("voices.applyBtn")} <ChevronDown size={11} />
          </button>
          {isOpen && (
            <div className="glass-strong apple-popover-menu align-right" style={{ minWidth: 190 }}>
              {speakerTracks.map((tr) => {
                const trProv = tr.tts_provider || activeTtsProvider;
                const isSame =
                  trProv === provider &&
                  (provider === "seed"
                    ? tr.seed_voice_id === voiceId
                    : provider === "fish"
                    ? tr.fish_voice_id === voiceId
                    : provider === "elevenlabs"
                    ? tr.elevenlabs_voice_id === voiceId
                    : tr.voice_id === voiceId);
                return (
                  <button
                    key={tr.id}
                    className="ctx-item"
                    onClick={() => applyVoiceToSpecificTrack(provider, voiceId, label, tr.id)}
                  >
                    <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                      <span className="color-dot" style={{ background: tr.color }} />
                      {tr.name}
                    </span>
                    {isSame && <Check size={12} color="var(--accent-strong)" />}
                  </button>
                );
              })}
              <div style={{ height: 1, background: "var(--glass-stroke)", margin: "3px 4px" }} />
              <button
                className="ctx-item"
                onClick={() => applyVoiceToSpecificTrack(provider, voiceId, label, "__NEW__")}
              >
                <span style={{ display: "inline-flex", alignItems: "center", gap: 6, color: "var(--accent-strong)", fontWeight: 700 }}>
                  <Plus size={12} /> {t("voices.newSpeakerTrack")}
                </span>
              </button>
            </div>
          )}
        </div>
      );
    };

    return (
      <div
        className="modal-backdrop"
        onClick={() => {
          setApplyPopoverVoiceId(null);
          setVoiceTargetTrackId(null);
          setActiveModal(null);
        }}
      >
        <div
          className="glass-strong modal-box modal-wide voice-studio-modal"
          onClick={(e) => {
            e.stopPropagation();
            if (applyPopoverVoiceId) setApplyPopoverVoiceId(null);
          }}
        >
          <div className="modal-header">
            <span>{t("voices.title")}</span>
            <button
              className="btn btn-icon"
              onClick={() => {
                setApplyPopoverVoiceId(null);
                setVoiceTargetTrackId(null);
                setActiveModal(null);
              }}
            >
              <X size={14} />
            </button>
          </div>

          <div className="voice-studio-grid">
            <nav className="provider-sidebar">
              <div style={{ fontSize: 11, fontWeight: 700, color: "var(--text-muted)", padding: "2px 6px" }}>
                TTS PROVIDERS
              </div>
              <button
                className={`provider-item ${voiceProvider === "gemini" ? "active" : ""}`}
                onClick={() => { setVoiceProvider("gemini"); setVoiceGenderFilter("all"); setApplyPopoverVoiceId(null); }}
              >
                <span>{t("voices.providerGemini")}</span>
                <span className="meta-pill accent">{voices.length}</span>
              </button>
              <button
                className={`provider-item ${voiceProvider === "seed" ? "active" : ""}`}
                onClick={() => { setVoiceProvider("seed"); setVoiceGenderFilter("all"); setSeedLangFilter("all"); setApplyPopoverVoiceId(null); }}
              >
                <span>Seed TTS 3.0</span>
                <span className="meta-pill seed-pill">{seedVoices.length}</span>
              </button>
              <button
                className={`provider-item ${voiceProvider === "fish" ? "active" : ""}`}
                onClick={() => {
                  setVoiceProvider("fish");
                  setVoiceGenderFilter("all");
                  setApplyPopoverVoiceId(null);
                  if ((settings.fish_api_key || "").trim() && fishCatalogItems.length === 0) {
                    void fetchFishCatalog({ mode: "trending", page: 1, append: false });
                  }
                }}
              >
                <span>Fish Audio S3</span>
                <span className="meta-pill fish-pill">
                  {fishCatalogTotal > 0 ? formatCount(fishCatalogTotal) : fishVoices.length}
                </span>
              </button>
              <button
                className={`provider-item ${voiceProvider === "elevenlabs" ? "active" : ""}`}
                onClick={() => {
                  setVoiceProvider("elevenlabs");
                  setVoiceGenderFilter("all");
                  setApplyPopoverVoiceId(null);
                  if ((settings.elevenlabs_api_key || "").trim() && elMyVoices.length === 0) {
                    void fetchElMyVoices();
                  }
                }}
              >
                <span>ElevenLabs</span>
                <span className="meta-pill el-pill">
                  {elMyVoices.length > 0 ? elMyVoices.length : elevenlabsVoices.length}
                </span>
              </button>
              {(settings.custom_engines || []).map(engine => <button key={engine.id} className={`provider-item ${voiceProvider === `custom:${engine.id}` ? "active" : ""}`} onClick={() => setVoiceProvider(`custom:${engine.id}`)}><span>{engine.name}</span><span className="meta-pill">{t(`engines.${engine.location}`)}</span></button>)}
              <button className={`provider-item provider-add-engine ${voiceProvider === "add-engine" ? "active" : ""}`} onClick={() => setVoiceProvider("add-engine")}><Plus size={14}/><span>{t("engines.add")}</span></button>
            </nav>

            <div style={{ display: "flex", flexDirection: "column", gap: 10, minWidth: 0 }}>
              {voiceProvider === "gemini" && (
                <>
                  <div className="segmented-control">
                    <button
                      className={`seg-btn ${voiceSubTab === "browse" ? "active" : ""}`}
                      onClick={() => setVoiceSubTab("browse")}
                    >
                      {t("voices.browseTab")} ({voices.length})
                    </button>
                    <button
                      className={`seg-btn ${voiceSubTab === "clone" ? "active" : ""}`}
                      onClick={() => setVoiceSubTab("clone")}
                    >
                      {t("voices.cloneTab")}
                    </button>
                  </div>

                  {voiceSubTab === "browse" ? (
                    <>
                      <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
                        <input
                          className="text-input"
                          value={auditionText}
                          onChange={(e) => {
                            setAuditionText(e.target.value);
                            setAuditionEdited(e.target.value.trim().length > 0);
                          }}
                          placeholder={presets.auditionSample}
                        />
                        <button
                          className="btn btn-sm"
                          onClick={async () => {
                            try {
                              const v = await invoke<VoiceProfile[]>("sync_voices");
                              setVoices(v);
                              showToast(t("voices.syncedOk"));
                            } catch (e) {
                              showToast(String(e));
                            }
                          }}
                        >
                          <RefreshCw size={12} /> {t("voices.syncCloud")}
                        </button>
                      </div>

                      <div className="voice-filter-row">
                        <div className="voice-filter-chips">
                          {(["all", "female", "male", "fav", "cloned"] as const).map((f) => (
                            <button
                              key={f}
                              className={`tag-chip ${voiceGenderFilter === f ? "btn-active" : ""}`}
                              onClick={() => setVoiceGenderFilter(f)}
                            >
                              {f === "all"
                                ? t("voices.filterAll")
                                : f === "female"
                                ? `♀ ${t("voices.filterFemale")}`
                                : f === "male"
                                ? `♂ ${t("voices.filterMale")}`
                                : f === "fav"
                                ? `★ ${t("voices.filterFav")} (${favGeminiIds.length}/8)`
                                : t("voices.filterCloned")}
                            </button>
                          ))}
                        </div>
                      </div>

                      <div className="voice-card-list">
                        {geminiDisplayed.map((v) => {
                          const meta = getVoiceMeta(v.google_voice_id, v.display_name, "gemini", locale);
                          const isFav = favGeminiIds.includes(v.google_voice_id);
                          return (
                            <div key={v.id} className="voice-item-card">
                              <div className="voice-item-info">
                                <span className={`voice-gender-badge ${meta.gender}`}>{meta.genderSymbol}</span>
                                <div style={{ minWidth: 0 }}>
                                  <div className="voice-item-top">
                                    <strong>{meta.name}</strong>
                                    <span className="voice-lang-badge has-tooltip" data-tooltip={GEMINI_24_LANGS_TOOLTIP}>
                                      {meta.langTag}
                                    </span>
                                  </div>
                                  <div className="voice-item-desc">{meta.desc}</div>
                                </div>
                              </div>
                              <div className="voice-item-actions">
                                <button
                                  className="btn btn-sm"
                                  onClick={() => void handleAuditionVoice(v.google_voice_id, "gemini")}
                                >
                                  <Play size={11} /> {t("voices.audition")}
                                </button>
                                <button
                                  className={`btn btn-sm btn-icon ${isFav ? "btn-active" : ""}`}
                                  title={t("voices.favTooltip")}
                                  onClick={() => void toggleFavVoice("gemini", v.google_voice_id)}
                                >
                                  <Star size={12} fill={isFav ? "currentColor" : "none"} />
                                </button>
                                {renderApplyControl("gemini", v.google_voice_id, meta.name)}
                              </div>
                            </div>
                          );
                        })}
                      </div>
                    </>
                  ) : (
                    <div className="inspector-card" style={{ gap: 12, padding: 16 }}>
                      <div style={{ fontWeight: 700, fontSize: 13.5 }}>{t("voices.cloneTitle")}</div>
                      <div style={{ fontSize: 12, color: "var(--text-secondary)", lineHeight: 1.6 }}>
                        {t("voices.cloneStep1")}<br />
                        {t("voices.cloneStep2")}<br />
                        <code style={{ display: "inline-block", marginTop: 4, padding: "4px 8px", borderRadius: 6, background: "var(--glass-subtle)" }}>
                          {CONSENT_PHRASE}
                        </code>
                      </div>
                      <div style={{ display: "grid", gridTemplateColumns: "1fr 150px", gap: 8 }}>
                        <input
                          className="text-input"
                          placeholder={t("voices.cloneNamePlaceholder")}
                          value={newVoiceName}
                          onChange={(e) => setNewVoiceName(e.target.value)}
                        />
                        <select
                          className="select-input"
                          value={newVoiceLang}
                          onChange={(e) => setNewVoiceLang(e.target.value)}
                        >
                          <option value="en-US">{t("voices.cloneLangEn")}</option>
                          <option value="zh-CN">{t("voices.cloneLangZh")}</option>
                        </select>
                      </div>
                      <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                        <button
                          className="btn btn-sm"
                          onClick={async () => {
                            const p = await open({
                              filters: [{ name: "Audio", extensions: ["wav", "m4a", "mp3"] }],
                            });
                            if (typeof p === "string") setNewVoiceSource(p);
                          }}
                        >
                          {t("voices.clonePickSample")} {newVoiceSource ? "✓" : ""}
                        </button>
                        <button
                          className="btn btn-sm"
                          onClick={async () => {
                            const p = await open({
                              filters: [{ name: "Audio", extensions: ["wav", "m4a", "mp3"] }],
                            });
                            if (typeof p === "string") setNewVoiceConsent(p);
                          }}
                        >
                          {t("voices.clonePickConsent")} {newVoiceConsent ? "✓" : ""}
                        </button>
                        <button className="btn btn-sm btn-primary" onClick={handleCreateVoice}>
                          {t("voices.cloneSubmit")}
                        </button>
                      </div>
                    </div>
                  )}
                </>
              )}

              {voiceProvider === "seed" && (
                <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
                  <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
                    <input
                      className="text-input"
                      value={auditionText}
                      onChange={(e) => {
                        setAuditionText(e.target.value);
                        setAuditionEdited(e.target.value.trim().length > 0);
                      }}
                      placeholder={presets.auditionSample}
                    />
                  </div>
                  <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr auto", gap: 6 }}>
                    <input
                      className="text-input"
                      value={newSeedSpeakerName}
                      onChange={(e) => setNewSeedSpeakerName(e.target.value)}
                      placeholder={t("seed.customNamePlaceholder")}
                    />
                    <input
                      className="text-input"
                      value={newSeedSpeakerId}
                      onChange={(e) => setNewSeedSpeakerId(e.target.value)}
                      placeholder={t("seed.customIdPlaceholder")}
                    />
                    <button
                      className="btn btn-sm btn-primary"
                      onClick={async () => {
                        const sid = newSeedSpeakerId.trim();
                        if (!sid) return;
                        const disp = newSeedSpeakerName.trim() || sid;
                        const customItem: VoiceProfile = {
                          id: `seed_custom_${Date.now()}`,
                          display_name: disp,
                          kind: "replicated",
                          google_voice_id: sid,
                          language_code: "multi",
                        };
                        const nextCustom = [customItem, ...(settings.seed_custom_voices || [])];
                        const nextSettings: AppSettings = { ...settings, seed_custom_voices: nextCustom };
                        setSettings(nextSettings);
                        await invoke("update_settings", { settings: nextSettings }).catch(() => {});
                        setNewSeedSpeakerId("");
                        setNewSeedSpeakerName("");
                        await loadSeedVoices();
                        showToast(`★ ${disp}`);
                      }}
                    >
                      <Plus size={12} /> {t("seed.addSpeakerBtn")}
                    </button>
                  </div>

                  <div className="voice-filter-row">
                    <div className="voice-filter-chips">
                      {(["all", "female", "male", "fav"] as const).map((f) => (
                        <button
                          key={f}
                          className={`tag-chip ${voiceGenderFilter === f ? "btn-active" : ""}`}
                          onClick={() => setVoiceGenderFilter(f)}
                        >
                          {f === "all"
                            ? t("voices.filterAll")
                            : f === "female"
                            ? `♀ ${t("voices.filterFemale")}`
                            : f === "male"
                            ? `♂ ${t("voices.filterMale")}`
                            : `★ ${t("voices.filterFav")} (${favSeedIds.length}/8)`}
                        </button>
                      ))}
                    </div>
                  </div>

                  <div className="voice-card-list">
                    {seedDisplayed.map((v) => {
                      const meta = getVoiceMeta(v.google_voice_id, v.display_name, "seed", locale);
                      const isFav = favSeedIds.includes(v.google_voice_id);
                      return (
                        <div key={v.id} className="voice-item-card">
                          <div className="voice-item-info">
                            <span className={`voice-gender-badge ${meta.gender}`}>{meta.genderSymbol}</span>
                            <div style={{ minWidth: 0 }}>
                              <div className="voice-item-top">
                                <strong>{meta.name}</strong>
                                <span className="voice-lang-badge seed">{meta.langTag}</span>
                              </div>
                              <div className="voice-item-desc">{meta.desc}</div>
                            </div>
                          </div>
                          <div className="voice-item-actions">
                            <button
                              className="btn btn-sm"
                              onClick={() => void handleAuditionVoice(v.google_voice_id, "seed")}
                            >
                              <Play size={11} /> {t("voices.audition")}
                            </button>
                            <button
                              className={`btn btn-sm btn-icon ${isFav ? "btn-active" : ""}`}
                              title={t("voices.favTooltip")}
                              onClick={() => void toggleFavVoice("seed", v.google_voice_id)}
                            >
                              <Star size={12} fill={isFav ? "currentColor" : "none"} />
                            </button>
                            {renderApplyControl("seed", v.google_voice_id, meta.name)}
                            {v.kind === "replicated" && (
                              <button
                                className="btn btn-sm btn-icon"
                                onClick={async () => {
                                  const nextCustom = (settings.seed_custom_voices || []).filter(
                                    (c) => c.google_voice_id !== v.google_voice_id
                                  );
                                  const nextSettings: AppSettings = { ...settings, seed_custom_voices: nextCustom };
                                  setSettings(nextSettings);
                                  await invoke("update_settings", { settings: nextSettings }).catch(() => {});
                                  await loadSeedVoices();
                                }}
                              >
                                <Trash2 size={11} />
                              </button>
                            )}
                          </div>
                        </div>
                      );
                    })}
                  </div>
                </div>
              )}

              {voiceProvider === "fish" && (
                <div style={{ display: "flex", flexDirection: "column", gap: 9 }}>
                  <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
                    <input
                      className="text-input"
                      value={auditionText}
                      onChange={(e) => {
                        setAuditionText(e.target.value);
                        setAuditionEdited(e.target.value.trim().length > 0);
                      }}
                      placeholder={presets.auditionSample}
                    />
                  </div>

                  {/* 7 Top-Level Categories: 全部 · 預設女聲 · 預設男聲 · 常用 · 克隆 · 社群聲線 · 熱門聲線 */}
                  <div className="voice-filter-row">
                    <div className="voice-filter-chips">
                      {(
                        [
                          ["all", t("voices.filterAll")],
                          ["preset_female", `♀ ${t("fish.catPresetFemale")}`],
                          ["preset_male", `♂ ${t("fish.catPresetMale")}`],
                          ["fav", `★ ${t("voices.filterFav")} (${favFishIds.length}/8)`],
                          ["cloned", t("voices.filterCloned")],
                          ["community", t("fish.catCommunity")],
                          ["trending", t("fish.catTrending")],
                        ] as const
                      ).map(([cat, label]) => (
                        <button
                          key={cat}
                          className={`tag-chip ${fishCategory === cat ? "btn-active" : ""}`}
                          onClick={() => setFishCategory(cat)}
                        >
                          {label}
                        </button>
                      ))}
                    </div>
                  </div>

                  {/* Inside Sub-Filters ONLY for 社群聲線 & 熱門聲線 (keeps 預設女聲 / 預設男聲 100% pure) */}
                  {(fishCategory === "community" || fishCategory === "trending") && (
                    <div
                      style={{
                        display: "flex",
                        flexDirection: "column",
                        gap: 7,
                        padding: "8px 10px",
                        borderRadius: 10,
                        background: "rgba(2, 132, 199, 0.05)",
                        border: "1px solid rgba(2, 132, 199, 0.22)",
                      }}
                    >
                      {fishCategory === "community" && (
                        <div style={{ display: "flex", gap: 6 }}>
                          <input
                            className="text-input"
                            style={{ fontSize: 12, padding: "5px 10px" }}
                            value={fishQuery}
                            onChange={(e) => setFishQuery(e.target.value)}
                            onKeyDown={(e) => {
                              if (e.key === "Enter") {
                                void fetchFishCatalog({
                                  mode: "community",
                                  page: 1,
                                  append: false,
                                  query: fishQuery,
                                  lang: fishLangFilter,
                                  tag: fishTagFilter,
                                });
                              }
                            }}
                            placeholder={t("fish.searchPlaceholder")}
                          />
                          <button
                            className="btn btn-sm btn-primary"
                            disabled={fishCatalogLoading}
                            onClick={() =>
                              void fetchFishCatalog({
                                mode: "community",
                                page: 1,
                                append: false,
                                query: fishQuery,
                                lang: fishLangFilter,
                                tag: fishTagFilter,
                              })
                            }
                          >
                            <Search size={12} /> {t("fish.searchBtn")}
                          </button>
                        </div>
                      )}
                      <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
                        <select
                          className="select-input"
                          style={{ width: "auto", minWidth: 112, fontSize: 11.5, padding: "3px 8px" }}
                          value={fishLangFilter}
                          onChange={(e) => setFishLangFilter(e.target.value)}
                        >
                          <option value="all">{t("voices.filterAll")} Lang</option>
                          <option value="zh">中文 (ZH)</option>
                          <option value="en">English (EN)</option>
                          <option value="ja">日本語 (JA)</option>
                          <option value="ko">한국어 (KO)</option>
                          <option value="es">Español (ES)</option>
                          <option value="fr">Français (FR)</option>
                        </select>
                        {(
                          [
                            ["all", t("voices.filterAll")],
                            ["female", `♀ ${t("voices.filterFemale")}`],
                            ["male", `♂ ${t("voices.filterMale")}`],
                            ["narration", t("fish.tagNarration")],
                            ["anime", t("fish.tagAnime")],
                            ["character", t("fish.tagCharacter")],
                            ["asmr", "ASMR"],
                          ] as const
                        ).map(([tg, label]) => (
                          <button
                            key={tg}
                            className={`tag-chip ${fishTagFilter === tg ? "btn-active" : ""}`}
                            onClick={() => setFishTagFilter(tg)}
                          >
                            {label}
                          </button>
                        ))}
                      </div>
                    </div>
                  )}

                  {/* Custom Reference ID bar shown in 全部 & 克隆 */}
                  {(fishCategory === "all" || fishCategory === "cloned") && (
                    <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr auto", gap: 6 }}>
                      <input
                        className="text-input"
                        value={newFishVoiceName}
                        onChange={(e) => setNewFishVoiceName(e.target.value)}
                        placeholder={t("fish.customNamePlaceholder")}
                      />
                      <input
                        className="text-input"
                        value={newFishVoiceId}
                        onChange={(e) => setNewFishVoiceId(e.target.value)}
                        placeholder={t("fish.customIdPlaceholder")}
                      />
                      <button
                        className="btn btn-sm btn-primary"
                        onClick={async () => {
                          const fid = newFishVoiceId.trim();
                          if (!fid) return;
                          const disp = newFishVoiceName.trim() || fid;
                          const customItem: VoiceProfile = {
                            id: `fish_custom_${Date.now()}`,
                            display_name: disp,
                            kind: "replicated",
                            google_voice_id: fid,
                            language_code: "multi",
                          };
                          const nextCustom = [customItem, ...(settings.fish_custom_voices || [])];
                          const nextSettings: AppSettings = { ...settings, fish_custom_voices: nextCustom };
                          setSettings(nextSettings);
                          await invoke("update_settings", { settings: nextSettings }).catch(() => {});
                          setNewFishVoiceId("");
                          setNewFishVoiceName("");
                          await loadFishVoices();
                          showToast(`★ ${disp}`);
                        }}
                      >
                        <Plus size={12} /> {t("seed.addSpeakerBtn")}
                      </button>
                    </div>
                  )}

                  {/* Voice List: Online Community / Trending Catalog vs Local Presets / Fav / Cloned */}
                  {fishCategory === "community" || fishCategory === "trending" ? (
                    <div className="voice-card-list">
                      {!(settings.fish_api_key || "").trim() ? (
                        <div className="inspector-card" style={{ padding: 14, fontSize: 12, color: "var(--text-muted)" }}>
                          {t("fish.needKeyHint")}
                        </div>
                      ) : fishCatalogLoading && fishCatalogItems.length === 0 ? (
                        <div className="inspector-card" style={{ padding: 14, fontSize: 12, color: "var(--text-muted)" }}>
                          Loading Fish Audio voices...
                        </div>
                      ) : (
                        <>
                          {fishCatalogItems.map((cv) => {
                            const isFav = favFishIds.includes(cv.id);
                            const langLabel = cv.languages.length > 0 ? cv.languages.join(" · ").toUpperCase() : "MULTI";
                            const genderHint = cv.tags.some((x) => /female|女/i.test(x))
                              ? "female"
                              : cv.tags.some((x) => /male|男/i.test(x))
                              ? "male"
                              : "custom";
                            return (
                              <div key={cv.id} className="voice-item-card">
                                <div className="voice-item-info">
                                  <span className={`voice-gender-badge ${genderHint}`}>
                                    {genderHint === "female" ? "♀" : genderHint === "male" ? "♂" : "★"}
                                  </span>
                                  <div style={{ minWidth: 0 }}>
                                    <div className="voice-item-top">
                                      <strong>{cv.title}</strong>
                                      <span className="voice-lang-badge fish">{langLabel}</span>
                                      {cv.task_count > 0 && (
                                        <span style={{ fontSize: 10.5, color: "var(--text-muted)" }}>
                                          {formatCount(cv.task_count)}
                                        </span>
                                      )}
                                    </div>
                                    <div className="voice-item-desc">
                                      {cv.description || cv.tags.join(" · ") || cv.id}
                                    </div>
                                  </div>
                                </div>
                                <div className="voice-item-actions">
                                  <button
                                    className="btn btn-sm"
                                    onClick={() => void handleAuditionVoice(cv.id, "fish")}
                                  >
                                    <Play size={11} /> {t("voices.audition")}
                                  </button>
                                  <button
                                    className={`btn btn-sm btn-icon ${isFav ? "btn-active" : ""}`}
                                    title={t("voices.favTooltip")}
                                    onClick={async () => {
                                      await ensureFishVoiceSaved(cv.id, cv.title, cv.languages[0] || "multi");
                                      await toggleFavVoice("fish", cv.id);
                                    }}
                                  >
                                    <Star size={12} fill={isFav ? "currentColor" : "none"} />
                                  </button>
                                  <div
                                    onClick={() => {
                                      void ensureFishVoiceSaved(cv.id, cv.title, cv.languages[0] || "multi");
                                    }}
                                  >
                                    {renderApplyControl("fish", cv.id, cv.title)}
                                  </div>
                                </div>
                              </div>
                            );
                          })}
                          {fishCatalogItems.length < fishCatalogTotal && (
                            <button
                              className="btn btn-sm"
                              style={{ alignSelf: "center", marginTop: 4 }}
                              disabled={fishCatalogLoading}
                              onClick={() =>
                                void fetchFishCatalog({
                                  mode: fishCategory,
                                  page: fishCatalogPage + 1,
                                  append: true,
                                  query: fishQuery,
                                  lang: fishLangFilter,
                                  tag: fishTagFilter,
                                })
                              }
                            >
                              {fishCatalogLoading
                                ? "Loading..."
                                : `${t("fish.loadMore")} (${fishCatalogItems.length} / ${formatCount(fishCatalogTotal)})`}
                            </button>
                          )}
                        </>
                      )}
                    </div>
                  ) : (
                    <div className="voice-card-list">
                      {fishDisplayed.map((v) => {
                        const meta = getVoiceMeta(v.google_voice_id, v.display_name, "fish", locale);
                        const isFav = favFishIds.includes(v.google_voice_id);
                        return (
                          <div key={v.id} className="voice-item-card">
                            <div className="voice-item-info">
                              <span className={`voice-gender-badge ${meta.gender}`}>{meta.genderSymbol}</span>
                              <div style={{ minWidth: 0 }}>
                                <div className="voice-item-top">
                                  <strong>{meta.name}</strong>
                                  <span className="voice-lang-badge fish">
                                    {v.language_code && v.language_code !== "multi" ? v.language_code.toUpperCase() : meta.langTag}
                                  </span>
                                </div>
                                <div className="voice-item-desc">{meta.desc}</div>
                              </div>
                            </div>
                            <div className="voice-item-actions">
                              <button
                                className="btn btn-sm"
                                onClick={() => void handleAuditionVoice(v.google_voice_id, "fish")}
                              >
                                <Play size={11} /> {t("voices.audition")}
                              </button>
                              <button
                                className={`btn btn-sm btn-icon ${isFav ? "btn-active" : ""}`}
                                title={t("voices.favTooltip")}
                                onClick={() => void toggleFavVoice("fish", v.google_voice_id)}
                              >
                                <Star size={12} fill={isFav ? "currentColor" : "none"} />
                              </button>
                              {renderApplyControl("fish", v.google_voice_id, meta.name)}
                              {v.kind !== "fish_prebuilt" && (
                                <button
                                  className="btn btn-sm btn-icon"
                                  onClick={async () => {
                                    const nextCustom = (settings.fish_custom_voices || []).filter(
                                      (c) => c.google_voice_id !== v.google_voice_id
                                    );
                                    const nextSettings: AppSettings = { ...settings, fish_custom_voices: nextCustom };
                                    setSettings(nextSettings);
                                    await invoke("update_settings", { settings: nextSettings }).catch(() => {});
                                    await loadFishVoices();
                                  }}
                                >
                                  <Trash2 size={12} />
                                </button>
                              )}
                            </div>
                          </div>
                        );
                      })}
                      {fishCategory === "cloned" &&
                        fishClonedRemote
                          .filter((cv) => !fishDisplayed.some((v) => v.google_voice_id === cv.id))
                          .map((cv) => {
                            const isFav = favFishIds.includes(cv.id);
                            return (
                              <div key={cv.id} className="voice-item-card">
                                <div className="voice-item-info">
                                  <span className="voice-gender-badge custom">★</span>
                                  <div style={{ minWidth: 0 }}>
                                    <div className="voice-item-top">
                                      <strong>{cv.title}</strong>
                                      <span className="voice-lang-badge fish">Cloned</span>
                                    </div>
                                    <div className="voice-item-desc">{cv.description || cv.id}</div>
                                  </div>
                                </div>
                                <div className="voice-item-actions">
                                  <button
                                    className="btn btn-sm"
                                    onClick={() => void handleAuditionVoice(cv.id, "fish")}
                                  >
                                    <Play size={11} /> {t("voices.audition")}
                                  </button>
                                  <button
                                    className={`btn btn-sm btn-icon ${isFav ? "btn-active" : ""}`}
                                    title={t("voices.favTooltip")}
                                    onClick={async () => {
                                      await ensureFishVoiceSaved(cv.id, cv.title, cv.languages[0] || "multi");
                                      await toggleFavVoice("fish", cv.id);
                                    }}
                                  >
                                    <Star size={12} fill={isFav ? "currentColor" : "none"} />
                                  </button>
                                  <div
                                    onClick={() => {
                                      void ensureFishVoiceSaved(cv.id, cv.title, cv.languages[0] || "multi");
                                    }}
                                  >
                                    {renderApplyControl("fish", cv.id, cv.title)}
                                  </div>
                                </div>
                              </div>
                            );
                          })}
                    </div>
                  )}
                </div>
              )}

              {voiceProvider === "elevenlabs" && (
                <div style={{ display: "flex", flexDirection: "column", gap: 10, minWidth: 0 }}>
                  <input
                    className="text-input"
                    value={auditionText}
                    onChange={(e) => {
                      setAuditionText(e.target.value);
                      setAuditionEdited(e.target.value.trim().length > 0);
                    }}
                    placeholder={presets.auditionSample}
                  />
                  <div className="voice-filter-row">
                    <div className="voice-filter-chips">
                      {(
                        [
                          ["all", t("voice.elAll")],
                          ["preset_female", t("voice.elFemale")],
                          ["preset_male", t("voice.elMale")],
                          ["fav", `★ ${t("voices.filterFav")} (${favElevenlabsIds.length}/8)`],
                          ["my_voices", t("voice.elMine")],
                          ["shared", t("voice.elShared")],
                        ] as const
                      ).map(([cat, label]) => (
                        <button
                          key={cat}
                          className={`tag-chip ${elCategory === cat ? "btn-active" : ""}`}
                          onClick={() => {
                            setElCategory(cat);
                            if (cat === "my_voices" && (settings.elevenlabs_api_key || "").trim()) {
                              void fetchElMyVoices();
                            } else if (
                              cat === "shared" &&
                              (settings.elevenlabs_api_key || "").trim() &&
                              elSharedVoices.length === 0
                            ) {
                              void fetchElSharedVoices();
                            }
                          }}
                        >
                          {label}
                        </button>
                      ))}
                    </div>
                  </div>

                  {/* Manual Voice ID adder */}
                  <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
                    <input
                      className="text-input"
                      style={{ flex: "0 0 155px", fontSize: 12 }}
                      value={newElVoiceName}
                      onChange={(e) => setNewElVoiceName(e.target.value)}
                      placeholder={t("voice.elName")}
                    />
                    <input
                      className="text-input"
                      style={{ flex: 1, fontSize: 12 }}
                      value={newElVoiceId}
                      onChange={(e) => setNewElVoiceId(e.target.value)}
                      placeholder={t("voice.elId")}
                    />
                    <button
                      className="btn btn-sm btn-primary"
                      disabled={!newElVoiceId.trim()}
                      onClick={async () => {
                        const vid = newElVoiceId.trim();
                        if (!vid) return;
                        const label = newElVoiceName.trim() || vid.slice(0, 12);
                        const existing = settings.elevenlabs_custom_voices || [];
                        if (existing.some((x) => x.google_voice_id === vid)) {
                          showToast(t("voice.elDuplicate"));
                          return;
                        }
                        const customProfile: VoiceProfile = {
                          id: `el_custom_${vid}`,
                          display_name: label,
                          kind: "replicated",
                          google_voice_id: vid,
                          language_code: "multilingual",
                        };
                        const nextSettings: AppSettings = {
                          ...settings,
                          elevenlabs_custom_voices: [customProfile, ...existing],
                        };
                        setSettings(nextSettings);
                        await invoke("update_settings", { settings: nextSettings }).catch(() => {});
                        setNewElVoiceId("");
                        setNewElVoiceName("");
                        showToast(t("voice.elAdded", { name: label }));
                      }}
                    >
                      {t("voice.elAdd")}
                    </button>
                  </div>

                  {elCategory === "shared" && (
                    <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
                      <input
                        className="text-input"
                        style={{ flex: 1, fontSize: 12 }}
                        value={elSearchQuery}
                        onChange={(e) => setElSearchQuery(e.target.value)}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") void fetchElSharedVoices(elSearchQuery);
                        }}
                        placeholder={t("voice.elSearch")}
                      />
                      <button
                        className="btn btn-sm btn-primary"
                        disabled={elLoading || !(settings.elevenlabs_api_key || "").trim()}
                        onClick={() => void fetchElSharedVoices(elSearchQuery)}
                      >
                        {elLoading ? t("voice.searching") : t("common.search")}
                      </button>
                    </div>
                  )}

                  {(elCategory === "my_voices" || elCategory === "shared") &&
                  !(settings.elevenlabs_api_key || "").trim() ? (
                    <div className="inspector-card" style={{ padding: 24, alignItems: "center", textAlign: "center" }}>
                      <div style={{ fontWeight: 700, marginBottom: 4 }}>{t("voice.elKeyRequired")}</div>
                      <div style={{ fontSize: 12, color: "var(--text-secondary)", marginBottom: 10 }}>
                        {t("voice.elKeyHint")}
                      </div>
                      <button
                        className="btn btn-sm btn-primary"
                        onClick={() => {
                          setSettingsTab("ai");
                          setActiveModal("settings");
                        }}
                      >
                        {t("voice.keySettings")}
                      </button>
                    </div>
                  ) : elCategory === "my_voices" || elCategory === "shared" ? (
                    <div className="voice-card-list">
                      {elLoading && (
                        <div style={{ padding: 18, textAlign: "center", fontSize: 12, color: "var(--text-muted)" }}>
                          {t("voice.elLoading")}
                        </div>
                      )}
                      {!elLoading &&
                        (elCategory === "my_voices" ? elMyVoices : elSharedVoices).map((ev) => {
                          const isFav = favElevenlabsIds.includes(ev.voice_id);
                          const gClass = ev.gender === "female" ? "female" : ev.gender === "male" ? "male" : "custom";
                          const gSym = ev.gender === "female" ? "♀" : ev.gender === "male" ? "♂" : "★";
                          return (
                            <div key={ev.voice_id} className="voice-item-card">
                              <div className="voice-item-info">
                                <span className={`voice-gender-badge ${gClass}`}>{gSym}</span>
                                <div style={{ minWidth: 0 }}>
                                  <div className="voice-item-top">
                                    <strong>{ev.name}</strong>
                                    <span className="voice-lang-badge elevenlabs">
                                      {ev.category || "EL"}
                                    </span>
                                  </div>
                                  <div className="voice-item-desc">
                                    {ev.description || `${ev.accent || ev.language} · ${ev.voice_id.slice(0, 10)}`}
                                  </div>
                                </div>
                              </div>
                              <div className="voice-item-actions">
                                <button
                                  className="btn btn-sm"
                                  onClick={() => void handleAuditionVoice(ev.voice_id, "elevenlabs")}
                                >
                                  <Play size={11} /> {t("voices.audition")}
                                </button>
                                <button
                                  className={`btn btn-sm btn-icon ${isFav ? "btn-active" : ""}`}
                                  title={t("voices.favTooltip")}
                                  onClick={() => {
                                    const existing = settings.elevenlabs_custom_voices || [];
                                    if (
                                      !existing.some((x) => x.google_voice_id === ev.voice_id) &&
                                      !elevenlabsVoices.some((x) => x.google_voice_id === ev.voice_id)
                                    ) {
                                      const cp: VoiceProfile = {
                                        id: `el_custom_${ev.voice_id}`,
                                        display_name: ev.name,
                                        kind: "replicated",
                                        google_voice_id: ev.voice_id,
                                        language_code: ev.language || "multilingual",
                                      };
                                      const ns = { ...settings, elevenlabs_custom_voices: [cp, ...existing] };
                                      setSettings(ns);
                                      void invoke("update_settings", { settings: ns }).catch(() => {});
                                    }
                                    void toggleFavVoice("elevenlabs", ev.voice_id);
                                  }}
                                >
                                  <Star size={12} fill={isFav ? "currentColor" : "none"} />
                                </button>
                                {renderApplyControl("elevenlabs", ev.voice_id, ev.name)}
                              </div>
                            </div>
                          );
                        })}
                    </div>
                  ) : (
                    <div className="voice-card-list">
                      {elevenlabsVoices
                        .filter((v) => {
                          const meta = getVoiceMeta(v.google_voice_id, v.display_name, "elevenlabs", locale);
                          if (elCategory === "preset_female") return meta.gender === "female";
                          if (elCategory === "preset_male") return meta.gender === "male";
                          if (elCategory === "fav") return favElevenlabsIds.includes(v.google_voice_id);
                          return true;
                        })
                        .map((v) => {
                          const meta = getVoiceMeta(v.google_voice_id, v.display_name, "elevenlabs", locale);
                          const isFav = favElevenlabsIds.includes(v.google_voice_id);
                          const isCustomSaved = v.kind === "replicated";
                          return (
                            <div key={v.id} className="voice-item-card">
                              <div className="voice-item-info">
                                <span className={`voice-gender-badge ${meta.gender}`}>{meta.genderSymbol}</span>
                                <div style={{ minWidth: 0 }}>
                                  <div className="voice-item-top">
                                    <strong>{meta.name}</strong>
                                    <span className="voice-lang-badge elevenlabs">{meta.langTag}</span>
                                  </div>
                                  <div className="voice-item-desc">{meta.desc}</div>
                                </div>
                              </div>
                              <div className="voice-item-actions">
                                <button
                                  className="btn btn-sm"
                                  onClick={() => void handleAuditionVoice(v.google_voice_id, "elevenlabs")}
                                >
                                  <Play size={11} /> {t("voices.audition")}
                                </button>
                                <button
                                  className={`btn btn-sm btn-icon ${isFav ? "btn-active" : ""}`}
                                  title={t("voices.favTooltip")}
                                  onClick={() => void toggleFavVoice("elevenlabs", v.google_voice_id)}
                                >
                                  <Star size={12} fill={isFav ? "currentColor" : "none"} />
                                </button>
                                {isCustomSaved && (
                                  <button
                                    className="btn btn-sm btn-icon"
                                    title={t("voice.removeId")}
                                    onClick={async () => {
                                      const nextCustom = (settings.elevenlabs_custom_voices || []).filter(
                                        (x) => x.google_voice_id !== v.google_voice_id
                                      );
                                      const ns = { ...settings, elevenlabs_custom_voices: nextCustom };
                                      setSettings(ns);
                                      await invoke("update_settings", { settings: ns }).catch(() => {});
                                    }}
                                  >
                                    <Trash2 size={12} />
                                  </button>
                                )}
                                {renderApplyControl("elevenlabs", v.google_voice_id, meta.name)}
                              </div>
                            </div>
                          );
                        })}
                    </div>
                  )}
                </div>
              )}

              {(voiceProvider === "add-engine" || voiceProvider.startsWith("custom:")) && (
                <CustomEngineStudio
                  key={voiceProvider}
                  engine={(settings.custom_engines || []).find(
                    (engine) => `custom:${engine.id}` === voiceProvider
                  )}
                  tracks={speakerTracks}
                  auditionText={auditionText}
                  auditionPlaceholder={presets.auditionSample}
                  onAuditionTextChange={(text) => {
                    setAuditionText(text);
                    setAuditionEdited(text.trim().length > 0);
                  }}
                  onSave={async (engine) => {
                    const prev = settings.custom_engines || [];
                    const exists = prev.some((item) => item.id === engine.id);
                    const custom_engines = exists
                      ? prev.map((item) => (item.id === engine.id ? engine : item))
                      : [...prev, engine];
                    const next = { ...settings, custom_engines };
                    const saved = await invoke<AppSettings>("update_settings", { settings: next });
                    setSettings(saved);
                    setVoiceProvider(`custom:${engine.id}`);
                  }}
                  onDelete={async (id) => {
                    const next = {
                      ...settings,
                      custom_engines: (settings.custom_engines || []).filter((item) => item.id !== id),
                    };
                    const saved = await invoke<AppSettings>("update_settings", { settings: next });
                    setSettings(saved);
                    setVoiceProvider("add-engine");
                  }}
                  onAudition={(id, provider) => void handleAuditionVoice(id, provider)}
                  onApply={(engine, voice, targetId) => {
                    if (!project) return;
                    const provider = `custom:${engine.id}` as const;
                    const tracks: Track[] =
                      targetId === "__NEW__"
                        ? [
                            ...project.tracks,
                            {
                              id: crypto.randomUUID(),
                              name: voice.name,
                              kind: "speaker",
                              tts_provider: provider,
                              custom_voice_id: voice.id,
                              color: "#8B5CF6",
                              volume: 1,
                              muted: false,
                              solo: false,
                            },
                          ]
                        : project.tracks.map((tr) =>
                            tr.id === targetId
                              ? { ...tr, tts_provider: provider, custom_voice_id: voice.id }
                              : tr
                          );
                    void commitProject({ ...project, tracks }, targetId === "__NEW__");
                    showToast(t("engines.applied"));
                    if (voiceTargetTrackId) {
                      setVoiceTargetTrackId(null);
                      setActiveModal(null);
                    }
                  }}
                />
              )}

            </div>
          </div>
        </div>
      </div>
    );
  };

  const handleCheckUpdates = async () => {
    setCheckingUpdate(true);
    try {
      const res = await invoke<UpdateCheckResult>("check_for_updates");
      setUpdateResult(res);
      showToast(res.status_message);
    } catch (e) {
      showToast(t("update.failed", { error: String(e) }));
    } finally {
      setCheckingUpdate(false);
    }
  };

  const copyText = async (text: string, label: string) => {
    try {
      await navigator.clipboard.writeText(text);
      showToast(t("settings.copySuccess", { label }));
    } catch {
      showToast(t("settings.copyFailed"));
    }
  };

  const mcpServerUrl = `http://127.0.0.1:${settings.mcp_port || 17920}`;

  const mcpConfigJson = useMemo(() => {
    return JSON.stringify(
      {
        mcpServers: {
          heliovox: {
            command: mcpBinaryPath,
            env: {
              HELIOVOX_URL: mcpServerUrl,
              ...(settings.mcp_api_token?.trim()
                ? { HELIOVOX_TOKEN: settings.mcp_api_token.trim() }
                : {}),
            },
          },
        },
      },
      null,
      2
    );
  }, [mcpBinaryPath, mcpServerUrl, settings.mcp_api_token]);

  const universalAiPrompt = useMemo(
    () => presets.buildUniversalAiPrompt(mcpServerUrl),
    [presets, mcpServerUrl]
  );


  const openTranslateModal = (source: { projectDir: string | null; name: string }) => {
    const defaultCode = locale === "en" ? "ja-JP" : "en-US";
    const langObj = TTS_TRANSLATE_LANGUAGES.find((l) => l.code === defaultCode) || TTS_TRANSLATE_LANGUAGES[0];
    setTranslateSource(source);
    setTranslateTargetCode(langObj.code);
    setTranslateNewName(`${source.name} [${langObj.tag}]`);
    setTranslateKeepBgm(true);
    setTranslateAutoTts(false);
    setActiveModal("translate");
  };

  const handleConfirmTranslate = async () => {
    if (!translateSource || translating) return;
    const langObj =
      TTS_TRANSLATE_LANGUAGES.find((l) => l.code === translateTargetCode) || TTS_TRANSLATE_LANGUAGES[0];
    setTranslating(true);
    setBusyMsg(
      translateAutoTts
        ? t("translate.busyWithTts", { lang: langObj.label })
        : t("translate.busy", { lang: langObj.label })
    );
    try {
      if (!translateSource.projectDir) {
        await flushProjectSave();
      }
      const created = await invoke<Project>("translate_project", {
        projectDir: translateSource.projectDir,
        targetLanguageCode: langObj.code,
        targetLanguageName: langObj.englishName,
        newName: translateNewName.trim() || null,
        keepBgmSfx: translateKeepBgm,
        autoGenerateTts: translateAutoTts,
      });
      await refreshProjects();
      setActiveModal(null);
      enterProject(created);
      showToast(t("translate.done", { name: created.name }));
    } catch (e) {
      showToast(String(e));
    } finally {
      setTranslating(false);
      setBusyMsg(null);
    }
  };

  const renderTranslateModal = () => {
    if (!translateSource) return null;
    return (
      <div className="modal-backdrop" onClick={() => !translating && setActiveModal(null)}>
        <div className="glass-strong modal-box" style={{ maxWidth: 480 }} onClick={(e) => e.stopPropagation()}>
          <div className="modal-header">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 7 }}>
              <Globe size={16} color="var(--accent)" />
              {t("translate.title")}
            </span>
            <button className="btn btn-icon" disabled={translating} onClick={() => setActiveModal(null)}>
              <X size={14} />
            </button>
          </div>

          <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
            <div style={{ fontSize: 12.5, color: "var(--text-secondary)", lineHeight: 1.55 }}>
              {t("translate.desc", { name: translateSource.name })}
            </div>

            <div className="slider-row">
              <span>{t("translate.targetLang")}</span>
              <select
                className="select-input"
                value={translateTargetCode}
                disabled={translating}
                onChange={(e) => {
                  const nextCode = e.target.value;
                  const prevObj = TTS_TRANSLATE_LANGUAGES.find((l) => l.code === translateTargetCode);
                  const nextObj = TTS_TRANSLATE_LANGUAGES.find((l) => l.code === nextCode);
                  setTranslateTargetCode(nextCode);
                  if (nextObj) {
                    const base = prevObj
                      ? translateNewName.replace(new RegExp(`\\s*\\[${prevObj.tag}\\]$`), "")
                      : translateSource.name;
                    setTranslateNewName(`${base} [${nextObj.tag}]`);
                  }
                }}
              >
                {TTS_TRANSLATE_LANGUAGES.map((lang) => (
                  <option key={lang.code} value={lang.code}>
                    {lang.label} — {lang.code}
                  </option>
                ))}
              </select>
            </div>

            <div className="slider-row">
              <span>{t("translate.newProjectName")}</span>
              <input
                className="text-input"
                disabled={translating}
                value={translateNewName}
                onChange={(e) => setTranslateNewName(e.target.value)}
              />
            </div>

            <label
              style={{
                display: "flex",
                alignItems: "center",
                gap: 8,
                fontSize: 12.5,
                color: "var(--text-primary)",
                userSelect: "none",
              }}
            >
              <input
                type="checkbox"
                checked={translateKeepBgm}
                disabled={translating}
                onChange={(e) => setTranslateKeepBgm(e.target.checked)}
              />
              {t("translate.keepBgm")}
            </label>

            <label
              style={{
                display: "flex",
                alignItems: "center",
                gap: 8,
                fontSize: 12.5,
                color: "var(--text-primary)",
                userSelect: "none",
              }}
            >
              <input
                type="checkbox"
                checked={translateAutoTts}
                disabled={translating}
                onChange={(e) => setTranslateAutoTts(e.target.checked)}
              />
              {t("translate.autoTts")}
            </label>

            <div style={{ fontSize: 11.5, color: "var(--text-muted)", lineHeight: 1.5 }}>
              {t("translate.note")}
            </div>

            <div style={{ display: "flex", justifyContent: "flex-end", gap: 8, marginTop: 4 }}>
              <button className="btn" disabled={translating} onClick={() => setActiveModal(null)}>
                {t("common.cancel")}
              </button>
              <button
                className="btn btn-primary"
                disabled={translating}
                onClick={() => void handleConfirmTranslate()}
              >
                <Globe size={13} />
                {translating ? t("translate.running") : t("translate.confirm")}
              </button>
            </div>
          </div>
        </div>
      </div>
    );
  };

  // Rich Custom About & Software Update Modal
  const renderAboutModal = () => (
    <AboutModal
      t={t}
      version={__APP_VERSION__}
      checkingUpdate={checkingUpdate}
      updateResult={updateResult}
      onCheckUpdates={() => void handleCheckUpdates()}
      onOpenExternal={(url) => void invoke("open_external_url", { url })}
      onClose={() => setActiveModal(null)}
    />
  );

  // Non-intrusive floating update notification banner (shown on Hub & Studio when a newer GitHub Release is detected)
  const renderUpdateBanner = () => {
    if (
      !updateResult?.update_available ||
      updateBannerDismissed ||
      activeModal === "about" ||
      activeModal === "settings"
    ) {
      return null;
    }
    const previewNotes = (updateResult.release_notes || "")
      .replace(/^#+\s*/gm, "")
      .replace(/\*\*/g, "")
      .trim();
    return (
      <div
        className="glass-strong"
        role="status"
        style={{
          position: "fixed",
          right: 18,
          bottom: 18,
          zIndex: 85,
          width: 336,
          maxWidth: "calc(100vw - 36px)",
          padding: "14px 16px",
          borderRadius: 14,
          border: "1px solid rgba(245, 158, 11, 0.35)",
          boxShadow: "0 12px 32px rgba(0, 0, 0, 0.18)",
          display: "flex",
          flexDirection: "column",
          gap: 8,
        }}
      >
        <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
          <div style={{ display: "flex", alignItems: "center", gap: 7, fontWeight: 800, fontSize: 13 }}>
            <Sparkles size={14} color="var(--accent)" />
            <span>{t("update.available", { version: updateResult.latest_version })}</span>
          </div>
          <button
            className="btn-icon"
            title={t("update.later")}
            onClick={() => setUpdateBannerDismissed(true)}
            style={{ width: 22, height: 22 }}
          >
            <X size={13} />
          </button>
        </div>
        {previewNotes && (
          <div
            style={{
              fontSize: 11.5,
              color: "var(--text-secondary)",
              lineHeight: 1.5,
              display: "-webkit-box",
              WebkitLineClamp: 2,
              WebkitBoxOrient: "vertical",
              overflow: "hidden",
            }}
          >
            {previewNotes}
          </div>
        )}
        <div style={{ display: "flex", flexWrap: "wrap", alignItems: "center", gap: 6, marginTop: 2 }}>
          {updateResult.download_url && (
            <button
              className="btn btn-sm btn-primary"
              onClick={() => void invoke("open_external_url", { url: updateResult.download_url })}
            >
              <ExternalLink size={12} /> {t("update.download")}
            </button>
          )}
          <button
            className="btn btn-sm"
            onClick={() => setActiveModal("about")}
          >
            {t("update.details")}
          </button>
          <button
            className="btn btn-sm"
            style={{ marginLeft: "auto", color: "var(--text-muted)" }}
            onClick={() => {
              try {
                window.localStorage.setItem("heliovox_skipped_update_version", updateResult.latest_version);
              } catch {
                // ignore storage errors
              }
              setUpdateBannerDismissed(true);
            }}
          >
            {t("update.skip")}
          </button>
        </div>
      </div>
    );
  };

  // Full 4-Tab macOS Preferences Center (General | AI & APIs | MCP & Agents | Updates)
  const renderSettingsModal = () => (
    <div className="modal-backdrop" onClick={() => setActiveModal(null)}>
      <div className="glass-strong modal-box modal-wide i18n-settings" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <span>{t("settings.title")}</span>
          <button className="btn btn-icon" onClick={() => setActiveModal(null)}>
            <X size={14} />
          </button>
        </div>

        <div className="voice-studio-grid">
          <nav className="provider-sidebar">
            <div style={{ fontSize: 11, fontWeight: 700, color: "var(--text-muted)", padding: "2px 6px" }}>
              PREFERENCES
            </div>
            <button
              className={`provider-item ${settingsTab === "general" ? "active" : ""}`}
              onClick={() => setSettingsTab("general")}
            >
              <span>{t("settings.tabGeneral")}</span>
            </button>
            <button
              className={`provider-item ${settingsTab === "ai" ? "active" : ""}`}
              onClick={() => setSettingsTab("ai")}
            >
              <span>{t("settings.tabTtsApi")}</span>
            </button>
            <button
              className={`provider-item ${settingsTab === "audio_api" ? "active" : ""}`}
              onClick={() => setSettingsTab("audio_api")}
            >
              <span>{t("settings.tabAudioApi")}</span>
            </button>
            <button
              className={`provider-item ${settingsTab === "mcp" ? "active" : ""}`}
              onClick={() => setSettingsTab("mcp")}
            >
              <span>{t("settings.tabMcp")}</span>
              <span className={`meta-pill ${settings.mcp_enabled ? "accent" : ""}`}>
                {settings.mcp_enabled ? t("settings.mcpRunning") : t("settings.mcpStopped")}
              </span>
            </button>
            <button
              className={`provider-item ${settingsTab === "updates" ? "active" : ""}`}
              onClick={() => setSettingsTab("updates")}
            >
              <span>{t("settings.tabUpdates")}</span>
            </button>
          </nav>

          <div style={{ display: "flex", flexDirection: "column", gap: 12, minWidth: 0 }}>
            {settingsTab === "general" && (
              <>
                <div className="slider-row">
                  <span>{t("settings.language")}</span>
                  <select
                    className="select-input"
                    value={settings.locale || "zh-TW"}
                    onChange={(e) => void changeLocale(e.target.value as LocaleCode)}
                  >
                    {SUPPORTED_LOCALES.map((loc) => (
                      <option key={loc.code} value={loc.code}>
                        {loc.label}
                      </option>
                    ))}
                  </select>
                </div>
                <div className="slider-row">
                  <span>{t("settings.themeLabel")}</span>
                  <div className="segmented-control">
                    <button
                      className={`seg-btn ${settings.theme === "light" ? "active" : ""}`}
                      onClick={() => {
                        const next: AppSettings = { ...settings, theme: "light" };
                        setSettings(next);
                        document.documentElement.setAttribute("data-theme", "light");
                      }}
                    >
                      {t("settings.themeLight")}
                    </button>
                    <button
                      className={`seg-btn ${settings.theme === "dark" ? "active" : ""}`}
                      onClick={() => {
                        const next: AppSettings = { ...settings, theme: "dark" };
                        setSettings(next);
                        document.documentElement.setAttribute("data-theme", "dark");
                      }}
                    >
                      {t("settings.themeDark")}
                    </button>
                  </div>
                </div>
                <div className="slider-row">
                  <span>{t("settings.defaultGap")}</span>
                  <input
                    type="number"
                    step={0.05}
                    min={-0.3}
                    max={3}
                    className="text-input"
                    value={settings.default_gap_sec}
                    onChange={(e) =>
                      setSettings({ ...settings, default_gap_sec: parseFloat(e.target.value) || 0.25 })
                    }
                  />
                </div>
                <div className="inspector-card" style={{ fontSize: 12, color: "var(--text-secondary)", lineHeight: 1.65 }}>
                  <div>
                    {t("settings.autosaveInfo")}
                  </div>
                </div>
              </>
            )}

            {settingsTab === "ai" && (
              <>
                <div className="slider-row">
                  <span>{t("engine.activeLabel")}</span>
                  <select
                    className="select-input"
                    value={activeTtsProvider}
                    onChange={(e) =>
                      setSettings({ ...settings, tts_provider: e.target.value as "gemini" | "seed" | "fish" })
                    }
                  >
                    <option value="gemini">Google Gemini 3.8 Flash TTS</option>
                    <option value="seed">ByteDance Seed TTS 3.0 (BytePlus / Volcengine)</option>
                    <option value="fish">Fish Audio S3 Pro (Free / Paid API)</option>
                    <option value="elevenlabs">ElevenLabs (Eleven v3 / Multilingual v2 / Flash v2.5)</option>
                  </select>
                </div>
                <div className="slider-row">
                  <span>{t("settings.geminiKey")}</span>
                  <div style={{ display: "flex", gap: 6 }}>
                    <input
                      type={showApiKey ? "text" : "password"}
                      className="text-input"
                      value={settings.api_key}
                      onChange={(e) => setSettings({ ...settings, api_key: e.target.value })}
                    />
                    <button className="btn btn-sm" onClick={() => setShowApiKey((v) => !v)}>
                      {showApiKey ? t("common.hide") : t("common.show")}
                    </button>
                    <button
                      className="btn btn-sm"
                      onClick={async () => {
                        setBusyMsg(t("settings.testing", { name: "Gemini API" }));
                        try {
                          const msg = await invoke<string>("test_api_connection", {
                            apiKey: settings.api_key,
                          });
                          showToast(msg);
                        } catch (e) {
                          showToast(String(e));
                        } finally {
                          setBusyMsg(null);
                        }
                      }}
                    >
                      {t("settings.test")}
                    </button>
                  </div>
                </div>
                <div className="slider-row">
                  <span>{t("settings.googleModel")}</span>
                  <select
                    className="select-input"
                    value={settings.tts_model}
                    onChange={(e) => setSettings({ ...settings, tts_model: e.target.value })}
                  >
                    <option value="gemini-3.8-flash-tts">gemini-3.8-flash-tts ({t("settings.standard")})</option>
                    <option value="gemini-3.8-flash-lite-tts">gemini-3.8-flash-lite-tts ({t("settings.lite")})</option>
                  </select>
                </div>

                <div
                  className="inspector-card"
                  style={{
                    gap: 8,
                    borderColor: "rgba(16, 185, 129, 0.35)",
                    background: "rgba(16, 185, 129, 0.05)",
                  }}
                >
                  <div style={{ display: "flex", flexWrap: "wrap", gap: 8, justifyContent: "space-between", alignItems: "center" }}>
                    <strong style={{ fontSize: 12.5, color: "#059669" }}>
                      {t("settings.seedTitle")}
                    </strong>
                    <select
                      className="select-input"
                      style={{ width: 170, padding: "3px 7px", fontSize: 11.5 }}
                      value={settings.seed_region || "byteplus"}
                      onChange={(e) =>
                        setSettings({ ...settings, seed_region: e.target.value as "byteplus" | "volcengine" })
                      }
                    >
                      <option value="byteplus">BytePlus ({t("settings.international")})</option>
                      <option value="volcengine">Volcengine ({t("settings.china")})</option>
                    </select>
                  </div>
                  <div className="slider-row">
                    <span>Seed TTS 3.0 API Key（X-Api-Key / Access Key）</span>
                    <div style={{ display: "flex", gap: 6 }}>
                      <input
                        type={showSeedKey ? "text" : "password"}
                        className="text-input"
                        value={settings.seed_api_key || ""}
                        onChange={(e) => setSettings({ ...settings, seed_api_key: e.target.value })}
                        placeholder={t("settings.seedPlaceholder")}
                      />
                      <button className="btn btn-sm" onClick={() => setShowSeedKey((v) => !v)}>
                        {showSeedKey ? t("common.hide") : t("common.show")}
                      </button>
                      <button
                        className="btn btn-sm"
                        onClick={async () => {
                          setBusyMsg(t("settings.testing", { name: "Seed TTS 3.0" }));
                          try {
                            const msg = await invoke<string>("test_seed_connection", {
                              apiKey: settings.seed_api_key || "",
                              appId: settings.seed_app_id || "",
                              region: settings.seed_region || "byteplus",
                              resourceId: settings.seed_resource_id || "seed-tts-3.0",
                            });
                            showToast(msg);
                          } catch (e) {
                            showToast(String(e));
                          } finally {
                            setBusyMsg(null);
                          }
                        }}
                      >
                        {t("settings.test")}
                      </button>
                    </div>
                  </div>
                  <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8 }}>
                    <div className="slider-row">
                      <span>{t("settings.resource")}</span>
                      <input
                        className="text-input"
                        value={settings.seed_resource_id || "seed-tts-3.0"}
                        onChange={(e) => setSettings({ ...settings, seed_resource_id: e.target.value })}
                      />
                    </div>
                    <div className="slider-row">
                      <span>{t("settings.appId")}</span>
                      <input
                        className="text-input"
                        value={settings.seed_app_id || ""}
                        onChange={(e) => setSettings({ ...settings, seed_app_id: e.target.value })}
                        placeholder={t("settings.appIdHint")}
                      />
                    </div>
                  </div>
                </div>

                <div
                  className="inspector-card"
                  style={{
                    gap: 8,
                    borderColor: "rgba(2, 132, 199, 0.35)",
                    background: "rgba(2, 132, 199, 0.05)",
                  }}
                >
                  <div style={{ display: "flex", flexWrap: "wrap", gap: 8, justifyContent: "space-between", alignItems: "center" }}>
                    <strong style={{ fontSize: 12.5, color: "#0284c7" }}>
                      {t("settings.fishTitle")}
                    </strong>
                    <select
                      className="select-input"
                      style={{ width: 195, padding: "3px 7px", fontSize: 11.5 }}
                      value={settings.fish_model || "s3-pro-free"}
                      onChange={(e) => setSettings({ ...settings, fish_model: e.target.value })}
                    >
                      <option value="s3-pro-free">s3-pro-free ({t("settings.fishFree")})</option>
                      <option value="s3-pro">s3-pro ({t("settings.fishPaid")})</option>
                      <option value="drama-3">drama-3 ({t("settings.fishDrama")})</option>
                    </select>
                  </div>
                  <div className="slider-row">
                    <span>Fish Audio API Key（Bearer Token · fish.audio）</span>
                    <div style={{ display: "flex", gap: 6 }}>
                      <input
                        type={showFishKey ? "text" : "password"}
                        className="text-input"
                        value={settings.fish_api_key || ""}
                        onChange={(e) => setSettings({ ...settings, fish_api_key: e.target.value })}
                        placeholder={t("settings.pasteKey", { name: "Fish Audio" })}
                      />
                      <button className="btn btn-sm" onClick={() => setShowFishKey((v) => !v)}>
                        {showFishKey ? t("common.hide") : t("common.show")}
                      </button>
                      <button
                        className="btn btn-sm"
                        onClick={async () => {
                          setBusyMsg(t("settings.testing", { name: "Fish Audio" }));
                          try {
                            const msg = await invoke<string>("test_fish_connection", {
                              apiKey: settings.fish_api_key || "",
                              model: settings.fish_model || "s3-pro-free",
                            });
                            showToast(msg);
                          } catch (e) {
                            showToast(String(e));
                          } finally {
                            setBusyMsg(null);
                          }
                        }}
                      >
                        {t("settings.test")}
                      </button>
                    </div>
                  </div>
                </div>

                <div
                  className="inspector-card"
                  style={{
                    gap: 8,
                    borderColor: "rgba(124, 58, 237, 0.35)",
                    background: "rgba(124, 58, 237, 0.05)",
                  }}
                >
                  <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
                    <strong style={{ fontSize: 12.5, color: "#7c3aed", whiteSpace: "nowrap" }}>
                      ElevenLabs TTS
                    </strong>
                    <select
                      className="select-input"
                      style={{ width: 225, padding: "3px 7px", fontSize: 11.5 }}
                      value={settings.elevenlabs_model || "eleven_v3"}
                      onChange={(e) => setSettings({ ...settings, elevenlabs_model: e.target.value })}
                    >
                      <option value="eleven_v4">eleven_v4 ({t("settings.flagship")})</option>
                      <option value="eleven_v4_turbo">eleven_v4_turbo ({t("settings.lowLatency")})</option>
                      <option value="eleven_v3">eleven_v3 ({t("settings.tags")})</option>
                      <option value="eleven_multilingual_v2">eleven_multilingual_v2 ({t("settings.longForm")})</option>
                      <option value="eleven_flash_v2_5">eleven_flash_v2_5 ({t("settings.fast")})</option>
                      <option value="eleven_turbo_v2_5">eleven_turbo_v2_5 ({t("settings.balanced")})</option>
                    </select>
                  </div>
                  <div className="slider-row">
                    <span>ElevenLabs API Key（xi-api-key · elevenlabs.io）</span>
                    <div style={{ display: "flex", gap: 6 }}>
                      <input
                        type={showElKey ? "text" : "password"}
                        className="text-input"
                        value={settings.elevenlabs_api_key || ""}
                        onChange={(e) => setSettings({ ...settings, elevenlabs_api_key: e.target.value })}
                        placeholder={t("settings.pasteKey", { name: "ElevenLabs" })}
                      />
                      <button className="btn btn-sm" onClick={() => setShowElKey((v) => !v)}>
                        {showElKey ? t("common.hide") : t("common.show")}
                      </button>
                      <button
                        className="btn btn-sm"
                        onClick={async () => {
                          setBusyMsg(t("settings.testing", { name: "ElevenLabs" }));
                          try {
                            const msg = await invoke<string>("test_elevenlabs_connection", {
                              apiKey: settings.elevenlabs_api_key || "",
                            });
                            showToast(msg);
                          } catch (e) {
                            showToast(String(e));
                          } finally {
                            setBusyMsg(null);
                          }
                        }}
                      >
                        {t("settings.test")}
                      </button>
                    </div>
                  </div>
                </div>
              </>
            )}

            {settingsTab === "audio_api" && (
              <>
                <div className="inspector-card" style={{ gap: 8 }}>
                  <div style={{ display: "flex", flexWrap: "wrap", gap: 8, justifyContent: "space-between", alignItems: "center" }}>
                    <strong style={{ fontSize: 12.5 }}>{t("settings.freesoundTitle")}</strong>
                    <span className="meta-pill">
                      {(settings.freesound_api_key || "").trim() ? t("settings.configured") : t("settings.notConfigured")}
                    </span>
                  </div>
                  <div className="slider-row">
                    <span>{t("settings.freesoundLabel")}</span>
                    <input
                      type="password"
                      className="text-input"
                      value={settings.freesound_api_key}
                      onChange={(e) => setSettings({ ...settings, freesound_api_key: e.target.value })}
                      placeholder={t("settings.freesoundHint")}
                    />
                  </div>
                </div>

                <div className="inspector-card" style={{ gap: 6 }}>
                  <div style={{ display: "flex", flexWrap: "wrap", gap: 8, justifyContent: "space-between", alignItems: "center" }}>
                    <strong style={{ fontSize: 12.5 }}>{t("settings.lyriaTitle")}</strong>
                    <span className={`meta-pill ${(settings.api_key || "").trim() ? "accent" : ""}`}>
                      {(settings.api_key || "").trim() ? t("settings.sharedGemini") : t("settings.noGemini")}
                    </span>
                  </div>
                  <div style={{ fontSize: 12, color: "var(--text-secondary)", lineHeight: 1.55 }}>
                    {t("settings.lyriaHint")}
                  </div>
                  {!(settings.api_key || "").trim() && (
                    <div>
                      <button className="btn btn-sm" onClick={() => setSettingsTab("ai")}>
                        {t("settings.setGemini")}
                      </button>
                    </div>
                  )}
                </div>

                <div className="inspector-card" style={{ gap: 6 }}>
                  <div style={{ display: "flex", flexWrap: "wrap", gap: 8, justifyContent: "space-between", alignItems: "center" }}>
                    <strong style={{ fontSize: 12.5, color: "#7c3aed" }}>{t("settings.musicTitle")}</strong>
                    <span className={`meta-pill ${(settings.elevenlabs_api_key || "").trim() ? "el-pill" : ""}`}>
                      {(settings.elevenlabs_api_key || "").trim() ? t("settings.sharedEl") : t("settings.noEl")}
                    </span>
                  </div>
                  <div style={{ fontSize: 12, color: "var(--text-secondary)", lineHeight: 1.55 }}>
                    {t("settings.musicHint")}
                  </div>
                  {!(settings.elevenlabs_api_key || "").trim() && (
                    <div>
                      <button className="btn btn-sm" onClick={() => setSettingsTab("ai")}>
                        {t("settings.setEl")}
                      </button>
                    </div>
                  )}
                </div>

                <div className="inspector-card" style={{ gap: 6 }}>
                  <strong style={{ fontSize: 12.5 }}>{t("settings.freeLibraries")}</strong>
                  <div style={{ fontSize: 12, color: "var(--text-secondary)", lineHeight: 1.6 }}>
                    {t("settings.freeLibrariesHint")}
                    <br />• {t("settings.builtin")}· 日本効果音ラボ · Mixkit · Unminus · Openverse / Internet Archive
                  </div>
                </div>
              </>
            )}

            {settingsTab === "mcp" && (
              <>
                <div className="switch-row">
                  <div>
                    <div style={{ fontWeight: 700, fontSize: 13 }}>{t("settings.mcpToggleTitle")}</div>
                    <div style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
                      {t("settings.mcpToggleDesc")}
                    </div>
                  </div>
                  <label style={{ display: "flex", alignItems: "center", gap: 6, fontWeight: 700, fontSize: 12.5, cursor: "pointer", whiteSpace: "nowrap", flexShrink: 0 }}>
                    <input
                      type="checkbox"
                      checked={settings.mcp_enabled ?? true}
                      onChange={(e) => setSettings({ ...settings, mcp_enabled: e.target.checked })}
                    />
                    {settings.mcp_enabled ? t("settings.mcpRunning") : t("settings.mcpStopped")}
                  </label>
                </div>

                <div style={{ display: "grid", gridTemplateColumns: "1fr 110px", gap: 8 }}>
                  <div className="slider-row">
                    <span>{t("settings.mcpUrl")}</span>
                    <div style={{ display: "flex", gap: 6 }}>
                      <input className="text-input" readOnly value={mcpServerUrl} />
                      <button className="btn btn-sm" onClick={() => void copyText(mcpServerUrl, "URL")}>
                        <Copy size={12} /> {t("settings.copy")}
                      </button>
                    </div>
                  </div>
                  <div className="slider-row">
                    <span>{t("settings.mcpPort")}</span>
                    <input
                      type="number"
                      className="text-input"
                      value={settings.mcp_port || 17920}
                      onChange={(e) =>
                        setSettings({ ...settings, mcp_port: parseInt(e.target.value, 10) || 17920 })
                      }
                    />
                  </div>
                </div>

                <div className="slider-row">
                  <span>{t("settings.mcpToken")}</span>
                  <div style={{ display: "flex", gap: 6 }}>
                    <input
                      type={showMcpToken ? "text" : "password"}
                      className="text-input"
                      value={settings.mcp_api_token || ""}
                      onChange={(e) => setSettings({ ...settings, mcp_api_token: e.target.value })}
                      placeholder="hvox_..."
                    />
                    <button className="btn btn-sm" onClick={() => setShowMcpToken((v) => !v)}>
                      {showMcpToken ? t("common.hide") : t("common.show")}
                    </button>
                    <button
                      className="btn btn-sm"
                      onClick={() => {
                        const rand = `hvox_${Math.random().toString(36).slice(2, 10)}${Math.random().toString(36).slice(2, 10)}`;
                        setSettings({ ...settings, mcp_api_token: rand });
                        setShowMcpToken(true);
                      }}
                    >
                      {t("settings.mcpGenToken")}
                    </button>
                  </div>
                </div>

                <div className="segmented-control">
                  <button
                    className={`seg-btn ${mcpSnippetTab === "json" ? "active" : ""}`}
                    onClick={() => setMcpSnippetTab("json")}
                  >
                    <Terminal size={11} style={{ verticalAlign: "-1px", marginRight: 4 }} />
                    {t("settings.mcpTabJson")}
                  </button>
                  <button
                    className={`seg-btn ${mcpSnippetTab === "prompt" ? "active" : ""}`}
                    onClick={() => setMcpSnippetTab("prompt")}
                  >
                    <Sparkles size={11} style={{ verticalAlign: "-1px", marginRight: 4 }} />
                    {t("settings.mcpTabPrompt")}
                  </button>
                </div>

                {mcpSnippetTab === "json" ? (
                  <>
                    <div className="code-box">{mcpConfigJson}</div>
                    <div style={{ display: "flex", flexWrap: "wrap", gap: 8, justifyContent: "space-between", alignItems: "center" }}>
                      <span style={{ fontSize: 11, color: "var(--text-muted)" }}>
                        {t("settings.mcpJsonHint")}
                      </span>
                      <button className="btn btn-sm" onClick={() => void copyText(mcpConfigJson, "JSON")}>
                        <Copy size={12} /> {t("settings.copyJson")}
                      </button>
                    </div>
                  </>
                ) : (
                  <>
                    <div className="code-box">{universalAiPrompt}</div>
                    <div style={{ display: "flex", flexWrap: "wrap", gap: 8, justifyContent: "space-between", alignItems: "center" }}>
                      <span style={{ fontSize: 11, color: "var(--text-muted)" }}>
                        {t("settings.mcpPromptHint")}
                      </span>
                      <button className="btn btn-sm" onClick={() => void copyText(universalAiPrompt, t("settings.mcpTabPrompt"))}>
                        <Copy size={12} /> {t("settings.copyPrompt")}
                      </button>
                    </div>
                  </>
                )}
              </>
            )}

            {settingsTab === "updates" && (
              <>
                <div className="inspector-card" style={{ gap: 8 }}>
                  <div style={{ display: "flex", flexWrap: "wrap", gap: 8, justifyContent: "space-between", alignItems: "center" }}>
                    <div>
                      <div style={{ fontWeight: 800, fontSize: 14 }}>HelioVox v{__APP_VERSION__}</div>
                      <div style={{ fontSize: 12, color: "var(--text-secondary)" }}>
                        {t("app.tagline")}
                      </div>
                    </div>
                    <button
                      className="btn btn-sm btn-primary"
                      disabled={checkingUpdate}
                      onClick={() => void handleCheckUpdates()}
                    >
                      <RefreshCw size={12} /> {checkingUpdate ? t("settings.checking") : t("settings.checkUpdate")}
                    </button>
                  </div>
                  {updateResult && (
                    <div style={{ fontSize: 12, color: "var(--text-secondary)", lineHeight: 1.55, marginTop: 4 }}>
                      <strong>{updateResult.status_message}</strong>
                      {updateResult.release_notes && (
                        <div style={{ fontSize: 11.5, color: "var(--text-muted)", marginTop: 4 }}>
                          {updateResult.release_notes}
                        </div>
                      )}
                      {updateResult.update_available && updateResult.download_url && (
                        <button
                          className="btn btn-sm btn-primary"
                          style={{ marginTop: 8 }}
                          onClick={() => void invoke("open_external_url", { url: updateResult.download_url })}
                        >
                          <ExternalLink size={12} /> {t("update.downloadVersion", { version: updateResult.latest_version })}
                        </button>
                      )}
                    </div>
                  )}
                </div>

                <label
                  style={{
                    display: "flex",
                    alignItems: "center",
                    gap: 8,
                    fontSize: 12.5,
                    cursor: "pointer",
                    userSelect: "none",
                  }}
                >
                  <input
                    type="checkbox"
                    checked={settings.auto_check_updates !== false}
                    onChange={(e) => setSettings({ ...settings, auto_check_updates: e.target.checked })}
                  />
                  <span>{t("update.auto")}</span>
                </label>

                <div className="slider-row">
                  <span>{t("settings.updateFeed")}</span>
                  <input
                    className="text-input"
                    value={settings.update_feed_url || ""}
                    onChange={(e) => setSettings({ ...settings, update_feed_url: e.target.value })}
                    placeholder="https://api.github.com/repos/owner/HelioVox/releases/latest"
                  />
                </div>
                <div style={{ fontSize: 11.5, color: "var(--text-muted)", lineHeight: 1.55 }}>
                  {t("settings.feedHint")}
                </div>
              </>
            )}

            <div style={{ display: "flex", justifyContent: "flex-end", alignItems: "center", gap: 10, marginTop: 4 }}>
              {settingsSavedVisible && (
                <span className={`saved-float-pill ${settingsSavedFading ? "fading" : ""}`}>
                  ✓ {t("settings.saved")}
                </span>
              )}
              <button
                className="btn btn-primary"
                onClick={async () => {
                  try {
                    const updated = await invoke<AppSettings>("update_settings", { settings });
                    setSettings(updated);
                    setSettingsSavedFading(false);
                    setSettingsSavedVisible(true);
                    if (settingsFadeTimerRef.current) window.clearTimeout(settingsFadeTimerRef.current);
                    if (settingsSavedTimerRef.current) window.clearTimeout(settingsSavedTimerRef.current);
                    settingsFadeTimerRef.current = window.setTimeout(() => {
                      setSettingsSavedFading(true);
                    }, 1800);
                    settingsSavedTimerRef.current = window.setTimeout(() => {
                      setSettingsSavedVisible(false);
                      setSettingsSavedFading(false);
                    }, 2250);
                  } catch (e) {
                    showToast(String(e));
                  }
                }}
              >
                {t("settings.save")}
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );

  const sortedProjectList = useMemo(() => {
    const arr = [...projectList];
    arr.sort((a, b) => {
      if (hubSortBy === "newest") {
        return (b.updated_at || 0) - (a.updated_at || 0) || a.name.localeCompare(b.name);
      }
      if (hubSortBy === "oldest") {
        return (a.updated_at || 0) - (b.updated_at || 0) || a.name.localeCompare(b.name);
      }
      if (hubSortBy === "name_asc") {
        return a.name.localeCompare(b.name, undefined, { numeric: true, sensitivity: "base" });
      }
      return b.name.localeCompare(a.name, undefined, { numeric: true, sensitivity: "base" });
    });
    return arr;
  }, [projectList, hubSortBy]);

  const formatHubDate = (ms?: number) => {
    if (!ms || ms <= 0) return "";
    const d = new Date(ms);
    const now = new Date();
    const sameDay =
      d.getFullYear() === now.getFullYear() &&
      d.getMonth() === now.getMonth() &&
      d.getDate() === now.getDate();
    const hh = String(d.getHours()).padStart(2, "0");
    const mm = String(d.getMinutes()).padStart(2, "0");
    if (sameDay) return `${hh}:${mm}`;
    const mo = String(d.getMonth() + 1).padStart(2, "0");
    const da = String(d.getDate()).padStart(2, "0");
    if (d.getFullYear() === now.getFullYear()) return `${mo}/${da} ${hh}:${mm}`;
    return `${d.getFullYear()}/${mo}/${da}`;
  };

  // PROJECT HUB LAUNCHER VIEW (Default on startup & after Close Project Cmd+W)
  if (viewMode === "hub" || !project) {
    return (
      <div className="hub-shell">
        <header className="glass topbar" data-tauri-drag-region>
          <div className="brand-group" data-tauri-drag-region>
            <div className="sunflower-badge">
              <Sun size={18} strokeWidth={2.5} />
            </div>
            <span className="brand-title">HelioVox {__APP_VERSION__.split(".").slice(0, 2).join(".")}</span>
            <span style={{ fontSize: 12, color: "var(--text-muted)" }}>{t("app.tagline")}</span>
          </div>
          <div className="top-actions">
            <select
              className="select-input"
              style={{ width: 112, padding: "4px 8px", fontSize: 12 }}
              value={settings.locale || "zh-TW"}
              onChange={(e) => void changeLocale(e.target.value as LocaleCode)}
            >
              {SUPPORTED_LOCALES.map((loc) => (
                <option key={loc.code} value={loc.code}>
                  {loc.label}
                </option>
              ))}
            </select>
            <button className="btn" onClick={() => setActiveModal("voices")}>
              <Mic size={14} /> {t("top.voices")}
            </button>
            <button className="btn btn-icon" onClick={toggleTheme}>
              {settings.theme === "light" ? <Moon size={14} /> : <Sun size={14} />}
            </button>
            <button className="btn btn-icon" onClick={() => setActiveModal("settings")}>
              <Settings size={14} />
            </button>
          </div>
        </header>

        <main className="hub-content">
          <div className="glass-strong hub-hero">
            <div>
              <h1 style={{ margin: 0, fontSize: 24, letterSpacing: "-0.02em" }}>
                {t("hub.title")}
              </h1>
              <p style={{ margin: "6px 0 0", fontSize: 13.5, color: "var(--text-secondary)" }}>
                {t("hub.subtitle")}
              </p>
            </div>
            <div style={{ display: "flex", gap: 8, minWidth: 380, flex: "0 1 460px" }}>
              <input
                className="text-input"
                placeholder={t("hub.newPlaceholder")}
                value={newProjName}
                onChange={(e) => setNewProjName(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" && newProjName.trim()) {
                    void invoke<Project>("new_project", { name: newProjName }).then((p) => {
                      setNewProjName("");
                      enterProject(p);
                    });
                  }
                }}
              />
              <button
                className="btn btn-primary"
                onClick={async () => {
                  const p = await invoke<Project>("new_project", {
                    name: newProjName || t("hub.newProject"),
                  });
                  setNewProjName("");
                  enterProject(p);
                }}
              >
                <Plus size={14} /> {t("hub.createBtn")}
              </button>
            </div>
          </div>

          <div className="hub-toolbar">
            <div className="hub-section-title">
              <span>{t("hub.recentProjects")}</span>
              <span className="hub-count-badge">{projectList.length}</span>
            </div>

            <div className="hub-toolbar-controls">
              <div className="glass hub-sort-pill" title={t("hub.sortNewest")}>
                <ArrowUpDown size={12} color="var(--text-muted)" />
                <select
                  className="hub-sort-select"
                  value={hubSortBy}
                  onChange={(e) => {
                    const v = e.target.value as "newest" | "oldest" | "name_asc" | "name_desc";
                    setHubSortBy(v);
                    try {
                      localStorage.setItem("heliovox_hub_sort", v);
                    } catch {
                      // ignore
                    }
                  }}
                >
                  <option value="newest">{t("hub.sortNewest")}</option>
                  <option value="oldest">{t("hub.sortOldest")}</option>
                  <option value="name_asc">{t("hub.sortNameAsc")}</option>
                  <option value="name_desc">{t("hub.sortNameDesc")}</option>
                </select>
              </div>

              <div className="segmented-control hub-view-toggle">
                <button
                  className={`seg-btn ${hubViewMode === "grid" ? "active" : ""}`}
                  title={t("hub.viewGrid")}
                  onClick={() => {
                    setHubViewMode("grid");
                    try {
                      localStorage.setItem("heliovox_hub_view", "grid");
                    } catch {
                      // ignore
                    }
                  }}
                >
                  <LayoutGrid size={13} />
                </button>
                <button
                  className={`seg-btn ${hubViewMode === "list" ? "active" : ""}`}
                  title={t("hub.viewList")}
                  onClick={() => {
                    setHubViewMode("list");
                    try {
                      localStorage.setItem("heliovox_hub_view", "list");
                    } catch {
                      // ignore
                    }
                  }}
                >
                  <List size={13} />
                </button>
              </div>
            </div>
          </div>

          {sortedProjectList.length === 0 ? (
            <div className="glass" style={{ padding: 28, color: "var(--text-muted)", borderRadius: 18 }}>
              {t("hub.empty")}
            </div>
          ) : hubViewMode === "grid" ? (
            <div className="hub-grid">
              {sortedProjectList.map((ps) => {
                const dur = ps.duration_sec && ps.duration_sec > 0.1 ? formatTimecode(ps.duration_sec).slice(0, 5) : null;
                const ts = formatHubDate(ps.updated_at);
                return (
                  <div
                    key={ps.id}
                    className="hub-card"
                    style={{ minWidth: 0, overflow: "hidden" }}
                    onDoubleClick={async () => {
                      const opened = await invoke<Project>("open_project", {
                        projectDir: ps.project_dir,
                      });
                      enterProject(opened);
                    }}
                  >
                    <div style={{ display: "flex", alignItems: "flex-start", gap: 11, minWidth: 0 }}>
                      <div className="hub-item-icon">
                        <Sun size={16} strokeWidth={2.4} />
                      </div>
                      <div style={{ minWidth: 0, flex: 1 }}>
                        <div className="hub-card-title" title={ps.name}>
                          {renamingProjectDir === ps.project_dir ? projectNameEditor(ps) : ps.name}
                        </div>
                        <div className="hub-card-meta">
                          <span>{t("hub.linesClips", { lines: ps.line_count, clips: ps.clip_count })}</span>
                          {dur && <span className="hub-dur-pill">{dur}</span>}
                        </div>
                      </div>
                    </div>

                    <div className="hub-card-footer">
                      <span className="hub-time-meta">
                        {ts && (
                          <>
                            <Clock size={11} /> {ts}
                          </>
                        )}
                      </span>
                      <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                        <button
                          className="btn btn-sm btn-icon"
                          title={t("translate.tooltip")}
                          onClick={(e) => {
                            e.stopPropagation();
                            openTranslateModal({ projectDir: ps.project_dir, name: ps.name });
                          }}
                        >
                          <Globe size={12} />
                        </button>
                        {renameProjectButton(ps)}
                        <button
                          className="btn btn-sm btn-icon hub-del-btn"
                          title={t("hub.delete")}
                          onClick={async (e) => {
                            e.stopPropagation();
                            try {
                              if (!IS_MAC) { stopPreviewAudio(); stopPlayback(); }
                              await invoke("delete_project", { projectDir: ps.project_dir });
                              await refreshProjects();
                              showToast(`已刪除「${ps.name}」`);
                            } catch (err) {
                              showToast(String(err));
                            }
                          }}
                        >
                          <Trash2 size={12} />
                        </button>
                        <button
                          className="btn btn-primary btn-sm"
                          onClick={async () => {
                            const opened = await invoke<Project>("open_project", {
                              projectDir: ps.project_dir,
                            });
                            enterProject(opened);
                          }}
                        >
                          <FolderOpen size={13} /> {t("hub.open")}
                        </button>
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          ) : (
            <div className="glass-strong hub-list">
              {sortedProjectList.map((ps) => {
                const dur = ps.duration_sec && ps.duration_sec > 0.1 ? formatTimecode(ps.duration_sec).slice(0, 5) : null;
                const ts = formatHubDate(ps.updated_at);
                return (
                  <div
                    key={ps.id}
                    className="hub-list-row"
                    onDoubleClick={async () => {
                      const opened = await invoke<Project>("open_project", {
                        projectDir: ps.project_dir,
                      });
                      enterProject(opened);
                    }}
                  >
                    <div className="hub-list-main">
                      <div className="hub-item-icon sm">
                        <Sun size={14} strokeWidth={2.4} />
                      </div>
                      <span className="hub-list-title" title={ps.name}>
                        {renamingProjectDir === ps.project_dir ? projectNameEditor(ps) : ps.name}
                      </span>
                    </div>

                    <div className="hub-list-meta">
                      <span>{t("hub.linesClips", { lines: ps.line_count, clips: ps.clip_count })}</span>
                      {dur && <span className="hub-dur-pill">{dur}</span>}
                    </div>

                    <div className="hub-time-meta hub-list-time">
                      {ts && (
                        <>
                          <Clock size={11} /> {ts}
                        </>
                      )}
                    </div>

                    <div className="hub-list-actions">
                      <button
                        className="btn btn-primary btn-sm"
                        onClick={async () => {
                          const opened = await invoke<Project>("open_project", {
                            projectDir: ps.project_dir,
                          });
                          enterProject(opened);
                        }}
                      >
                        <FolderOpen size={12} /> {t("hub.open")}
                      </button>
                      <button
                        className="btn btn-sm btn-icon"
                        title={t("translate.tooltip")}
                        onClick={(e) => {
                          e.stopPropagation();
                          openTranslateModal({ projectDir: ps.project_dir, name: ps.name });
                        }}
                      >
                        <Globe size={12} />
                      </button>
                      {renameProjectButton(ps)}
                      <button
                        className="btn btn-sm btn-icon hub-del-btn"
                        title={t("hub.delete")}
                        onClick={async (e) => {
                          e.stopPropagation();
                          try {
                            if (!IS_MAC) { stopPreviewAudio(); stopPlayback(); }
                              await invoke("delete_project", { projectDir: ps.project_dir });
                            await refreshProjects();
                            showToast(`已刪除「${ps.name}」`);
                          } catch (err) {
                            showToast(String(err));
                          }
                        }}
                      >
                        <Trash2 size={12} />
                      </button>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </main>

        {/* Allow opening Voices, Settings, About & Translate directly from Project Hub */}
        {activeModal === "voices" && renderVoiceStudioModal()}
        {activeModal === "settings" && renderSettingsModal()}
        {activeModal === "about" && renderAboutModal()}
        {activeModal === "translate" && renderTranslateModal()}
        {renderUpdateBanner()}
      {(busyMsg || toast) && (
          <div className="glass-strong status-toast">{busyMsg ? `⏳ ${busyMsg}` : toast}</div>
        )}
      </div>
    );
  }

  const timelineWidth = Math.max(960, Math.ceil(totalDurationSec * pxPerSec));
  const majorStep = pxPerSec >= 110 ? 1 : pxPerSec >= 55 ? 2 : 5;
  const minorStep = pxPerSec >= 110 ? 0.5 : 1;
  const subStep = pxPerSec >= 110 ? 0.1 : pxPerSec >= 55 ? 0.2 : 0.5;
  const majorTicks: number[] = [];
  for (let sec = 0; sec <= totalDurationSec + 0.001; sec += majorStep) {
    majorTicks.push(Math.round(sec * 10) / 10);
  }
  const minorTicks: number[] = [];
  for (let sec = 0; sec <= totalDurationSec + 0.001; sec += minorStep) {
    const r = Math.round(sec * 10) / 10;
    if (Math.abs(r % majorStep) > 0.01) minorTicks.push(r);
  }
  const subTicks: number[] = [];
  for (let sec = 0; sec <= totalDurationSec + 0.001; sec += subStep) {
    const r = Math.round(sec * 10) / 10;
    if (Math.abs(r % minorStep) > 0.01) subTicks.push(r);
  }

  const startRulerScrub = (e: React.MouseEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    const wasPlaying = isPlayingRef.current;
    if (wasPlaying) stopPlayback();
    const update = (clientX: number) => {
      const sc = lanesScrollRef.current;
      if (!sc) return;
      const sec = (clientX - sc.getBoundingClientRect().left + sc.scrollLeft) / pxPerSecRef.current;
      seekPlayhead(Math.max(0, Math.min(totalDurationSec, sec)));
    };
    update(e.clientX);
    const drag = edgeDrag(e.clientX, update);
    const onMove = (event: MouseEvent) => drag.move(event);
    const onUp = () => {
      drag.stop();
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      if (wasPlaying) startPlayback();
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };

  return (
    <div
      className="app-shell"
      onContextMenu={(e) => {
        const tag = (e.target as HTMLElement)?.tagName;
        if (tag !== "INPUT" && tag !== "TEXTAREA") {
          e.preventDefault();
        }
      }}
    >
      {/* Top Broadcast Console Bar */}
      <header className="glass topbar" data-tauri-drag-region>
        <div className="brand-group" data-tauri-drag-region>
          <button
            className="btn btn-sm"
            onClick={() => void closeCurrentProject()}
            title="關閉專案並返回專案大廳 (Cmd+W)"
          >
            <ArrowLeft size={13} /> {t("top.backToHub")}
          </button>
          <div className="sunflower-badge" title={`HelioVox ${__APP_VERSION__}`}>
            <Sun size={18} strokeWidth={2.5} />
          </div>
          <input
            className="project-name-input"
            value={project.name}
            onChange={(e) => void commitProject({ ...project, name: e.target.value }, false)}
          />
          <span className="autosave-pill" title="每次編輯都會自動存檔，並保留 100 步復原記錄 (Cmd+Z)">
            <span className="autosave-dot" />
            {t("top.autoSaved")}
          </span>
        </div>

        {/* Clean Broadcast ON AIR Status Badge (Transport Deck lives on Timeline below) */}
        <div className="broadcast-deck" style={{ padding: "4px 12px" }}>
          <span className={`on-air-pill ${isPlaying ? "live" : ""}`}>
            <span className="on-air-dot" />
            ON AIR
          </span>
        </div>

        <div className="top-actions">
          <button
            className="btn btn-icon"
            onClick={handleUndo}
            disabled={undoStack.length === 0}
            title="復原 (Cmd+Z)"
          >
            <Undo2 size={14} />
          </button>
          <button
            className="btn btn-icon"
            onClick={handleRedo}
            disabled={redoStack.length === 0}
            title="重做 (Cmd+Shift+Z)"
          >
            <Redo2 size={14} />
          </button>
          <button className="btn" onClick={() => setActiveModal("import")} title="匯入腳本 (Cmd+I)">
            <FileText size={14} /> {t("top.import")}
          </button>
          <button className="btn" onClick={() => setActiveModal("sounds")} title="音效與 BGM 庫 (Cmd+K)">
            <Music size={14} /> {t("top.sounds")}
          </button>
          <button className="btn" onClick={() => setActiveModal("voices")} title="聲線庫 (Cmd+L)">
            <Mic size={14} /> {t("top.voices")}
          </button>
          <button className="btn btn-primary" onClick={() => setActiveModal("export")} title="匯出母帶 (Cmd+E)">
            <Download size={14} /> {t("top.export")}
          </button>
          <button
            className={`btn btn-icon ${inspectorOpen ? "btn-active" : ""}`}
            onClick={() => setInspectorOpen((v) => !v)}
            title={`收合／展開右側檢視器 (${MOD_KEY}${ALT_KEY}I)`}
          >
            <PanelRight size={14} />
          </button>
          <button className="btn btn-icon" onClick={toggleTheme} title="切換亮暗主題 (Cmd+Shift+L)">
            {settings.theme === "light" ? <Moon size={14} /> : <Sun size={14} />}
          </button>
          <button className="btn btn-icon" onClick={() => setActiveModal("settings")} title="偏好設定 (Cmd+,)">
            <Settings size={14} />
          </button>
        </div>
      </header>

      {/* Upper Workspace: Script List + Collapsible 2-Tab Director & Clip Inspector */}
      <section
        className="workspace-upper"
        style={{
          gridTemplateColumns: inspectorOpen
            ? `minmax(0, 1fr) ${inspectorWidth}px`
            : "minmax(0, 1fr)",
        }}
      >
        <div className="glass script-panel">
          <div className="panel-header">
            <div className="panel-title">
              <Sparkles size={15} color="var(--accent)" />
              {t("script.title", { count: project.lines.length })}
            </div>
            <div style={{ display: "flex", gap: 6 }}>
              <button
                className="btn btn-sm"
                title={t("pron.tooltip")}
                onClick={() => setActiveModal("pronunciation")}
              >
                <Sparkles size={13} /> {t("pron.btn")}
              </button>
              <button
                className="btn btn-sm"
                title={t("translate.tooltip")}
                onClick={() => openTranslateModal({ projectDir: null, name: project.name })}
              >
                <Globe size={13} /> {t("translate.btn")}
              </button>
              <button className="btn btn-sm" onClick={handleAddLine}>
                <Plus size={13} /> {t("script.addLine")}
              </button>
              <button className="btn btn-sm btn-primary" onClick={() => openCostModal(true)}>
                <Sparkles size={13} /> {t("script.genMissing")}
              </button>
              <button className="btn btn-sm" onClick={() => openCostModal(false)}>
                {t("script.genAll")}
              </button>
            </div>
          </div>

          <div className="script-list" ref={scriptListScrollRef} onScroll={e => { const node = e.currentTarget; if (!scriptFrameRef.current) scriptFrameRef.current = requestAnimationFrame(() => { scriptFrameRef.current = 0; setScriptViewport({ top: node.scrollTop, height: node.clientHeight }); }); }}>
            {virtualScript && scriptStart > 0 && <div style={{ height: Math.max(0, offsets[scriptStart] - 8), flexShrink: 0 }} />}
            {project.lines.slice(scriptStart, scriptEnd).map((line, relativeIndex) => {
              const index = relativeIndex + scriptStart;
              const track = project.tracks.find((t) => t.id === line.track_id);
              const clip = project.clips.find((c) => c.line_id === line.id);
              const isSelected = selectedLineId === line.id;

              return (
                <div
                  key={line.id}
                  data-line-id={line.id}
                  ref={node => { if (node) rowObserverRef.current?.observe(node); }}
                  className={`script-row ${isSelected ? "selected" : ""} ${
                    activeSpeakingLineId === line.id ? "speaking" : ""
                  } ${aiGlowingId === line.id ? "ai-glow-pulse" : ""}`}
                  onClick={() => {
                    setSelectedLineId(line.id);
                    setInspectorTab("director");
                    if (clip) {
                      setSelectedClipId(clip.id);
                      seekPlayhead(clip.start_sec);
                    }
                  }}
                >
                  <div className="speaker-col">
                    <div className="line-badge">
                      <span
                        className="color-dot"
                        style={{ background: track?.color || "#F59E0B" }}
                      />
                      #{index + 1}
                    </div>
                    <select
                      className="select-input"
                      value={line.track_id}
                      onChange={(e) => {
                        const t = project.tracks.find((x) => x.id === e.target.value);
                        updateLineField(line.id, {
                          track_id: e.target.value,
                          speaker_name: t?.name || line.speaker_name,
                        });
                      }}
                    >
                      {project.tracks
                        .filter((t) => t.kind === "speaker")
                        .map((t) => (
                          <option key={t.id} value={t.id}>
                            {t.name}
                          </option>
                        ))}
                    </select>
                    <input
                      className="text-input"
                      style={{ fontSize: 11 }}
                      value={line.scene}
                      onChange={(e) => updateLineField(line.id, { scene: e.target.value })}
                      placeholder={t("script.scenePlaceholder")}
                    />
                  </div>

                  <div className="text-col">
                    <textarea
                      className="textarea-input"
                      rows={Math.min(5, Math.max(2, Math.ceil(line.display_text.length / 36)))}
                      value={line.display_text}
                      onChange={(e) => {
                        const val = e.target.value;
                        const syncTts = line.tts_text === line.display_text;
                        updateLineField(
                          line.id,
                          syncTts ? { display_text: val, tts_text: val } : { display_text: val },
                          true
                        );
                      }}
                      placeholder={t("script.subtitlePlaceholder")}
                    />
                    <div className="meta-pills">
                      {line.tts_text !== line.display_text && (
                        <span className="meta-pill accent" title={line.tts_text}>
                          {t("script.customTts")}
                        </span>
                      )}
                      {line.style && (
                        <span className="meta-pill" title={line.style}>
                          {t("script.stylePrefix")}
                          {line.style}
                        </span>
                      )}
                    </div>
                  </div>

                  <div className="row-actions">
                    <div className="row-actions-inline">
                      <button
                        className="btn btn-sm btn-primary"
                        onClick={(e) => {
                          e.stopPropagation();
                          void handleGenerateLine(line.id);
                        }}
                      >
                        <RefreshCw size={12} />
                        {line.takes.length === 0 ? t("script.generate") : t("script.reroll")}
                      </button>
                      {clip && (
                        <button
                          className="btn btn-sm btn-icon"
                          title="試聽此句"
                          onClick={(e) => {
                            e.stopPropagation();
                            const a = new Audio(convertFileSrc(clip.file_path));
                            if (!IS_MAC) {
                              audioPoolRef.current.push(a);
                              a.onended = () => releaseWindowsAudio(a);
                            }
                            a.currentTime = clip.trim_start_sec;
                            a.play().catch(() => {});
                          }}
                        >
                          <Play size={12} />
                        </button>
                      )}
                      <button
                        className="btn btn-sm btn-icon"
                        title="刪除此句"
                        onClick={(e) => {
                          e.stopPropagation();
                          const nextLines = project.lines.filter((l) => l.id !== line.id);
                          const nextClips = project.clips.filter((c) => c.line_id !== line.id);
                          void commitProject({ ...project, lines: nextLines, clips: nextClips });
                        }}
                      >
                        <Trash2 size={12} />
                      </button>
                    </div>
                    {line.takes.length > 0 && (
                      <select
                        className="select-input"
                        style={{ width: 122, padding: "3px 7px", fontSize: 11.5 }}
                        value={line.active_take_id || line.takes[line.takes.length - 1].id}
                        onClick={(e) => e.stopPropagation()}
                        onChange={(e) => selectTake(line.id, e.target.value)}
                      >
                        {line.takes.map((tk) => (
                          <option key={tk.id} value={tk.id}>
                            {tk.label} ({tk.duration_sec.toFixed(1)}s)
                          </option>
                        ))}
                      </select>
                    )}
                  </div>
                </div>
              );
            })}
            {virtualScript && scriptEnd < project.lines.length && <div style={{ height: Math.max(0, offsets[project.lines.length] - offsets[scriptEnd] - 8), flexShrink: 0 }} />}
          </div>
        </div>

        {/* Right Inspector: Collapsible 2-Tab Segmented Inspector (Director & TTS | Clip Audio Properties) */}
        {inspectorOpen && (
        <aside className="glass inspector-panel">
          <div
            className="edge-resize-left"
            title="拖拉邊框調整右側面板寬度"
            onMouseDown={(e) => startEdgeResize("inspector", e)}
          />
          {/* Prominent Per-Track TTS Engine Switcher Bar */}
          {(() => {
            const inspTrack =
              (selectedLine ? project.tracks.find((tr) => tr.id === selectedLine.track_id) : null) ||
              project.tracks.find((tr) => tr.kind === "speaker") ||
              null;
            const inspProv = inspTrack?.tts_provider || activeTtsProvider;
            const customEngine = settings.custom_engines?.find((engine) => `custom:${engine.id}` === inspProv);
            const isCustom = inspProv.startsWith("custom:");
            const engineOptions = [
              { id: "gemini", name: "Gemini 3.8" },
              { id: "seed", name: "Seed 3.0" },
              { id: "fish", name: "Fish S3" },
              { id: "elevenlabs", name: "ElevenLabs" },
              ...(settings.custom_engines || []).map((engine) => ({ id: `custom:${engine.id}`, name: engine.name, disabled: !inspTrack })),
              ...(isCustom && !customEngine ? [{ id: inspProv, name: t("engines.missing") }] : []),
            ];
            const setTrackProv = (nextProv: string) => {
              if (inspTrack) {
                const tracks = project.tracks.map((tr) =>
                  tr.id === inspTrack.id ? { ...tr, tts_provider: nextProv as Track["tts_provider"], ...(nextProv.startsWith("custom:") && nextProv !== inspProv ? { custom_voice_id: (() => { const engine = settings.custom_engines?.find(item => `custom:${item.id}` === nextProv); return engine?.favorite_voice_ids?.[0] || engine?.voices?.[0]?.id || null; })() } : {}) } : tr
                );
                void commitProject({ ...project, tracks }, false);
                showToast(`${inspTrack.name} → ${engineOptions.find((engine) => engine.id === nextProv)?.name || nextProv}`);
              } else if (nextProv === "gemini" || nextProv === "seed" || nextProv === "fish" || nextProv === "elevenlabs") {
                void switchTtsProvider(nextProv);
              }
            };
            const missingKey =
              (inspProv === "seed" && !(settings.seed_api_key || "").trim()) ||
              (inspProv === "fish" && !(settings.fish_api_key || "").trim()) ||
              (inspProv === "elevenlabs" && !(settings.elevenlabs_api_key || "").trim());
            const elModelBadge =
              (settings.elevenlabs_model || "eleven_v3") === "eleven_v4"
                ? "Eleven v4"
                : settings.elevenlabs_model === "eleven_v4_turbo"
                ? "v4 Turbo"
                : (settings.elevenlabs_model || "eleven_v3") === "eleven_v3"
                ? "Eleven v3"
                : settings.elevenlabs_model === "eleven_multilingual_v2"
                ? "Multilingual v2"
                : settings.elevenlabs_model === "eleven_flash_v2_5"
                ? "Flash v2.5"
                : "Turbo v2.5";
            return (
              <div className={`engine-switcher-bar ${
                isCustom ? `is-custom ${customEngine?.location === "local" ? "is-custom-local" : ""}` :
                inspProv === "seed" ? "is-seed" : inspProv === "fish" ? "is-fish" : inspProv === "elevenlabs" ? "is-elevenlabs" : "is-gemini"
              }`}>
                <div className="engine-switcher-head">
                  <span className="engine-switcher-label">
                    {t("engine.currentTitle")}{inspTrack ? ` · ${inspTrack.name}` : ""}
                  </span>
                  <span className="engine-location-badge">
                    {isCustom && !customEngine ? t("engines.missing") : customEngine ? (customEngine.location === "local" ? t("engines.local") : `${t("engines.custom")} API`) : inspProv === "seed" ? (locale === "zh-TW" || locale === "zh-CN" ? "BytePlus / 火山" : "BytePlus / Volcengine") : inspProv === "fish" ? "S3 Pro Free" : inspProv === "elevenlabs" ? elModelBadge : "Cloud API"}
                  </span>
                </div>
                <EngineRail
                  engines={engineOptions}
                  value={inspProv}
                  onChange={setTrackProv}
                  label={t("engine.currentTitle")}
                  previousLabel={t("engines.scrollPrevious")}
                  nextLabel={t("engines.scrollNext")}
                />
                {missingKey && <button className="engine-key-warn" onClick={() => { setSettingsTab("ai"); setActiveModal("settings"); }}>{t("engine.needSeedKey")}</button>}
                {isCustom && !customEngine && <span className="engine-missing-note">{t("engines.missingHint")}</span>}
              </div>
            );
          })()}

          <div className="segmented-control inspector-mode-tabs">
            <button
              className={`seg-btn ${inspectorTab === "director" ? "active" : ""}`}
              onClick={() => setInspectorTab("director")}
            >
              {t("inspector.tabDirector")}
            </button>
            <button
              className={`seg-btn ${inspectorTab === "clip" ? "active" : ""}`}
              onClick={() => setInspectorTab("clip")}
            >
              {t("inspector.tabClip")}
            </button>
          </div>

          {inspectorTab === "director" ? (
            selectedLine ? (
              <div className="inspector-card">
                {(() => {
                  const lineTrack = project.tracks.find((tr) => tr.id === selectedLine.track_id);
                  const rawLineProv = lineTrack?.tts_provider || activeTtsProvider;
                  const lineProv = rawLineProv;
                  const isCustomLine = lineProv.startsWith("custom:");
                  const isBracketLine = lineProv === "seed" || lineProv === "fish";
                  const isElevenLabsLine = lineProv === "elevenlabs";
                  const elModel = settings.elevenlabs_model || "eleven_v3";
                  const isElV3 = elModel.startsWith("eleven_v3") || elModel.startsWith("eleven_v4");
                  const persistElSetting = (patch: Partial<AppSettings>) => {
                    const next = { ...settings, ...patch };
                    setSettings(next);
                    void invoke("update_settings", { settings: next }).catch(() => {});
                  };
                  return (
                    <>
                <div className="field-label">
                  <span>
                    {isCustomLine ? t("engines.script") : lineProv === "seed"
                      ? t("seed.ttsHeader")
                      : lineProv === "fish"
                      ? t("fish.ttsHeader")
                      : isElevenLabsLine
                      ? (isElV3 ? "發音稿（支援 Eleven v3 [方括號] 情緒演技標籤）" : "發音稿（v2/v2.5 純淨朗讀，標籤將自動過濾）")
                      : t("inspector.ttsHeader")}
                  </span>
                </div>
                <textarea
                  className="textarea-input"
                  rows={4}
                  value={selectedLine.tts_text}
                  onChange={(e) => updateLineField(selectedLine.id, { tts_text: e.target.value })}
                  placeholder={
                    isCustomLine ? t("engines.script") : lineProv === "seed"
                      ? t("seed.ttsHeader")
                      : lineProv === "fish"
                      ? t("fish.ttsHeader")
                      : isElevenLabsLine
                      ? "輸入要朗讀的文字（Eleven v3 可穿插 [whispers]、[laughs]、[sighs] 等標籤）"
                      : t("inspector.ttsHeader")
                  }
                />
                {isCustomLine ? (
                  <p className="engine-plain-text-hint">{t("engines.plainTextHint")}</p>
                ) : isElevenLabsLine ? (
                  <>
                    {isElV3 ? (
                      <>
                        <div className="segmented-control">
                          {ELEVENLABS_V3_TAG_GROUPS.map((g, idx) => (
                            <button
                              key={g.group}
                              className={`seg-btn ${elTagGroupIdx === idx ? "active el-seg-active" : ""}`}
                              onClick={() => setElTagGroupIdx(idx)}
                            >
                              {locale === "zh-TW" || locale === "zh-CN" ? g.zhLabel : g.group}
                            </button>
                          ))}
                        </div>
                        <div className="tag-bar" style={{ maxHeight: 136, overflowY: "auto", alignContent: "flex-start" }}>
                          {ELEVENLABS_V3_TAG_GROUPS[elTagGroupIdx].tags.map((item) => (
                            <button
                              key={item.tag}
                              className="tag-chip el-tag-chip"
                              title={item.tag}
                              onClick={() =>
                                updateLineField(selectedLine.id, {
                                  tts_text: `${selectedLine.tts_text} ${item.tag}`.trim(),
                                })
                              }
                            >
                              {locale === "zh-TW" || locale === "zh-CN" ? `${item.label} ${item.tag}` : item.tag}
                            </button>
                          ))}
                        </div>
                      </>
                    ) : (
                      <p className="engine-plain-text-hint" style={{ margin: "2px 0 4px" }}>
                        {t("voice.unsupported", { model: elModel })}
                      </p>
                    )}

                    {/* ElevenLabs Native Voice Delivery Controls */}
                    <div className="field-label" style={{ marginTop: 6 }}>
                      <span>{t("voice.settings")}</span>
                    </div>
                    {isElV3 ? (
                      <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                        <div style={{ fontSize: 11, color: "var(--text-secondary)" }}>
                          {t("voice.stabilityMode")}
                        </div>
                        <div className="segmented-control">
                          {[
                            { v: 0.0, l: t("voice.creative") },
                            { v: 0.5, l: t("voice.natural") },
                            { v: 1.0, l: t("voice.robust") },
                          ].map((m) => {
                            const cur = settings.elevenlabs_stability ?? 0.5;
                            const active =
                              (m.v === 0.0 && cur < 0.25) ||
                              (m.v === 0.5 && cur >= 0.25 && cur <= 0.75) ||
                              (m.v === 1.0 && cur > 0.75);
                            return (
                              <button
                                key={m.v}
                                className={`seg-btn ${active ? "active el-seg-active" : ""}`}
                                onClick={() => persistElSetting({ elevenlabs_stability: m.v })}
                              >
                                {m.l}
                              </button>
                            );
                          })}
                        </div>
                      </div>
                    ) : (
                      <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                        <div className="slider-row">
                          <span>{t("voice.stability")} ({Math.round((settings.elevenlabs_stability ?? 0.5) * 100)}%)</span>
                          <input
                            type="range"
                            min={0}
                            max={1}
                            step={0.05}
                            value={settings.elevenlabs_stability ?? 0.5}
                            onChange={(e) => persistElSetting({ elevenlabs_stability: parseFloat(e.target.value) })}
                          />
                        </div>
                        <div className="slider-row">
                          <span>{t("voice.similarity")} ({Math.round((settings.elevenlabs_similarity ?? 0.75) * 100)}%)</span>
                          <input
                            type="range"
                            min={0}
                            max={1}
                            step={0.05}
                            value={settings.elevenlabs_similarity ?? 0.75}
                            onChange={(e) => persistElSetting({ elevenlabs_similarity: parseFloat(e.target.value) })}
                          />
                        </div>
                        <div className="slider-row">
                          <span>{t("voice.style")} ({Math.round((settings.elevenlabs_style ?? 0.0) * 100)}%)</span>
                          <input
                            type="range"
                            min={0}
                            max={1}
                            step={0.05}
                            value={settings.elevenlabs_style ?? 0.0}
                            onChange={(e) => persistElSetting({ elevenlabs_style: parseFloat(e.target.value) })}
                          />
                        </div>
                      </div>
                    )}
                    <div className="slider-row">
                      <span>{t("voice.speed")} ({(settings.elevenlabs_speed ?? 1.0).toFixed(2)}x)</span>
                      <input
                        type="range"
                        min={0.7}
                        max={1.2}
                        step={0.05}
                        value={settings.elevenlabs_speed ?? 1.0}
                        onChange={(e) => persistElSetting({ elevenlabs_speed: parseFloat(e.target.value) })}
                      />
                    </div>
                  </>
                ) : isBracketLine ? (
                  <>
                    <div className="segmented-control">
                      {SEED_TTS_TAG_GROUPS.map((g, idx) => (
                        <button
                          key={g.group}
                          className={`seg-btn ${
                            seedTagGroupIdx === idx
                              ? lineProv === "fish"
                                ? "active fish-seg-active"
                                : "active seed-seg-active"
                              : ""
                          }`}
                          onClick={() => setSeedTagGroupIdx(idx)}
                        >
                          {locale === "zh-TW" || locale === "zh-CN" ? g.zhLabel : g.group}
                        </button>
                      ))}
                    </div>
                    <div className="tag-bar" style={{ maxHeight: 152, overflowY: "auto", alignContent: "flex-start" }}>
                      {SEED_TTS_TAG_GROUPS[seedTagGroupIdx].tags.map((item) => (
                        <button
                          key={item.tag}
                          className={`tag-chip ${lineProv === "fish" ? "fish-tag-chip" : "seed-tag-chip"}`}
                          title={item.tag}
                          onClick={() =>
                            updateLineField(selectedLine.id, {
                              tts_text: `${selectedLine.tts_text} ${item.tag}`.trim(),
                            })
                          }
                        >
                          {locale === "zh-TW" || locale === "zh-CN" ? `${item.label} ${item.tag}` : item.tag}
                        </button>
                      ))}
                    </div>
                    {lineProv === "seed" && (
                      <>
                        <div className="field-label" style={{ marginTop: 6 }}>
                          <span>{t("seed.contextHeader")}</span>
                        </div>
                        <textarea
                          className="textarea-input"
                          rows={2}
                          value={selectedLine.style}
                          onChange={(e) => updateLineField(selectedLine.id, { style: e.target.value })}
                          placeholder={t("seed.contextPlaceholder")}
                        />
                        <div className="tag-bar">
                          {SEED_CONTEXT_PRESETS.map((p) => (
                            <button
                              key={p.label}
                              className="tag-chip seed-tag-chip"
                              title={p.value}
                              onClick={() => updateLineField(selectedLine.id, { style: p.value })}
                            >
                              {locale === "zh-TW" || locale === "zh-CN" ? p.zh : p.label}
                            </button>
                          ))}
                        </div>
                      </>
                    )}
                  </>
                ) : (
                  <>
                    <div className="segmented-control">
                      {OFFICIAL_TAG_GROUPS.map((g, idx) => (
                        <button
                          key={g.group}
                          className={`seg-btn ${tagGroupIdx === idx ? "active" : ""}`}
                          onClick={() => setTagGroupIdx(idx)}
                        >
                          {presets.tagGroupLabels[idx] || g.group}
                        </button>
                      ))}
                    </div>
                    <div className="tag-bar">
                      {OFFICIAL_TAG_GROUPS[tagGroupIdx].tags.map((item) => (
                        <button
                          key={item.tag}
                          className="tag-chip"
                          title={item.tag}
                          onClick={() =>
                            updateLineField(selectedLine.id, {
                              tts_text: `${selectedLine.tts_text} ${item.tag}`.trim(),
                            })
                          }
                        >
                          {locale === "zh-TW" || locale === "zh-CN" ? `${item.label} ${item.tag}` : item.tag}
                        </button>
                      ))}
                    </div>
                    <div className="field-label" style={{ marginTop: 6 }}>
                      <span>{t("inspector.styleHeader")}</span>
                    </div>
                    <textarea
                      className="textarea-input"
                      rows={2}
                      value={selectedLine.style}
                      onChange={(e) => updateLineField(selectedLine.id, { style: e.target.value })}
                      placeholder={t("inspector.stylePlaceholder")}
                    />
                    <div className="tag-bar">
                      {presets.universalStyles.map((p) => (
                        <button
                          key={p.label}
                          className="tag-chip"
                          title={p.value}
                          onClick={() => updateLineField(selectedLine.id, { style: p.value })}
                        >
                          {p.label}
                        </button>
                      ))}
                    </div>
                  </>
                )}
                    </>
                  );
                })()}
              </div>
            ) : (
              <div className="inspector-card" style={{ fontSize: 12, color: "var(--text-muted)" }}>
                {t("inspector.emptyHint")}
              </div>
            )
          ) : selectedClip ? (
            <div className="inspector-card" style={{ gap: 12 }}>
              <div
                style={{
                  fontWeight: 700,
                  fontSize: 12.5,
                  display: "flex",
                  justifyContent: "space-between",
                  gap: 8,
                }}
              >
                <span style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                  {selectedClip.label}
                </span>
                <span style={{ color: "var(--text-muted)", fontWeight: 600, flexShrink: 0 }}>
                  {selectedClip.start_sec.toFixed(2)}s · {getClipEffDur(selectedClip).toFixed(2)}s
                </span>
              </div>

              {project.tracks.find(track => track.id === selectedClip.track_id)?.kind === "speaker" && <div className="inspector-card" style={{ display: "flex", flexWrap: "wrap", alignItems: "center", gap: 4 }}><strong>{t("clip.abTitle")}</strong>{(["orig", "broadcast", "ai_denoise"] as const).map(mode => <button key={mode} className={`tag-chip ${auditionEnhanceMode === mode ? "btn-active" : ""}`} onClick={() => void handleAuditionVoiceEnhance(selectedClip, mode)}>{mode === "orig" ? t("export.abOriginal") : t(mode === "broadcast" ? "export.voiceEnhanceBroadcast" : "export.voiceEnhanceAi")}</button>)}<button className="btn btn-sm" onClick={stopEnhanceAudition}>{t("export.abStop")}</button>{auditionEnhanceLoading && t("export.abLoading")}</div>}
              {/* Volume */}
              <div className="slider-row">
                <span>{t("clip.volume")}: <strong>{Math.round(selectedClip.gain * 100)}%</strong></span>
                <input
                  type="range"
                  min={0}
                  max={2}
                  step={0.05}
                  value={selectedClip.gain}
                  onChange={(e) => {
                    const gain = parseFloat(e.target.value);
                    const clips = project.clips.map((c) =>
                      c.id === selectedClip.id ? { ...c, gain } : c
                    );
                    void commitProject({ ...project, clips }, false);
                  }}
                />
              </div>

              {/* Speed (Pitch-Preserved) */}
              <div className="slider-row">
                <span>
                  {t("clip.speed")}: <strong>{(selectedClip.speed ?? 1.0).toFixed(2)}x</strong> (
                  {Math.round(((selectedClip.speed ?? 1.0) - 1) * 100) >= 0 ? "+" : ""}
                  {Math.round(((selectedClip.speed ?? 1.0) - 1) * 100)}%)
                </span>
                <input
                  type="range"
                  min={0.5}
                  max={2.0}
                  step={0.05}
                  value={selectedClip.speed ?? 1.0}
                  onChange={(e) => handleSetClipSpeed(selectedClip.id, parseFloat(e.target.value))}
                />
                <div className="tag-bar" style={{ marginTop: 2 }}>
                  {[
                    { v: 0.8, l: "-20%" },
                    { v: 0.9, l: "-10%" },
                    { v: 1.0, l: "1.0x" },
                    { v: 1.1, l: "+10%" },
                    { v: 1.2, l: "+20%" },
                    { v: 1.5, l: "+50%" },
                  ].map((p) => (
                    <button
                      key={p.v}
                      className={`tag-chip ${Math.abs((selectedClip.speed ?? 1.0) - p.v) < 0.01 ? "btn-active" : ""}`}
                      onClick={() => handleSetClipSpeed(selectedClip.id, p.v)}
                    >
                      {p.l}
                    </button>
                  ))}
                  <button
                    className="tag-chip"
                    onClick={() => {
                      const spd = selectedClip.speed ?? 1.0;
                      const tracks = project.tracks.map((tr) =>
                        tr.id === selectedClip.track_id ? { ...tr, speed: spd } : tr
                      );
                      const clips = project.clips.map((c) =>
                        c.track_id === selectedClip.track_id ? { ...c, speed: 1.0 } : c
                      );
                      void commitProject({ ...project, tracks, clips });
                      showToast(`${spd.toFixed(2)}x`);
                    }}
                  >
                    {t("clip.applyTrack")}
                  </button>
                </div>
              </div>

              {/* Fade In & Fade Out with Slider + Direct Numeric Seconds Input */}
              <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 10 }}>
                <div className="slider-row">
                  <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                    <span>{t("clip.fadeIn")}</span>
                    <input
                      type="number"
                      className="text-input num-inline"
                      min={0}
                      max={Math.max(0.5, Number(getClipEffDur(selectedClip).toFixed(2)))}
                      step={0.05}
                      value={Number(selectedClip.fade_in_sec.toFixed(2))}
                      onChange={(e) => {
                        const v = Math.max(0, Math.min(getClipEffDur(selectedClip), parseFloat(e.target.value) || 0));
                        const clips = project.clips.map((c) =>
                          c.id === selectedClip.id ? { ...c, fade_in_sec: v } : c
                        );
                        void commitProject({ ...project, clips }, false);
                      }}
                    />
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={Math.min(8, getClipEffDur(selectedClip))}
                    step={0.05}
                    value={selectedClip.fade_in_sec}
                    onChange={(e) => {
                      const fade_in_sec = parseFloat(e.target.value);
                      const clips = project.clips.map((c) =>
                        c.id === selectedClip.id ? { ...c, fade_in_sec } : c
                      );
                      void commitProject({ ...project, clips }, false);
                    }}
                  />
                </div>
                <div className="slider-row">
                  <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                    <span>{t("clip.fadeOut")}</span>
                    <input
                      type="number"
                      className="text-input num-inline"
                      min={0}
                      max={Math.max(0.5, Number(getClipEffDur(selectedClip).toFixed(2)))}
                      step={0.05}
                      value={Number(selectedClip.fade_out_sec.toFixed(2))}
                      onChange={(e) => {
                        const v = Math.max(0, Math.min(getClipEffDur(selectedClip), parseFloat(e.target.value) || 0));
                        const clips = project.clips.map((c) =>
                          c.id === selectedClip.id ? { ...c, fade_out_sec: v } : c
                        );
                        void commitProject({ ...project, clips }, false);
                      }}
                    />
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={Math.min(8, getClipEffDur(selectedClip))}
                    step={0.05}
                    value={selectedClip.fade_out_sec}
                    onChange={(e) => {
                      const fade_out_sec = parseFloat(e.target.value);
                      const clips = project.clips.map((c) =>
                        c.id === selectedClip.id ? { ...c, fade_out_sec } : c
                      );
                      void commitProject({ ...project, clips }, false);
                    }}
                  />
                </div>
              </div>

              {/* Precise Head / Tail Trim Inputs */}
              <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 10 }}>
                <div className="slider-row">
                  <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                    <span>{t("clip.trimStart")}</span>
                    <input
                      type="number"
                      className="text-input num-inline"
                      min={0}
                      max={Math.max(0, Number((selectedClip.source_duration_sec - selectedClip.trim_end_sec - 0.1).toFixed(2)))}
                      step={0.05}
                      value={Number(selectedClip.trim_start_sec.toFixed(2))}
                      onChange={(e) => {
                        const v = Math.max(0, parseFloat(e.target.value) || 0);
                        const clips = project.clips.map((c) =>
                          c.id === selectedClip.id ? { ...c, trim_start_sec: v } : c
                        );
                        void commitProject({ ...project, clips }, false);
                      }}
                    />
                  </div>
                </div>
                <div className="slider-row">
                  <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                    <span>{t("clip.trimEnd")}</span>
                    <input
                      type="number"
                      className="text-input num-inline"
                      min={0}
                      max={Math.max(0, Number((selectedClip.source_duration_sec - selectedClip.trim_start_sec - 0.1).toFixed(2)))}
                      step={0.05}
                      value={Number(selectedClip.trim_end_sec.toFixed(2))}
                      onChange={(e) => {
                        const v = Math.max(0, parseFloat(e.target.value) || 0);
                        const clips = project.clips.map((c) =>
                          c.id === selectedClip.id ? { ...c, trim_end_sec: v } : c
                        );
                        void commitProject({ ...project, clips }, false);
                      }}
                    />
                  </div>
                </div>
              </div>

              <div style={{ display: "flex", justifyContent: "space-between", gap: 6 }}>
                <button
                  className="btn btn-sm"
                  title={t("clip.trimSilenceHint")}
                  onClick={() => void handleTrimSilence(selectedClip.id)}
                >
                  <Scissors size={11} /> {t("clip.trimSilence")}
                </button>
                <button className="btn btn-sm" onClick={() => handleResetClipAudio(selectedClip.id)}>
                  {t("clip.reset")}
                </button>
              </div>
            </div>
          ) : (
            <div className="inspector-card" style={{ fontSize: 12, color: "var(--text-muted)" }}>
              {t("clip.emptyHint")}
            </div>
          )}
        </aside>
        )}
      </section>

      {/* Lower Panel: Multi-Track Staggered Timeline (Invisible Top-Border Resize) */}
      <section
        className="glass timeline-panel"
        style={{ height: timelineHeight, flex: "0 0 auto" }}
      >
        <div
          className="edge-resize-top"
          title="拖拉邊框上下調整時間軸高度"
          onMouseDown={(e) => startEdgeResize("timeline", e)}
        />
        <div className="panel-header">
          <div style={{ display: "flex", alignItems: "center", gap: 0 }}>
            <div className="panel-title" style={{ width: 206, flexShrink: 0 }}>
              <Layers size={15} color="var(--accent)" />
              {t("timeline.title")}
            </div>
            {/* Pro Timeline Transport Deck — Pixel-aligned with 00:00 (x = 220px) */}
            <div className="timeline-transport">
              <button
                className="btn btn-icon btn-sm"
                style={{ width: 26, height: 26 }}
                onClick={() => {
                  if (isPlaying) stopPlayback();
                  seekPlayhead(0);
                }}
                title={`Jump to Start (${MOD_KEY}←)`}
              >
                <SkipBack size={12} />
              </button>
              <button
                className="btn btn-icon btn-primary"
                style={{ width: 30, height: 30 }}
                onClick={() => (isPlaying ? stopPlayback() : startPlayback())}
                title="Play / Pause (Space)"
              >
                {isPlaying ? <Pause size={13} /> : <Play size={13} />}
              </button>
              <div className="led-timecode" style={{ padding: "3px 9px", fontSize: 12.5 }}>
                <span ref={timecodeElRef}>{formatTimecode(playheadSec)}</span>
                <span style={{ opacity: 0.45, marginLeft: 5, fontSize: 11 }}>
                  / {formatTimecode(totalDurationSec)}
                </span>
              </div>
            </div>
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "nowrap" }}>
            <button
              className="btn btn-sm"
              onClick={() => void handleSplitSelectedClip()}
              disabled={!selectedClipId}
            >
              <Scissors size={12} /> {t("timeline.split")}
            </button>
            <button
              className="btn btn-sm"
              onClick={handleDeleteSelectedClip}
              disabled={!selectedClipId}
            >
              <Trash2 size={12} /> {t("timeline.delete")}
            </button>
            <button
              className={`btn btn-sm ${project.ripple_edit ? "btn-active" : ""}`}
              onClick={() =>
                void commitProject({ ...project, ripple_edit: !project.ripple_edit }, false)
              }
            >
              {project.ripple_edit ? t("timeline.rippleOn") : t("timeline.rippleOff")}
            </button>
            <button className={`btn btn-sm ${snapEnabled ? "btn-active" : ""}`} onClick={() => setSnapEnabled(v => !v)} aria-pressed={snapEnabled}>
              <Magnet size={12} /> {t("timeline.snap")}
            </button>
            <div style={{ display: "flex", alignItems: "center", gap: 4, fontSize: 11.5 }}>
              <span>{t("timeline.gap")}</span>
              <input
                type="number"
                step={0.05}
                min={-0.3}
                max={3}
                className="text-input"
                style={{ width: 54, padding: "3px 6px" }}
                value={project.default_gap_sec}
                onChange={(e) => {
                  const v = parseFloat(e.target.value) || 0;
                  void commitProject({ ...project, default_gap_sec: v }, false);
                }}
              />
            </div>
            {/* Sleek Apple-style Smart Edit Popover Menu */}
            <div className="popover-anchor" onClick={(e) => e.stopPropagation()}>
              <button
                className={`btn btn-sm ${smartEditMenuOpen ? "btn-active" : ""}`}
                onClick={() => {
                  setAddTrackMenuOpen(false);
                  setSmartEditMenuOpen((v) => !v);
                }}
              >
                <Sparkles size={12} color="var(--accent)" />
                {t("timeline.smartEdit")}
                <ChevronDown size={11} />
              </button>
              {smartEditMenuOpen && (
                <div className="glass-strong apple-popover-menu align-right">
                  <button
                    className="ctx-item"
                    onClick={() => {
                      setSmartEditMenuOpen(false);
                      void handleRestagger(project.default_gap_sec);
                    }}
                  >
                    <span>{t("timeline.restagger")}</span>
                    <span className="ctx-kbd">{project.default_gap_sec.toFixed(2)}s</span>
                  </button>
                  <button
                    className="ctx-item"
                    title={t("timeline.trimSilenceHint")}
                    onClick={() => {
                      setSmartEditMenuOpen(false);
                      void handleTrimSilence(null);
                    }}
                  >
                    <span>{t("timeline.trimSilence")}</span>
                  </button>
                  <button
                    className="ctx-item"
                    title={t("timeline.autoDuckHint")}
                    onClick={() => {
                      setSmartEditMenuOpen(false);
                      void handleAutoDuckBgm();
                    }}
                  >
                    <span>{t("timeline.autoDuck")}</span>
                  </button>
                </div>
              )}
            </div>
            <div style={{ display: "flex", alignItems: "center", gap: 5, fontSize: 11.5 }} title={`${ALT_KEY}${IS_MAC ? " Option" : ""} + 滾輪縮放 · Z 鍵一鍵全覽`}>
              <span>{t("timeline.zoom")}</span>
              <input
                type="range"
                min={24}
                max={160}
                value={pxPerSec}
                onChange={(e) => zoomAtPlayhead(Number(e.target.value))}
                style={{ width: 72, accentColor: "var(--accent)" }}
              />
            </div>
          </div>
        </div>

        <div className="timeline-body">
          <div
            className="track-headers"
            ref={trackHeadersRef}
            onScroll={(e) => {
              if (lanesScrollRef.current && Math.abs(lanesScrollRef.current.scrollTop - e.currentTarget.scrollTop) > 1) {
                lanesScrollRef.current.scrollTop = e.currentTarget.scrollTop;
              }
            }}
          >
            <div className="ruler-corner">
              <span>TRACKS / VOICE</span>
              <div className="popover-anchor" onClick={(e) => e.stopPropagation()}>
                <button
                  className={`ruler-add-btn ${addTrackMenuOpen ? "active" : ""}`}
                  title="新增軌道（說話者／BGM／音效）"
                  onClick={() => {
                    setSmartEditMenuOpen(false);
                    setAddTrackMenuOpen((v) => !v);
                  }}
                >
                  <Plus size={12} strokeWidth={2.6} />
                </button>
                {addTrackMenuOpen && (
                  <div className="glass-strong apple-popover-menu align-right">
                    <button
                      className="ctx-item"
                      onClick={() => {
                        setAddTrackMenuOpen(false);
                        handleAddTrack("speaker");
                      }}
                    >
                      <span style={{ display: "flex", alignItems: "center", gap: 6 }}>
                        <Mic size={12} /> {t("timeline.addSpeaker")}
                      </span>
                    </button>
                    <button
                      className="ctx-item"
                      onClick={() => {
                        setAddTrackMenuOpen(false);
                        handleAddTrack("bgm");
                      }}
                    >
                      <span style={{ display: "flex", alignItems: "center", gap: 6 }}>
                        <Music size={12} /> {t("timeline.addBgm")}
                      </span>
                    </button>
                    <button
                      className="ctx-item"
                      onClick={() => {
                        setAddTrackMenuOpen(false);
                        handleAddTrack("sfx");
                      }}
                    >
                      <span style={{ display: "flex", alignItems: "center", gap: 6 }}>
                        <FolderPlus size={12} /> {t("timeline.addSfx")}
                      </span>
                    </button>
                  </div>
                )}
              </div>
            </div>
            {project.tracks.map((track) => {
              const isDragging = draggingTrackId === track.id;
              const isDropBefore =
                draggingTrackId && dragOverTrackId === track.id && dragOverTrackId !== draggingTrackId && dragOverPosition === "before";
              const isDropAfter =
                draggingTrackId && dragOverTrackId === track.id && dragOverTrackId !== draggingTrackId && dragOverPosition === "after";
              return (
              <div
                key={track.id}
                data-track-id={track.id}
                className={`track-header-row ${isDragging ? "track-dragging" : ""} ${
                  isDropBefore ? "track-drop-before" : ""
                } ${isDropAfter ? "track-drop-after" : ""}`}
                onMouseDown={(e) => startTrackReorderDrag(e, track.id)}
              >
                <div className="track-header-top">
                  <div style={{ display: "flex", alignItems: "center", gap: 4, minWidth: 0, flex: 1 }}>
                    <span
                      className="track-drag-handle"
                      title={t("timeline.dragTrackHint")}
                    >
                      <GripVertical size={12} />
                    </span>
                    <span className="color-dot" style={{ background: track.color }} />
                    <input
                      className="track-name-input"
                      value={track.name}
                      onChange={(e) => {
                        const tracks = project.tracks.map((t) =>
                          t.id === track.id ? { ...t, name: e.target.value } : t
                        );
                        void commitProject({ ...project, tracks }, false);
                      }}
                    />
                  </div>
                  <div style={{ display: "flex", gap: 3 }}>
                    <button
                      className={`ms-btn ${track.muted ? "mute-on" : ""}`}
                      onClick={() => {
                        const tracks = project.tracks.map((t) =>
                          t.id === track.id ? { ...t, muted: !t.muted } : t
                        );
                        void commitProject({ ...project, tracks }, false);
                      }}
                    >
                      M
                    </button>
                    <button
                      className={`ms-btn ${track.solo ? "solo-on" : ""}`}
                      onClick={() => {
                        const tracks = project.tracks.map((t) =>
                          t.id === track.id ? { ...t, solo: !t.solo } : t
                        );
                        void commitProject({ ...project, tracks }, false);
                      }}
                    >
                      S
                    </button>
                    {project.tracks.length > 1 && (
                      <button
                        className="ms-btn"
                        title="刪除軌道"
                        onClick={() => {
                          const tracks = project.tracks.filter((t) => t.id !== track.id);
                          const clips = project.clips.filter((c) => c.track_id !== track.id);
                          void commitProject({ ...project, tracks, clips });
                        }}
                      >
                        ×
                      </button>
                    )}
                  </div>
                </div>

                {track.kind === "speaker" ? (() => {
                  const rawProv = track.tts_provider || activeTtsProvider;
                  if (rawProv.startsWith("custom:")) {
                    const engine = settings.custom_engines?.find((item) => `custom:${item.id}` === rawProv);
                    const currentVoice = track.custom_voice_id || "";
                    const allVoices = engine?.voices || [];
                    const favIds = engine?.favorite_voice_ids || [];
                    const quickCustomVoices =
                      favIds.length > 0
                        ? allVoices.filter((v) => v.id === currentVoice || favIds.includes(v.id))
                        : allVoices.slice(0, 8);
                    const missingVoice = currentVoice && !quickCustomVoices.some((voice) => voice.id === currentVoice);
                    return (
                      <select
                        className="select-input"
                        aria-label={engine?.name || t("engines.missing")}
                        style={{
                          fontSize: 11,
                          padding: "2px 6px",
                          borderColor:
                            engine?.location === "local"
                              ? "rgba(124, 58, 237, 0.5)"
                              : "rgba(100, 116, 139, 0.5)",
                        }}
                        value={currentVoice}
                        onChange={(event) => {
                          if (event.target.value === "__OPEN_VOICE_STUDIO__") {
                            setVoiceProvider(rawProv);
                            setVoiceSubTab("browse");
                            setVoiceTargetTrackId(track.id);
                            setApplyPopoverVoiceId(null);
                            setActiveModal("voices");
                            return;
                          }
                          const tracks = project.tracks.map((item) =>
                            item.id === track.id
                              ? { ...item, custom_voice_id: event.target.value }
                              : item
                          );
                          void commitProject({ ...project, tracks }, false);
                        }}
                      >
                        {!engine ? (
                          <option value={currentVoice}>{t("engines.missing")} · {rawProv.slice(7)}</option>
                        ) : !currentVoice ? (
                          <option value="">[{engine.name}] {t("engines.noVoices")}</option>
                        ) : null}
                        {engine && missingVoice && <option value={currentVoice}>[{engine.name}] {currentVoice}</option>}
                        {quickCustomVoices.map((voice) => (
                          <option key={voice.id} value={voice.id}>[{engine?.name}] {voice.name}</option>
                        ))}
                        <option value="__OPEN_VOICE_STUDIO__">＋ {t("voices.manageQuickSlots")}</option>
                      </select>
                    );
                  }
                  const trProv: "gemini" | "seed" | "fish" | "elevenlabs" =
                    rawProv === "seed"
                      ? "seed"
                      : rawProv === "fish"
                      ? "fish"
                      : rawProv === "elevenlabs"
                      ? "elevenlabs"
                      : "gemini";
                  const pool =
                    trProv === "seed"
                      ? seedVoices
                      : trProv === "fish"
                      ? fishVoices
                      : trProv === "elevenlabs"
                      ? elevenlabsVoices
                      : voices;
                  const favs =
                    trProv === "seed"
                      ? favSeedIds
                      : trProv === "fish"
                      ? favFishIds
                      : trProv === "elevenlabs"
                      ? favElevenlabsIds
                      : favGeminiIds;
                  const curVal =
                    trProv === "seed"
                      ? track.seed_voice_id || favSeedIds[0] || "zh_female_vv_uranus_bigtts"
                      : trProv === "fish"
                      ? track.fish_voice_id || favFishIds[0] || "default"
                      : trProv === "elevenlabs"
                      ? track.elevenlabs_voice_id || favElevenlabsIds[0] || "EXAVITQu4vr4xnSDxMaL"
                      : track.voice_id || favGeminiIds[0] || "Kore";
                  const quickVoices = pool.filter(
                    (v) =>
                      v.google_voice_id === curVal ||
                      favs.includes(v.google_voice_id) ||
                      v.kind === "replicated"
                  );
                  const prefix =
                    trProv === "seed"
                      ? "[Seed] "
                      : trProv === "fish"
                      ? "[Fish] "
                      : trProv === "elevenlabs"
                      ? "[EL] "
                      : "[Gemini] ";
                  return (
                    <select
                      className="select-input"
                      style={{
                        fontSize: 11,
                        padding: "2px 6px",
                        borderColor:
                          trProv === "seed"
                            ? "rgba(16, 185, 129, 0.55)"
                            : trProv === "fish"
                            ? "rgba(2, 132, 199, 0.55)"
                            : trProv === "elevenlabs"
                            ? "rgba(124, 58, 237, 0.55)"
                            : undefined,
                      }}
                      value={curVal}
                      onChange={(e) => {
                        if (e.target.value === "__OPEN_VOICE_STUDIO__") {
                          setVoiceProvider(trProv);
                          setVoiceSubTab("browse");
                          setVoiceTargetTrackId(track.id);
                          setApplyPopoverVoiceId(null);
                          setActiveModal("voices");
                          return;
                        }
                        const val = e.target.value;
                        const tracks = project.tracks.map((tr) =>
                          tr.id === track.id
                            ? trProv === "seed"
                              ? { ...tr, tts_provider: "seed" as const, seed_voice_id: val }
                              : trProv === "fish"
                              ? { ...tr, tts_provider: "fish" as const, fish_voice_id: val }
                              : trProv === "elevenlabs"
                              ? { ...tr, tts_provider: "elevenlabs" as const, elevenlabs_voice_id: val }
                              : { ...tr, tts_provider: "gemini" as const, voice_id: val }
                            : tr
                        );
                        void commitProject({ ...project, tracks }, false);
                      }}
                    >
                      {quickVoices.map((v) => {
                        const meta = getVoiceMeta(v.google_voice_id, v.display_name, trProv, locale);
                        return (
                          <option key={v.id} value={v.google_voice_id}>
                            {prefix}{meta.genderSymbol} {meta.name} · {meta.desc}
                          </option>
                        );
                      })}
                      <option value="__OPEN_VOICE_STUDIO__">
                        ＋ {t("voices.manageQuickSlots")}
                      </option>
                    </select>
                  );
                })() : (
                  <div style={{ display: "flex", gap: 3, alignItems: "center" }}>
                    <button
                      className="btn btn-sm"
                      style={{ padding: "2px 6px", fontSize: 10 }}
                      onClick={() => {
                        setSoundTargetTrackId(track.id);
                        setActiveModal("sounds");
                      }}
                    >
                      {t("timeline.soundLib")}
                    </button>
                    <button
                      className="btn btn-sm"
                      style={{ padding: "2px 6px", fontSize: 10 }}
                      onClick={() => void handleAddLocalAudio(track.id)}
                    >
                      {t("timeline.localFile")}
                    </button>
                    <button
                      className="btn btn-sm btn-ai-chip"
                      style={{ padding: "2px 6px", fontSize: 10 }}
                      title={t("sounds.tabAi")}
                      onClick={() => {
                        setSoundTargetTrackId(track.id);
                        setSoundTab("ai");
                        setSoundPage(1);
                        setActiveModal("sounds");
                      }}
                    >
                      <Sparkles size={10} /> {t("timeline.aiGen")}
                    </button>
                  </div>
                )}

                <div style={{ display: "flex", alignItems: "center", gap: 5, fontSize: 10 }}>
                  <Volume2 size={11} />
                  <input
                    type="range"
                    min={0}
                    max={1.5}
                    step={0.05}
                    value={track.volume}
                    style={{ flex: 1, accentColor: track.color }}
                    onChange={(e) => {
                      const volume = parseFloat(e.target.value);
                      const tracks = project.tracks.map((t) =>
                        t.id === track.id ? { ...t, volume } : t
                      );
                      void commitProject({ ...project, tracks }, false);
                    }}
                  />
                  <select
                    className="select-input"
                    title="整軌播放速度（原音高不變聲）"
                    style={{ width: 54, padding: "1px 3px", fontSize: 10, fontWeight: 700 }}
                    value={(track.speed ?? 1.0).toFixed(2)}
                    onChange={(e) => handleSetTrackSpeed(track.id, parseFloat(e.target.value))}
                  >
                    <option value="0.75">0.75x</option>
                    <option value="0.85">0.85x</option>
                    <option value="0.90">0.9x</option>
                    <option value="1.00">1.0x</option>
                    <option value="1.10">1.1x</option>
                    <option value="1.20">1.2x</option>
                    <option value="1.35">1.35x</option>
                    <option value="1.50">1.5x</option>
                  </select>
                </div>
              </div>
              );
            })}
          </div>

          <div
            className="lanes-scroll"
            ref={lanesScrollRef}
            onScroll={(e) => {
              const sc = e.currentTarget;
              if (!scrollFrameRef.current) scrollFrameRef.current = requestAnimationFrame(() => { scrollFrameRef.current = 0; setVisible(v => Math.abs(v.left - sc.scrollLeft) > 40 || v.right - v.left !== sc.clientWidth ? { left: sc.scrollLeft, right: sc.scrollLeft + sc.clientWidth } : v); });
              if (trackHeadersRef.current && Math.abs(trackHeadersRef.current.scrollTop - sc.scrollTop) > 1) {
                trackHeadersRef.current.scrollTop = sc.scrollTop;
              }
              // Pause playhead auto-follow if the user manually scrolls horizontally (scrollbar drag or trackpad)
              if (
                isPlayingRef.current &&
                autoFollowRef.current &&
                performance.now() - programmaticScrollAtRef.current > 150 &&
                Math.abs(sc.scrollLeft - lastScrollLeftRef.current) > 2
              ) {
                autoFollowRef.current = false;
              }
              lastScrollLeftRef.current = sc.scrollLeft;
            }}
          >
            <div className="lanes-canvas" style={{ width: timelineWidth }}>
              <div
                className="time-ruler"
                style={{ cursor: "ew-resize" }}
                onMouseDown={startRulerScrub}
              >
                {subTicks.filter(s => s * pxPerSec >= visible.left - 300 && s * pxPerSec <= visible.right + 300).map((s) => (
                  <div key={`sub-${s}`} className="ruler-sub-tick" style={{ left: s * pxPerSec }} />
                ))}
                {minorTicks.filter(s => s * pxPerSec >= visible.left - 300 && s * pxPerSec <= visible.right + 300).map((s) => (
                  <div
                    key={`min-${s}`}
                    className="ruler-minor-tick"
                    style={{ left: s * pxPerSec, height: 9 }}
                  />
                ))}
                {majorTicks.filter(s => s * pxPerSec >= visible.left - 300 && s * pxPerSec <= visible.right + 300).map((s) => (
                  <div key={`maj-${s}`} className="ruler-tick" style={{ left: s * pxPerSec }}>
                    {formatTimecode(s).slice(0, 5)}
                  </div>
                ))}
              </div>

              {project.tracks.map((track) => {
                const trackClips = clipsByTrack.get(track.id) ?? [];
                return (
                  <div
                    key={track.id}
                    className="track-lane"
                    onMouseDown={(e) => {
                      if (e.button !== 0 || e.target !== e.currentTarget) return;
                      setSelectedClipId(null);
                      const sec = (e.clientX - e.currentTarget.getBoundingClientRect().left) / pxPerSec;
                      liveSeek(Math.max(0, Math.min(totalDurationSec, sec)));
                    }}
                    style={{ backgroundSize: `${pxPerSec}px 100%` }}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      e.stopPropagation();
                      const rect = e.currentTarget.getBoundingClientRect();
                      const atSec = Math.max(0, (e.clientX - rect.left) / pxPerSec);
                      setContextMenu({
                        x: Math.max(12, Math.min(e.clientX, window.innerWidth - 265)),
                        y: e.clientY,
                        openUp: e.clientY > window.innerHeight * 0.52,
                        kind: "lane",
                        trackId: track.id,
                        atSec,
                      });
                    }}
                  >
                    {trackClips.map((clip) => {
                      const effSpeed = getClipEffSpeed(clip, track);
                      const effDur = getClipEffDur(clip, track);
                      const left = clip.start_sec * pxPerSec;
                      const width = Math.max(26, effDur * pxPerSec);
                      const isSel = selectedClipId === clip.id;
                      if (!isSel && (left + width < visible.left - 600 || left > visible.right + 600)) return null;
                      const fadeInPx = Math.min(width * 0.48, Math.max(0, clip.fade_in_sec * pxPerSec));
                      const fadeOutPx = Math.min(width * 0.48, Math.max(0, clip.fade_out_sec * pxPerSec));
                      const gainTopPct = Math.max(6, Math.min(92, (1 - Math.min(1.5, Math.max(0, clip.gain)) / 1.5) * 86 + 6));

                      return (
                        <div
                          key={clip.id}
                          className={`clip-block ${isSel ? "selected" : ""} ${
                            aiGlowingId === clip.id ? "ai-glow-pulse" : ""
                          }`}
                          style={{
                            left,
                            width,
                            background: `linear-gradient(180deg, ${track.color}dd 0%, ${track.color}99 100%)`,
                          }}
                          onMouseDown={(e) => {
                            if (e.button === 2) return;
                            startClipDrag(e, clip, "move");
                          }}
                          onContextMenu={(e) => {
                            e.preventDefault();
                            e.stopPropagation();
                            setSelectedClipId(clip.id);
                            setSelectedLineId(clip.line_id ?? null);
                            setInspectorTab("clip");
                            const laneEl = e.currentTarget.parentElement;
                            const atSec = laneEl
                              ? Math.max(0, (e.clientX - laneEl.getBoundingClientRect().left) / pxPerSec)
                              : clip.start_sec;
                            setContextMenu({
                              x: Math.max(12, Math.min(e.clientX, window.innerWidth - 270)),
                              y: e.clientY,
                              openUp: e.clientY > window.innerHeight * 0.52,
                              kind: "clip",
                              clipId: clip.id,
                              trackId: track.id,
                              atSec,
                            });
                          }}
                          title={`${clip.label} (音量 ${Math.round(clip.gain * 100)}% · ${effSpeed.toFixed(2)}x · 淡入 ${clip.fade_in_sec.toFixed(2)}s · 淡出 ${clip.fade_out_sec.toFixed(2)}s)\n${clip.display_text}`}
                        >
                          {/* Translucent Fade-In Ramp Overlay (synced to gain line height) */}
                          {fadeInPx > 2 && (
                            <svg
                              className="fade-overlay left"
                              width={fadeInPx}
                              height="100%"
                              viewBox="0 0 100 100"
                              preserveAspectRatio="none"
                            >
                              <polygon points={`0,0 100,0 100,${gainTopPct} 0,100`} fill="rgba(15,23,42,0.28)" />
                              <line x1="0" y1="100" x2="100" y2={gainTopPct} stroke="rgba(255,255,255,0.85)" strokeWidth="2.5" />
                            </svg>
                          )}
                          {/* Translucent Fade-Out Ramp Overlay (synced to gain line height) */}
                          {fadeOutPx > 2 && (
                            <svg
                              className="fade-overlay right"
                              width={fadeOutPx}
                              height="100%"
                              viewBox="0 0 100 100"
                              preserveAspectRatio="none"
                            >
                              <polygon points={`0,0 100,0 100,100 0,${gainTopPct}`} fill="rgba(15,23,42,0.28)" />
                              <line x1="0" y1={gainTopPct} x2="100" y2="100" stroke="rgba(255,255,255,0.85)" strokeWidth="2.5" />
                            </svg>
                          )}
                          {/* Draggable Horizontal Volume Envelope Line */}
                          <div
                            className="clip-gain-line"
                            style={{
                              top: `${gainTopPct}%`,
                              left: fadeInPx,
                              right: fadeOutPx,
                            }}
                            title={`上下拖拉調整音量（目前 ${Math.round(clip.gain * 100)}%）`}
                            onMouseDown={(e) => startFadeDrag(e, clip, "gain")}
                          />
                          {/* 2D Draggable Fade + Volume Handles (Left/Right = Fade, Up/Down = Volume) */}
                          <div
                            className={`fade-handle ${clip.fade_in_sec > 0.05 || Math.abs(clip.gain - 1.0) > 0.02 ? "active" : ""}`}
                            style={{ left: Math.max(4, fadeInPx - 5), top: `calc(${gainTopPct}% - 5.5px)` }}
                            title={`左右拉動調整淡入（${clip.fade_in_sec.toFixed(2)}s）／上下拉動調整音量（${Math.round(clip.gain * 100)}%）`}
                            onMouseDown={(e) => startFadeDrag(e, clip, "in")}
                          />
                          <div
                            className={`fade-handle ${clip.fade_out_sec > 0.05 || Math.abs(clip.gain - 1.0) > 0.02 ? "active" : ""}`}
                            style={{ right: Math.max(4, fadeOutPx - 5), top: `calc(${gainTopPct}% - 5.5px)` }}
                            title={`左右拉動調整淡出（${clip.fade_out_sec.toFixed(2)}s）／上下拉動調整音量（${Math.round(clip.gain * 100)}%）`}
                            onMouseDown={(e) => startFadeDrag(e, clip, "out")}
                          />
                          <div
                            className="trim-handle left"
                            onMouseDown={(e) => startClipDrag(e, clip, "trim-left")}
                          />
                          <div className="clip-caption">
                            {clip.label} {clip.display_text ? `· ${clip.display_text}` : ""}
                            {Math.abs(effSpeed - 1.0) > 0.01 && (
                              <span className="clip-speed-badge">{effSpeed.toFixed(2)}x</span>
                            )}
                          </div>
                          <WaveformCanvas peaks={clip.peaks} width={width} />
                          <div
                            className="trim-handle right"
                            onMouseDown={(e) => startClipDrag(e, clip, "trim-right")}
                          />
                        </div>
                      );
                    })}
                  </div>
                );
              })}

              {snapGuidePx !== null && <div className="snap-guide-line" style={{ left: snapGuidePx }} />}
              <div
                ref={playheadElRef}
                className="playhead-line"
                style={{ transform: `translate3d(${playheadSec * pxPerSec}px, 0, 0)` }}
              >
                <div className="playhead-hit" onMouseDown={startRulerScrub}><div className="playhead-cap" /></div>
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* MODAL: Project Manager (Cmd+O / Cmd+N) */}
      {activeModal === "projects" && (
        <div className="modal-backdrop" onClick={() => setActiveModal(null)}>
          <div className="glass-strong modal-box" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">
              <span>專案管理（新建／開啟／另存）</span>
              <button className="btn btn-icon" onClick={() => setActiveModal(null)}>
                <X size={14} />
              </button>
            </div>
            <div className="inspector-card">
              <div style={{ fontWeight: 700, fontSize: 13 }}>新建空白節目專案</div>
              <div style={{ display: "flex", gap: 8 }}>
                <input
                  className="text-input"
                  placeholder="輸入新專案名稱（例如：EP02｜東京咖啡館）"
                  value={newProjName}
                  onChange={(e) => setNewProjName(e.target.value)}
                />
                <button
                  className="btn btn-primary"
                  onClick={async () => {
                    const p = await invoke<Project>("new_project", {
                      name: newProjName || "未命名節目專案",
                    });
                    setProject(p);
                    setSelectedLineId(p.lines[0]?.id || null);
                    setSelectedClipId(null);
                    setNewProjName("");
                    setActiveModal(null);
                    showToast(`已建立新專案「${p.name}」`);
                  }}
                >
                  新建專案
                </button>
                <button
                  className="btn"
                  onClick={async () => {
                    const p = await invoke<Project>("save_project_as", {
                      newName: newProjName || `${project.name} (副本)`,
                    });
                    setProject(p);
                    setNewProjName("");
                    setActiveModal(null);
                    showToast(`已另存為「${p.name}」`);
                  }}
                >
                  另存目前專案
                </button>
              </div>
            </div>

            <div style={{ fontWeight: 700, fontSize: 13 }}>已有專案列表</div>
            <div style={{ display: "flex", flexDirection: "column", gap: 6, maxHeight: 260, overflowY: "auto" }}>
              {projectList.map((ps) => (
                <div
                  key={ps.id}
                  style={{
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "space-between",
                    padding: "8px 12px",
                    borderRadius: 12,
                    background: ps.id === project.id ? "var(--accent-soft)" : "var(--glass-subtle)",
                    border: "1px solid var(--glass-stroke)",
                    fontSize: 12.5,
                  }}
                >
                  <div>
                    <strong>{ps.name}</strong>
                    <div style={{ fontSize: 11, color: "var(--text-muted)" }}>
                      {ps.line_count} 句台詞 · {ps.clip_count} 個音訊片段
                    </div>
                  </div>
                  <button
                    className="btn btn-sm"
                    disabled={ps.id === project.id}
                    onClick={async () => {
                      const opened = await invoke<Project>("open_project", {
                        projectDir: ps.project_dir,
                      });
                      setProject(opened);
                      setSelectedLineId(opened.lines[0]?.id || null);
                      setSelectedClipId(null);
                      setActiveModal(null);
                      showToast(`已開啟「${opened.name}」`);
                    }}
                  >
                    {ps.id === project.id ? "使用中" : "開啟"}
                  </button>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}

      {/* MODAL: Spacious 5-Tab Paginated Sound & BGM Library with Favorites + Japan SoundEffect-Lab */}
      {activeModal === "sounds" && (() => {
        const favList = settings.favorite_sounds || [];
        const favIds = new Set(favList.map((f) => f.id));
        const filteredBuiltin = builtinSounds.filter((s) => {
          const catOk = builtinCategory === "all" || s.category === builtinCategory;
          const q = builtinFilter.trim().toLowerCase();
          const qOk = !q || s.name.toLowerCase().includes(q) || s.category.toLowerCase().includes(q);
          return catOk && qOk;
        });

        const activeList =
          soundTab === "favorites"
            ? favList
            : soundTab === "ai"
            ? aiMusicList
            : soundTab === "builtin"
            ? filteredBuiltin
            : soundTab === "jplab"
            ? jpSounds
            : soundTab === "mixkit"
            ? mixkitSounds
            : soundTab === "unminus"
            ? unminusSounds
            : soundTab === "openverse"
            ? openverseSounds
            : onlineSounds;

        const pageSize = 20;
        const totalPages = Math.max(1, Math.ceil(activeList.length / pageSize));
        const safePage = Math.min(soundPage, totalPages);
        const pageItems = activeList.slice((safePage - 1) * pageSize, safePage * pageSize);

        return (
          <div className="modal-backdrop" onClick={() => setActiveModal(null)}>
            <div className="glass-strong modal-box modal-library" onClick={(e) => e.stopPropagation()}>
              <div className="modal-header">
                <span>{t("sounds.title")}</span>
                <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                  <div style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 12 }}>
                    <span style={{ color: "var(--text-secondary)" }}>{t("sounds.insertTrack")}</span>
                    <select
                      className="select-input"
                      style={{ width: 150, padding: "4px 8px", fontSize: 12 }}
                      value={soundTargetTrackId}
                      onChange={(e) => setSoundTargetTrackId(e.target.value)}
                    >
                      {project.tracks.map((tr) => (
                        <option key={tr.id} value={tr.id}>
                          {tr.name}
                        </option>
                      ))}
                    </select>
                  </div>
                  <button className="btn btn-icon" onClick={() => setActiveModal(null)}>
                    <X size={14} />
                  </button>
                </div>
              </div>

              {/* 8 Clean Compact Source Tabs */}
              <div className="segmented-control sound-source-tabs">
                <button
                  className={`seg-btn ${soundTab === "favorites" ? "active" : ""}`}
                  onClick={() => {
                    setSoundTab("favorites");
                    setSoundPage(1);
                  }}
                >
                  <Star size={11} style={{ verticalAlign: "-1px", marginRight: 3 }} />
                  {t("sounds.tabFavorites")} ({favList.length})
                </button>
                <button
                  className={`seg-btn ${soundTab === "ai" ? "active" : ""}`}
                  onClick={() => {
                    setSoundTab("ai");
                    setSoundPage(1);
                    void loadAiMusic();
                  }}
                >
                  <Sparkles size={11} style={{ verticalAlign: "-1px", marginRight: 3 }} />
                  {t("sounds.tabAi")} ({aiMusicList.length})
                </button>
                <button
                  className={`seg-btn ${soundTab === "builtin" ? "active" : ""}`}
                  onClick={() => {
                    setSoundTab("builtin");
                    setSoundPage(1);
                  }}
                >
                  {t("sounds.tabBuiltin")} ({builtinSounds.length})
                </button>
                <button
                  className={`seg-btn ${soundTab === "jplab" ? "active" : ""}`}
                  onClick={() => {
                    setSoundTab("jplab");
                    setSoundPage(1);
                    if (jpSounds.length === 0) {
                      void loadJpSounds(jpCategory, jpQuery);
                    }
                  }}
                >
                  🇯🇵 {t("sounds.tabJpLab")}
                </button>
                <button
                  className={`seg-btn ${soundTab === "mixkit" ? "active" : ""}`}
                  onClick={() => {
                    setSoundTab("mixkit");
                    setSoundPage(1);
                    if (mixkitSounds.length === 0) {
                      void loadMixkitSounds(mixkitKind, mixkitQuery);
                    }
                  }}
                >
                  🎬 {t("sounds.tabMixkit")}
                </button>
                <button
                  className={`seg-btn ${soundTab === "unminus" ? "active" : ""}`}
                  onClick={() => {
                    setSoundTab("unminus");
                    setSoundPage(1);
                    if (unminusSounds.length === 0) {
                      void loadUnminusSounds(unminusQuery);
                    }
                  }}
                >
                  🎧 {t("sounds.tabUnminus")}
                </button>
                <button
                  className={`seg-btn ${soundTab === "openverse" ? "active" : ""}`}
                  onClick={() => {
                    setSoundTab("openverse");
                    setSoundPage(1);
                    if (openverseSounds.length === 0) {
                      void loadOpenverseSounds(openverseQuery, openverseCategory);
                    }
                  }}
                >
                  🌐 {t("sounds.tabOpenverse")}
                </button>
                <button
                  className={`seg-btn ${soundTab === "online" ? "active" : ""}`}
                  onClick={() => {
                    setSoundTab("online");
                    setSoundPage(1);
                  }}
                >
                  {t("sounds.tabFreesound")}
                </button>
              </div>

              {/* Sub-controls per tab */}
              {soundTab === "ai" && (
                <div className="ai-music-panel">
                  <div style={{ display: "flex", gap: 8, alignItems: "center", flexWrap: "wrap" }}>
                    <input
                      className="text-input"
                      style={{ flex: 1, minWidth: 260 }}
                      value={aiPrompt}
                      onChange={(e) => setAiPrompt(e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === "Enter" && !aiGenerating) void handleGenerateAiMusic();
                      }}
                      placeholder={t("sounds.aiPromptPlaceholder")}
                    />
                    <select
                      className="select-input"
                      style={{ width: 225, fontSize: 12 }}
                      value={aiModel}
                      onChange={(e) => {
                        const m = e.target.value as "lyria-3-clip-preview" | "lyria-3.5" | "elevenlabs_music_v2";
                        setAiModel(m);
                        if (m === "lyria-3-clip-preview" && Number(aiDurationSec) > 30) {
                          setAiDurationSec("30");
                        } else if (m === "lyria-3.5" && Number(aiDurationSec) === 30) {
                          setAiDurationSec("60");
                        }
                      }}
                    >
                      <option value="lyria-3-clip-preview">{t("sounds.aiModelClip")}</option>
                      <option value="lyria-3.5">{t("sounds.aiModelFull")}</option>
                      <option value="elevenlabs_music_v2">{t("sounds.aiModelElMusic")}</option>
                    </select>
                    <label style={{ display: "flex", alignItems: "center", gap: 5, fontSize: 12, color: "var(--text-secondary)" }}>
                      <span>{t("sounds.aiDurationLabel")}</span>
                      <input
                        type="number"
                        min={3}
                        max={aiModel === "lyria-3-clip-preview" ? 30 : 240}
                        step={1}
                        className="text-input"
                        style={{ width: 64, padding: "5px 8px", textAlign: "center" }}
                        value={aiDurationSec}
                        onChange={(e) => setAiDurationSec(e.target.value)}
                      />
                      <span>s</span>
                    </label>
                    <label style={{ display: "flex", alignItems: "center", gap: 5, fontSize: 12, color: "var(--text-secondary)", cursor: "pointer" }}>
                      <input
                        type="checkbox"
                        checked={aiInstrumental}
                        onChange={(e) => setAiInstrumental(e.target.checked)}
                      />
                      <span>{t("sounds.aiInstrumental")}</span>
                    </label>
                    <button
                      className="btn btn-primary"
                      disabled={aiGenerating}
                      onClick={() => void handleGenerateAiMusic()}
                    >
                      <Sparkles size={13} /> {aiGenerating ? t("sounds.aiGeneratingBtn") : t("sounds.aiGenerateBtn")}
                    </button>
                  </div>
                  <div className="tag-bar">
                    {[
                      t("sounds.aiPreset1"),
                      t("sounds.aiPreset2"),
                      t("sounds.aiPreset3"),
                      t("sounds.aiPreset4"),
                      t("sounds.aiPreset5"),
                      t("sounds.aiPreset6"),
                    ].map((preset) => (
                      <button
                        key={preset}
                        className="tag-chip"
                        onClick={() => setAiPrompt(preset)}
                      >
                        {preset}
                      </button>
                    ))}
                  </div>
                  <div style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
                    {aiModel === "elevenlabs_music_v2"
                      ? t("sounds.aiElMusicHint")
                      : t("sounds.aiHint")}
                  </div>
                </div>
              )}

              {soundTab === "builtin" && (
                <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 10, flexWrap: "wrap" }}>
                  <div className="tag-bar">
                    {[
                      { id: "all", label: t("sounds.catAll", { count: builtinSounds.length }) },
                      { id: "broadcast", label: t("sounds.catBroadcast") },
                      { id: "transition", label: t("sounds.catTransition") },
                      { id: "ui_sfx", label: t("sounds.catUiSfx") },
                      { id: "bgm", label: t("sounds.catBgm") },
                      { id: "ambience", label: t("sounds.catAmbience") },
                    ].map((cat) => (
                      <button
                        key={cat.id}
                        className={`tag-chip ${builtinCategory === cat.id ? "btn-active" : ""}`}
                        onClick={() => {
                          setBuiltinCategory(cat.id);
                          setSoundPage(1);
                        }}
                      >
                        {cat.label}
                      </button>
                    ))}
                  </div>
                  <input
                    className="text-input"
                    style={{ width: 240, padding: "5px 10px" }}
                    value={builtinFilter}
                    onChange={(e) => {
                      setBuiltinFilter(e.target.value);
                      setSoundPage(1);
                    }}
                    placeholder={t("sounds.filterBuiltin")}
                  />
                </div>
              )}

              {soundTab === "jplab" && (
                <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
                  <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 10, flexWrap: "wrap" }}>
                    <div className="tag-bar">
                      {[
                        { id: "anime", label: t("sounds.jpAnime") },
                        { id: "button", label: t("sounds.jpButton") },
                        { id: "life", label: t("sounds.jpLife") },
                        { id: "environment", label: t("sounds.jpEnv") },
                        { id: "battle", label: t("sounds.jpBattle") },
                        { id: "voice", label: t("sounds.jpVoice") },
                      ].map((cat) => (
                        <button
                          key={cat.id}
                          className={`tag-chip ${jpCategory === cat.id ? "btn-active" : ""}`}
                          onClick={() => {
                            setJpCategory(cat.id);
                            void loadJpSounds(cat.id, jpQuery);
                          }}
                        >
                          {cat.label}
                        </button>
                      ))}
                    </div>
                    <div style={{ display: "flex", gap: 6 }}>
                      <input
                        className="text-input"
                        style={{ width: 220, padding: "5px 10px" }}
                        value={jpQuery}
                        onChange={(e) => setJpQuery(e.target.value)}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") void loadJpSounds(jpCategory, jpQuery);
                        }}
                        placeholder={t("sounds.filterJp")}
                      />
                      <button
                        className="btn btn-sm btn-primary"
                        onClick={() => void loadJpSounds(jpCategory, jpQuery)}
                      >
                        <Search size={12} /> {t("common.search")}
                      </button>
                    </div>
                  </div>
                </div>
              )}

              {soundTab === "mixkit" && (
                <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
                  <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 10, flexWrap: "wrap" }}>
                    <div className="segmented-control" style={{ maxWidth: 340 }}>
                      <button
                        className={`seg-btn ${mixkitKind === "music" ? "active" : ""}`}
                        onClick={() => {
                          setMixkitKind("music");
                          setMixkitQuery("");
                          void loadMixkitSounds("music", "");
                        }}
                      >
                        {t("sounds.mixkitMusic")}
                      </button>
                      <button
                        className={`seg-btn ${mixkitKind === "sfx" ? "active" : ""}`}
                        onClick={() => {
                          setMixkitKind("sfx");
                          setMixkitQuery("");
                          void loadMixkitSounds("sfx", "");
                        }}
                      >
                        {t("sounds.mixkitSfx")}
                      </button>
                    </div>
                    <div style={{ display: "flex", gap: 6, flex: 1, minWidth: 260 }}>
                      <input
                        className="text-input"
                        value={mixkitQuery}
                        onChange={(e) => setMixkitQuery(e.target.value)}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") void loadMixkitSounds(mixkitKind, mixkitQuery);
                        }}
                        placeholder={
                          mixkitKind === "music"
                            ? "Search Mixkit BGM (e.g. piano, chill, cinematic, hip hop, acoustic, tech)..."
                            : "Search Mixkit Video SFX (e.g. whoosh, transition, pop, cinematic, applause, tech)..."
                        }
                      />
                      <button
                        className="btn btn-primary"
                        onClick={() => void loadMixkitSounds(mixkitKind, mixkitQuery)}
                      >
                        <Search size={13} /> {t("common.search")}
                      </button>
                    </div>
                  </div>
                  <div className="tag-bar">
                    {(mixkitKind === "music"
                      ? ["chill", "piano", "cinematic", "hip hop", "acoustic", "corporate", "upbeat", "ambient", "jazz", "tech"]
                      : ["whoosh", "transition", "pop", "cinematic", "applause", "bell", "click", "nature", "comedy", "tech"]
                    ).map((kw) => (
                      <button
                        key={kw}
                        className={`tag-chip ${mixkitQuery === kw ? "btn-active" : ""}`}
                        onClick={() => {
                          setMixkitQuery(kw);
                          void loadMixkitSounds(mixkitKind, kw);
                        }}
                      >
                        {kw}
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {soundTab === "unminus" && (
                <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
                  <div style={{ display: "flex", gap: 6 }}>
                    <input
                      className="text-input"
                      value={unminusQuery}
                      onChange={(e) => setUnminusQuery(e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === "Enter") void loadUnminusSounds(unminusQuery);
                      }}
                      placeholder={t("sounds.filterUnminus")}
                    />
                    <button
                      className="btn btn-primary"
                      onClick={() => void loadUnminusSounds(unminusQuery)}
                    >
                      <Search size={13} /> {t("common.search")}
                    </button>
                  </div>
                  <div className="tag-bar">
                    {["", "electronic", "chill", "ambient", "piano", "cinematic", "lofi", "pop", "beats"].map((kw) => (
                      <button
                        key={kw || "all"}
                        className={`tag-chip ${unminusQuery === kw ? "btn-active" : ""}`}
                        onClick={() => {
                          setUnminusQuery(kw);
                          void loadUnminusSounds(kw);
                        }}
                      >
                        {kw || t("sounds.unminusCurated")}
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {soundTab === "openverse" && (
                <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
                  <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 10, flexWrap: "wrap" }}>
                    <div className="segmented-control" style={{ maxWidth: 320 }}>
                      {(["all", "music", "sfx"] as const).map((cat) => (
                        <button
                          key={cat}
                          className={`seg-btn ${openverseCategory === cat ? "active" : ""}`}
                          onClick={() => {
                            setOpenverseCategory(cat);
                            void loadOpenverseSounds(openverseQuery, cat);
                          }}
                        >
                          {cat === "all"
                            ? t("sounds.ovAll")
                            : cat === "music"
                            ? t("sounds.ovMusic")
                            : t("sounds.ovSfx")}
                        </button>
                      ))}
                    </div>
                    <div style={{ display: "flex", gap: 6, flex: 1, minWidth: 260 }}>
                      <input
                        className="text-input"
                        value={openverseQuery}
                        onChange={(e) => setOpenverseQuery(e.target.value)}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") void loadOpenverseSounds(openverseQuery, openverseCategory);
                        }}
                        placeholder={t("sounds.filterOpenverse")}
                      />
                      <button
                        className="btn btn-primary"
                        onClick={() => void loadOpenverseSounds(openverseQuery, openverseCategory)}
                      >
                        <Search size={13} /> {t("common.search")}
                      </button>
                    </div>
                  </div>
                  <div className="tag-bar">
                    {["piano", "ambient", "jazz", "whoosh", "rain", "cafe", "chime", "synth", "guitar", "applause"].map((kw) => (
                      <button
                        key={kw}
                        className={`tag-chip ${openverseQuery === kw ? "btn-active" : ""}`}
                        onClick={() => {
                          setOpenverseQuery(kw);
                          void loadOpenverseSounds(kw, openverseCategory);
                        }}
                      >
                        {kw}
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {soundTab === "online" && (
                <div style={{ display: "flex", gap: 8 }}>
                  <input
                    className="text-input"
                    value={soundQuery}
                    onChange={(e) => setSoundQuery(e.target.value)}
                    placeholder="輸入英文關鍵字（如：podcast intro, whoosh, lofi chill, chime）"
                  />
                  <button
                    className="btn btn-primary"
                    onClick={async () => {
                      setBusyMsg("正在搜尋 Freesound 免費 CC0 音效...");
                      try {
                        const res = await invoke<SoundAsset[]>("search_online_sounds", {
                          query: soundQuery,
                        });
                        setOnlineSounds(res);
                        setSoundPage(1);
                        if (res.length === 0) showToast("找不到符合的 CC0 音效，請換關鍵字");
                      } catch (e) {
                        showToast(String(e));
                      } finally {
                        setBusyMsg(null);
                      }
                    }}
                  >
                    <Search size={13} /> 搜尋
                  </button>
                </div>
              )}

              {/* Spacious 2-Column Sound Cards Grid */}
              <div className="library-list">
                {pageItems.map((asset) => {
                  const isStarred = favIds.has(asset.id);
                  const isAiItem = asset.category === "ai_music" || asset.id.startsWith("ai-");
                  const isRenaming = renamingAiId === asset.id;
                  return (
                    <div key={asset.id} className="sound-card">
                      <button
                        className={`star-btn ${isStarred ? "starred" : ""}`}
                        title={isStarred ? "取消收藏" : "加入常用喜愛"}
                        onClick={() => void toggleFavoriteSound(asset)}
                      >
                        <Star size={14} fill={isStarred ? "#F59E0B" : "none"} />
                      </button>
                      <div style={{ minWidth: 0, flex: 1 }}>
                        {isRenaming ? (
                          <div style={{ display: "flex", alignItems: "center", gap: 4 }}>
                            <input
                              className="text-input"
                              style={{ padding: "3px 7px", fontSize: 12, flex: 1 }}
                              autoFocus
                              value={renamingAiText}
                              onChange={(e) => setRenamingAiText(e.target.value)}
                              onKeyDown={(e) => {
                                if (e.key === "Enter") void handleRenameAiMusic(asset.id);
                                if (e.key === "Escape") setRenamingAiId(null);
                              }}
                            />
                            <button
                              className="btn btn-sm btn-primary"
                              style={{ padding: "3px 6px" }}
                              onClick={() => void handleRenameAiMusic(asset.id)}
                            >
                              <Check size={11} />
                            </button>
                            <button
                              className="btn btn-sm"
                              style={{ padding: "3px 6px" }}
                              onClick={() => setRenamingAiId(null)}
                            >
                              <X size={11} />
                            </button>
                          </div>
                        ) : (
                          <div
                            style={{
                              fontWeight: 700,
                              whiteSpace: "nowrap",
                              overflow: "hidden",
                              textOverflow: "ellipsis",
                            }}
                            title={asset.name}
                          >
                            {asset.name}
                          </div>
                        )}
                        <div
                          style={{
                            fontSize: 11,
                            color: "var(--text-muted)",
                            whiteSpace: "nowrap",
                            overflow: "hidden",
                            textOverflow: "ellipsis",
                          }}
                          title={asset.author}
                        >
                          {asset.duration_sec.toFixed(1)}s · {asset.license} · {asset.author}
                        </div>
                      </div>
                      <div style={{ display: "flex", gap: 5, flexShrink: 0 }}>
                        {isAiItem && !isRenaming && (
                          <button
                            className="btn btn-sm"
                            style={{ padding: "4px 6px" }}
                            title={t("sounds.aiRenameBtn")}
                            onClick={() => {
                              setRenamingAiId(asset.id);
                              setRenamingAiText(asset.name);
                            }}
                          >
                            <Pencil size={11} />
                          </button>
                        )}
                        <button
                          className={`btn btn-sm ${previewingSoundId === asset.id ? "btn-active" : ""}`}
                          onClick={() => void handlePreviewSound(asset)}
                        >
                          {previewingSoundId === asset.id ? (
                            <>
                              <Pause size={11} /> {t("sounds.stopPreview")}
                            </>
                          ) : (
                            <>
                              <Play size={11} /> {t("sounds.preview")}
                            </>
                          )}
                        </button>
                        <button
                          className="btn btn-sm btn-primary"
                          onClick={() => void handleInsertSound(asset)}
                        >
                          {t("sounds.insert")}
                        </button>
                        {isAiItem && (
                          <button
                            className="btn btn-sm"
                            style={{ padding: "4px 6px" }}
                            title={t("sounds.aiDeleteBtn")}
                            onClick={() => void handleDeleteAiMusic(asset)}
                          >
                            <Trash2 size={11} />
                          </button>
                        )}
                      </div>
                    </div>
                  );
                })}
                {activeList.length === 0 && (
                  <div style={{ gridColumn: "1 / -1", fontSize: 12.5, color: "var(--text-muted)", padding: 20, textAlign: "center" }}>
                    {soundTab === "favorites"
                      ? t("sounds.emptyFav")
                      : soundTab === "ai"
                      ? t("sounds.emptyAi")
                      : soundTab === "mixkit"
                      ? "Click any tag above or search Mixkit for commercial-free Stock Music & Video SFX (zero API key)."
                      : soundTab === "online"
                      ? t("sounds.emptyFreesound")
                      : t("sounds.emptyGeneric")}
                  </div>
                )}
              </div>

              {/* Pagination Bar */}
              <div className="pagination-bar">
                <span>
                  {t("sounds.pageInfo", {
                    total: activeList.length,
                    page: safePage,
                    pages: totalPages,
                  })}
                </span>
                <div style={{ display: "flex", gap: 6 }}>
                  <button
                    className="btn btn-sm"
                    disabled={safePage <= 1}
                    onClick={() => setSoundPage((p) => Math.max(1, p - 1))}
                  >
                    {t("sounds.prevPage")}
                  </button>
                  <button
                    className="btn btn-sm"
                    disabled={safePage >= totalPages}
                    onClick={() => setSoundPage((p) => Math.min(totalPages, p + 1))}
                  >
                    {t("sounds.nextPage")}
                  </button>
                </div>
              </div>
            </div>
          </div>
        );
      })()}

      {/* MODAL: Extensible 2-Column Multi-Provider Voice Studio */}
      {activeModal === "voices" && renderVoiceStudioModal()}

      {/* MODAL: Clear 3-Mode Script Import */}
      {activeModal === "import" && (
        <ImportScriptModal
          t={t}
          importMode={importMode}
          setImportMode={setImportMode}
          importText={importText}
          setImportText={setImportText}
          placeholder={presets.scriptPlaceholder}
          onClose={() => setActiveModal(null)}
          onConfirm={async () => {
            try {
              const p = await invoke<Project>("import_script_text", {
                rawText: importText,
                mode: importMode,
              });
              setProject(p);
              setActiveModal(null);
              showToast(`Imported ${p.lines.length} lines`);
            } catch (e) {
              showToast(String(e));
            }
          }}
        />
      )}

      {/* MODAL: Cost Estimate */}
      {activeModal === "cost" && costEst && (
        <CostEstimateModal
          t={t}
          costEst={costEst}
          onClose={() => setActiveModal(null)}
          onConfirm={confirmBatchGenerate}
        />
      )}

      {/* MODAL: Tabbed macOS Preferences, About & Multi-Language Translate */}
      {activeModal === "settings" && renderSettingsModal()}
      {activeModal === "about" && renderAboutModal()}
      {activeModal === "translate" && renderTranslateModal()}

      {/* MODAL: Pronunciation Checker & Cross-Language Rules */}
      {activeModal === "pronunciation" && (
        <PronunciationModal
          t={t}
          lines={project.lines}
          rules={settings.pronunciation_rules || []}
          defaultCheckTw={locale === "zh-TW"}
          onSaveRules={async (nextRules) => {
            const nextSettings = { ...settings, pronunciation_rules: nextRules };
            setSettings(nextSettings);
            await invoke("update_settings", { settings: nextSettings }).catch(() => {});
          }}
          onApplyLinePatches={(patches) => {
            const nextLines = project.lines.map((ln) =>
              patches[ln.id] !== undefined ? { ...ln, tts_text: patches[ln.id] } : ln
            );
            void commitProject({ ...project, lines: nextLines }, true);
          }}
          onClose={() => setActiveModal(null)}
        />
      )}

      {/* MODAL: Export Master */}
      {activeModal === "export" && (
        <ExportModal
          t={t}
          exportFormat={exportFormat}
          setExportFormat={setExportFormat}
          exportLufs={exportLufs}
          setExportLufs={setExportLufs}
          voiceEnhance={voiceEnhance}
          setVoiceEnhance={setVoiceEnhance}
          sampleClipName={(() => { const speakerIds = new Set(project.tracks.filter(track => track.kind === "speaker").map(track => track.id)); return (selectedClip && speakerIds.has(selectedClip.track_id) ? selectedClip : project.clips.find(clip => speakerIds.has(clip.track_id)))?.label ?? null; })()}
          auditionMode={auditionEnhanceMode}
          auditionLoading={auditionEnhanceLoading}
          onAudition={mode => { const speakerIds = new Set(project.tracks.filter(track => track.kind === "speaker").map(track => track.id)); const clip = selectedClip && speakerIds.has(selectedClip.track_id) ? selectedClip : project.clips.find(item => speakerIds.has(item.track_id)); if (clip) void handleAuditionVoiceEnhance(clip, mode); }}
          onStopAudition={stopEnhanceAudition}
          exportSrt={exportSrt}
          setExportSrt={setExportSrt}
          srtMaxChars={srtMaxChars}
          setSrtMaxChars={setSrtMaxChars}
          srtStripPunct={srtStripPunct}
          setSrtStripPunct={setSrtStripPunct}
          exportStems={exportStems}
          setExportStems={setExportStems}
          coverImagePath={project.cover_image_path || ""}
          onPickCoverImage={async () => {
            const picked = await open({
              multiple: false,
              filters: [{ name: "Cover Image", extensions: ["jpg", "jpeg", "png"] }],
            });
            if (typeof picked === "string" && picked) {
              void commitProject({ ...project, cover_image_path: picked }, false);
            }
          }}
          onClearCoverImage={() => {
            void commitProject({ ...project, cover_image_path: null }, false);
          }}
          metaTitle={project.meta_title ?? project.name}
          setMetaTitle={(v) => void commitProject({ ...project, meta_title: v }, false)}
          metaArtist={project.meta_artist || ""}
          setMetaArtist={(v) => void commitProject({ ...project, meta_artist: v }, false)}
          metaAlbum={project.meta_album || ""}
          setMetaAlbum={(v) => void commitProject({ ...project, meta_album: v }, false)}
          metaAlbumArtist={project.meta_album_artist || ""}
          setMetaAlbumArtist={(v) => void commitProject({ ...project, meta_album_artist: v }, false)}
          metaGenre={project.meta_genre || ""}
          setMetaGenre={(v) => void commitProject({ ...project, meta_genre: v }, false)}
          metaYear={project.meta_year || ""}
          setMetaYear={(v) => void commitProject({ ...project, meta_year: v }, false)}
          metaTrack={project.meta_track || ""}
          setMetaTrack={(v) => void commitProject({ ...project, meta_track: v }, false)}
          metaComment={project.meta_comment || ""}
          setMetaComment={(v) => void commitProject({ ...project, meta_comment: v }, false)}
          onClose={() => { stopEnhanceAudition(); setActiveModal(null); }}
          onExport={() => {
            stopEnhanceAudition();
            void flushProjectSave().then(() => handleExport());
          }}
        />
      )}

      {/* Smart Upward-Flipping Liquid Glass Context Menu (Slim & Never Clipped) */}
      {contextMenu && (() => {
        const ctxClip = contextMenu.clipId
          ? project.clips.find((c) => c.id === contextMenu.clipId) || null
          : null;
        const menuPos: React.CSSProperties = contextMenu.openUp
          ? {
              left: contextMenu.x,
              bottom: Math.max(12, window.innerHeight - contextMenu.y + 4),
              maxHeight: "calc(100vh - 24px)",
              overflowY: "auto",
            }
          : {
              left: contextMenu.x,
              top: Math.max(12, contextMenu.y),
              maxHeight: "calc(100vh - 24px)",
              overflowY: "auto",
            };
        return (
          <div
            className="ctx-menu"
            style={menuPos}
            onClick={(e) => e.stopPropagation()}
            onContextMenu={(e) => e.preventDefault()}
          >
            {contextMenu.kind === "clip" && ctxClip ? (
              <>
                <button
                  className="ctx-item"
                  onClick={() => {
                    handleCopyClip(ctxClip.id);
                    setContextMenu(null);
                  }}
                >
                  <span>{t("ctx.copy")}</span>
                  <span className="ctx-kbd">{MOD_KEY}C</span>
                </button>
                <button
                  className="ctx-item"
                  onClick={() => {
                    handleCutClip(ctxClip.id);
                    setContextMenu(null);
                  }}
                >
                  <span>{t("ctx.cut")}</span>
                  <span className="ctx-kbd">{MOD_KEY}X</span>
                </button>
                <button
                  className="ctx-item"
                  onClick={() => {
                    handleDuplicateClip(ctxClip.id);
                    setContextMenu(null);
                  }}
                >
                  <span>{t("ctx.duplicate")}</span>
                  <span className="ctx-kbd">{MOD_KEY}D</span>
                </button>
                <button
                  className="ctx-item"
                  disabled={!clipboardClip}
                  onClick={() => {
                    handlePasteClip(contextMenu.trackId, contextMenu.atSec);
                    setContextMenu(null);
                  }}
                >
                  <span>{t("ctx.paste")}</span>
                  <span className="ctx-kbd">{MOD_KEY}V</span>
                </button>
                <div className="ctx-sep" />
                <div style={{ fontSize: 11, fontWeight: 700, color: "var(--text-muted)", padding: "3px 10px 0" }}>
                  {t("ctx.quickSpeed", { speed: (ctxClip.speed ?? 1.0).toFixed(2) })}
                </div>
                <div className="ctx-speed-row">
                  {[
                    { v: 0.8, l: "-20%" },
                    { v: 0.9, l: "-10%" },
                    { v: 1.0, l: "1.0x" },
                    { v: 1.1, l: "+10%" },
                    { v: 1.2, l: "+20%" },
                    { v: 1.5, l: "+50%" },
                  ].map((p) => (
                    <button
                      key={p.v}
                      className={`tag-chip ${Math.abs((ctxClip.speed ?? 1.0) - p.v) < 0.01 ? "btn-active" : ""}`}
                      onClick={() => {
                        handleSetClipSpeed(ctxClip.id, p.v);
                        setContextMenu(null);
                      }}
                    >
                      {p.l}
                    </button>
                  ))}
                </div>
                <div className="ctx-sep" />
                <button
                  className="ctx-item"
                  onClick={() => {
                    const clips = project.clips.map((c) =>
                      c.id === ctxClip.id ? { ...c, fade_in_sec: 0.3, fade_out_sec: 0.8 } : c
                    );
                    void commitProject({ ...project, clips });
                    setContextMenu(null);
                  }}
                >
                  <span>{t("ctx.smoothFade")}</span>
                </button>
                <button
                  className="ctx-item"
                  onClick={() => {
                    handleResetClipAudio(ctxClip.id);
                    setContextMenu(null);
                  }}
                >
                  <span>{t("ctx.reset")}</span>
                </button>
                <div className="ctx-sep" />
                <button
                  className="ctx-item danger"
                  onClick={() => {
                    const clips = project.clips.filter((c) => c.id !== ctxClip.id);
                    setSelectedClipId(null);
                    void commitProject({ ...project, clips });
                    setContextMenu(null);
                  }}
                >
                  <span>{t("ctx.delete")}</span>
                  <span className="ctx-kbd">⌫</span>
                </button>
              </>
            ) : (
              <>
                <button
                  className="ctx-item"
                  disabled={!clipboardClip}
                  onClick={() => {
                    handlePasteClip(contextMenu.trackId, contextMenu.atSec);
                    setContextMenu(null);
                  }}
                >
                  <span>{t("ctx.pasteHere", { time: formatTimecode(contextMenu.atSec) })}</span>
                  <span className="ctx-kbd">{MOD_KEY}V</span>
                </button>
                <button
                  className="ctx-item"
                  onClick={() => {
                    setPlayheadSec(contextMenu.atSec);
                    setSoundTargetTrackId(contextMenu.trackId);
                    setActiveModal("sounds");
                    setContextMenu(null);
                  }}
                >
                  <span>{t("ctx.insertSoundHere")}</span>
                  <span className="ctx-kbd">{MOD_KEY}K</span>
                </button>
                <button
                  className="ctx-item"
                  onClick={() => {
                    setPlayheadSec(contextMenu.atSec);
                    setContextMenu(null);
                    void handleAddLocalAudio(contextMenu.trackId);
                  }}
                >
                  <span>{t("ctx.importLocalHere")}</span>
                </button>
              </>
            )}
          </div>
        );
      })()}

      {aiCoPilotBanner && (
        <div className="glass-strong ai-copilot-pill">
          <Sparkles size={13} color="var(--accent)" />
          <span className="ai-copilot-tag">AI Co-Pilot</span>
          <span className="ai-copilot-dot">·</span>
          <span>{aiCoPilotBanner}</span>
        </div>
      )}

      {renderUpdateBanner()}

      {(clipDragHud || busyMsg || toast) && (
        <div className="glass-strong status-toast">
          {clipDragHud ? `🎚️ ${clipDragHud}` : busyMsg ? `⏳ ${busyMsg}` : toast}
        </div>
      )}
    </div>
  );
}
