import type { LocaleCode } from "./index";

export interface LocalePresets {
  auditionSample: string;
  scriptPlaceholder: string;
  tagGroupLabels: [string, string, string, string];
  universalStyles: { label: string; value: string }[];
  buildUniversalAiPrompt: (mcpServerUrl: string) => string;
}

export const LOCALE_PRESETS: Record<LocaleCode, LocalePresets> = {
  "zh-TW": {
    auditionSample: "歡迎收聽 HelioVox！這是一段台灣中文的自然語音測試。",
    scriptPlaceholder: "Austin：歡迎收聽今天的節目！\nMia：哈囉大家好，今天要聊什麼主題呢？",
    tagGroupLabels: ["笑聲", "停頓與呼吸", "情緒反應", "喉嚨與聲量"],
    universalStyles: [
      { label: "溫暖親切主持", value: "溫暖、輕鬆微笑的自然 Podcast 主持人語氣" },
      { label: "新聞專業播報", value: "清晰沉穩、節奏俐落的新聞主播語氣" },
      { label: "故事說書沉浸", value: "帶有畫面感、娓娓道來的說書人敘事口吻" },
      { label: "興奮分享安利", value: "充滿熱情、語速略快、眼睛發亮地分享" },
      { label: "神秘低語懸疑", value: "壓低音量、帶點神秘與懸念感地慢慢說" },
      { label: "輕鬆幽默吐槽", value: "帶著笑意與一點無奈地輕鬆吐槽" },
      { label: "冷靜理性教學", value: "條理分明、耐心中性的教學解說語氣" },
      { label: "真誠感性收尾", value: "柔和放慢語速、真誠溫暖地向聽眾道謝" },
    ],
    buildUniversalAiPrompt: (url) =>
      `你現在已連接到我電腦上的原生 macOS 多軌 AI 語音與 Podcast 廣播製作工作室「HelioVox」（透過 heliovox MCP 伺服器，位址 ${url}）。
請先呼叫 \`heliovox_capabilities\` 與 \`heliovox_project_get\` 了解全部 36 項操作工具與目前專案狀態。
協作規範：
1. \`display_text\` 保持乾淨正確（匯出 SRT 字幕用），不要放動作標籤；
2. 官方 25 種人聲動作標籤（如 <chuckle>、<short pause>、<breath>、<sigh>）請插在 \`tts_text\`；
3. 整句情緒與語速寫在 \`style\`（導演語氣）；
4. 批次生成語音前請先呼叫 \`heliovox_tts_estimate\` 回報預估費用，確認後再生成；
5. 需要免費片頭／BGM／剪輯音效時，可用 \`heliovox_sounds_builtin\`、\`heliovox_sounds_browse_jp\`（日本効果音ラボ）或 \`heliovox_sounds_search_mixkit\`（Mixkit 影視配樂與音效，均免 API Key）。`,
  },
  "zh-CN": {
    auditionSample: "欢迎收听 HelioVox！这是一段自然流畅的中文播客语音测试。",
    scriptPlaceholder: "主播：欢迎收听今天的节目！\n嘉宾：大家好，今天我们要聊什么话题？",
    tagGroupLabels: ["笑声", "停顿与呼吸", "情绪反应", "喉咙与音量"],
    universalStyles: [
      { label: "温暖亲切主持", value: "温暖、轻松微笑的自然播客主持人语气" },
      { label: "新闻专业播报", value: "清晰沉稳、节奏利落的新闻主播语气" },
      { label: "故事说书沉浸", value: "富有画面感、娓娓道来的叙事口吻" },
      { label: "兴奋热情分享", value: "充满热情、语速略快地兴奋分享" },
      { label: "神秘低语悬疑", value: "压低音量、带着神秘与悬念感慢慢说" },
      { label: "轻松幽默吐槽", value: "带着笑意轻松调侃" },
      { label: "冷静理性教学", value: "条理清晰、耐心中性的教学解说语气" },
      { label: "真诚感性收尾", value: "柔和放慢语速、真诚温暖地向听众道谢" },
    ],
    buildUniversalAiPrompt: (url) =>
      `你现在已连接到我电脑上的原生 macOS 多轨 AI 语音与播客工作室「HelioVox」（MCP 地址 ${url}）。
请先调用 \`heliovox_capabilities\` 与 \`heliovox_project_get\` 了解全部 36 项工具与当前项目状态。
请严格保持 \`display_text\` 为干净字幕，将官方 25 种动作标签放入 \`tts_text\`，整句情绪写入 \`style\`；批量生成前请先调用 \`heliovox_tts_estimate\` 汇报预估费用；免费配乐与音效可使用 \`heliovox_sounds_builtin\`、\`heliovox_sounds_browse_jp\` 或 \`heliovox_sounds_search_mixkit\`。`,
  },
  en: {
    auditionSample: "Welcome to HelioVox! This is a natural studio podcast voice audition.",
    scriptPlaceholder: "Alex: Welcome back to the show!\nSam: Great to be here — what are we diving into today?",
    tagGroupLabels: ["Laughter", "Pauses & Breath", "Reactions", "Throat & Volume"],
    universalStyles: [
      { label: "Warm Podcast Host", value: "Warm, relaxed, smiling conversational podcast host tone" },
      { label: "News Anchor", value: "Clear, composed, crisp broadcast news anchor delivery" },
      { label: "Storyteller", value: "Immersive, vivid, unhurried documentary storytelling tone" },
      { label: "Excited & Upbeat", value: "Energetic, enthusiastic, slightly faster pacing with excitement" },
      { label: "Mysterious Whisper", value: "Low, intimate, suspenseful whisper with dramatic pauses" },
      { label: "Playful & Witty", value: "Lighthearted, amused, witty banter with a subtle smile" },
      { label: "Calm Explainer", value: "Structured, patient, clear educational tutorial tone" },
      { label: "Heartfelt Outro", value: "Gentle, slower, sincere closing thank-you to listeners" },
    ],
    buildUniversalAiPrompt: (url) =>
      `You are connected to HelioVox (native macOS multi-track AI voice & podcast studio) via the heliovox MCP server (${url}).
Call \`heliovox_capabilities\` and \`heliovox_project_get\` first to inspect all 36 tools and the live project.
Rules:
1. Keep \`display_text\` clean for SRT subtitles (no vocal tags);
2. Place official Gemini inline vocal tags (<chuckle>, <short pause>, <breath>, etc.) inside \`tts_text\`;
3. Put whole-line acting direction in \`style\`;
4. Always call \`heliovox_tts_estimate\` before batch TTS generation;
5. For royalty-free music & video SFX (zero API key), use \`heliovox_sounds_builtin\`, \`heliovox_sounds_search_mixkit\`, or \`heliovox_sounds_browse_jp\`.`,
  },
  ja: {
    auditionSample: "HelioVoxへようこそ！こちらは自然なポッドキャスト音声の試聴テストです。",
    scriptPlaceholder: "健太：こんにちは！今日も番組をお聴きいただきありがとうございます。\n美咲：よろしくお願いします！今日のテーマは何ですか？",
    tagGroupLabels: ["笑い声", "間・呼吸", "感情リアクション", "喉・声量"],
    universalStyles: [
      { label: "温かい司会トーク", value: "温かくリラックスした笑顔のポッドキャスト司会トーン" },
      { label: "ニュース報道調", value: "明瞭で落ち着いたテンポの良いニュースキャスター調" },
      { label: "物語ナレーション", value: "情景が浮かぶような落ち着いた語り口のナレーション" },
      { label: "ワクワク熱量高め", value: "熱意にあふれ、少しテンポ良く楽しそうに話す" },
      { label: "ミステリアス囁き", value: "声量を落とし、少し神秘的で緊張感のある語り口" },
      { label: "軽快なツッコミ", value: "笑いを含みながら軽やかにユーモラスに話す" },
      { label: "丁寧な解説トーン", value: "論理的で分かりやすく丁寧な解説・チュートリアル調" },
      { label: "心を込めたエンディング", value: "優しくゆっくりとリスナーに感謝を伝える締めくくり" },
    ],
    buildUniversalAiPrompt: (url) =>
      `あなたはネイティブ macOS ポッドキャスト制作スタジオ「HelioVox」に MCP 経由（${url}）で接続されています。
まず \`heliovox_capabilities\` と \`heliovox_project_get\` を呼び出して全36ツールと現在のプロジェクトを確認してください。
ルール：字幕用の \`display_text\` は綺麗に保ち、公式25種の動作タグ（<chuckle> や <short pause> 等）は \`tts_text\` に、文全体の演出は \`style\` に記入してください。一括生成前に必ず \`heliovox_tts_estimate\` で概算費用を確認し、無料BGM・効果音は \`heliovox_sounds_builtin\`、\`heliovox_sounds_browse_jp\`（効果音ラボ）、\`heliovox_sounds_search_mixkit\` を活用してください。`,
  },
  ko: {
    auditionSample: "HelioVox에 오신 것을 환영합니다! 자연스러운 팟캐스트 음성 테스트입니다.",
    scriptPlaceholder: "민수: 안녕하세요! 오늘도 방송을 찾아주셔서 감사합니다.\n지은: 반가워요! 오늘은 어떤 이야기를 나눠볼까요?",
    tagGroupLabels: ["웃음소리", "멈춤·호흡", "감정 반응", "목소리·성량"],
    universalStyles: [
      { label: "따뜻한 진행자", value: "따뜻하고 편안하게 미소 짓는 자연스러운 팟캐스트 진행자 톤" },
      { label: "뉴스 아나운서", value: "명확하고 차분하며 또렷한 방송 뉴스 아나운서 톤" },
      { label: "스토리텔링 내레이션", value: "장면이 그려지듯 몰입감 있게 들려주는 스토리텔러 톤" },
      { label: "신나는 추천/공유", value: "열정적이고 생동감 있게 약간 빠른 속도로 말하기" },
      { label: "미스터리 속삭임", value: "목소리를 낮추고 긴장감과 신비감을 담아 천천히 말하기" },
      { label: "유쾌한 농담 톤", value: "웃음기를 머금고 가볍고 재치 있게 말하기" },
      { label: "차분한 강의/설명", value: "체계적이고 친절한 교육·튜토리얼 설명 톤" },
      { label: "진심 어린 마무리", value: "부드럽고 천천히 청취자에게 감사를 전하는 마무리" },
    ],
    buildUniversalAiPrompt: (url) =>
      `당신은 네이티브 macOS 팟캐스트 제작 스튜디오 'HelioVox'에 MCP(${url})로 연결되어 있습니다.
먼저 \`heliovox_capabilities\`와 \`heliovox_project_get\`을 호출해 36개 도구와 현재 프로젝트 상태를 확인하세요.
규칙: 자막용 \`display_text\`는 깔끔하게 유지하고, 공식 25종 보컬 태그는 \`tts_text\`에, 문장 전체 연출은 \`style\`에 작성하세요. 일괄 생성 전 반드시 \`heliovox_tts_estimate\`로 예상 비용을 확인하고, 무료 BGM/효과음은 \`heliovox_sounds_builtin\`, \`heliovox_sounds_search_mixkit\`, \`heliovox_sounds_browse_jp\`를 사용하세요.`,
  },
  es: {
    auditionSample: "¡Bienvenido a HelioVox! Esta es una prueba de voz natural para pódcast.",
    scriptPlaceholder: "Carlos: ¡Bienvenidos de nuevo al programa!\nLucía: ¡Hola a todos! ¿De qué tema vamos a hablar hoy?",
    tagGroupLabels: ["Risas", "Pausas y respiración", "Reacciones", "Voz y volumen"],
    universalStyles: [
      { label: "Presentador cálido", value: "Tono cálido, relajado y amigable de presentador de pódcast" },
      { label: "Locutor de noticias", value: "Voz clara, firme y profesional de informativo" },
      { label: "Narrador de historias", value: "Narración envolvente, pausada y evocadora tipo documental" },
      { label: "Entusiasta y dinámico", value: "Lleno de energía, entusiasmo y ritmo ágil" },
      { label: "Susurro misterioso", value: "Volumen bajo, tono íntimo y misterioso con pausas" },
      { label: "Divertido e irónico", value: "Tono ligero, ingenioso y con una sonrisa sutil" },
      { label: "Explicación clara", value: "Ritmo sereno, ordenado y didáctico para tutoriales" },
      { label: "Despedida sincera", value: "Suave, pausado y agradecido para cerrar el episodio" },
    ],
    buildUniversalAiPrompt: (url) =>
      `Estás conectado al estudio nativo de macOS «HelioVox» mediante el servidor MCP (${url}).
Llama primero a \`heliovox_capabilities\` y \`heliovox_project_get\` para conocer las 36 herramientas y el proyecto activo.
Reglas: mantén \`display_text\` limpio para subtítulos SRT; inserta las 25 etiquetas vocales oficiales en \`tts_text\`; escribe el tono general en \`style\`; consulta \`heliovox_tts_estimate\` antes de generar en lote; usa \`heliovox_sounds_builtin\`, \`heliovox_sounds_search_mixkit\` o \`heliovox_sounds_browse_jp\` para música y SFX gratuitos sin API Key.`,
  },
  fr: {
    auditionSample: "Bienvenue sur HelioVox ! Voici un essai vocal naturel pour votre podcast.",
    scriptPlaceholder: "Lucas : Bienvenue dans l'émission !\nCamille : Ravi d'être là ! De quoi parle-t-on aujourd'hui ?",
    tagGroupLabels: ["Rires", "Pauses & souffle", "Réactions", "Voix & volume"],
    universalStyles: [
      { label: "Animateur chaleureux", value: "Ton chaleureux, détendu et souriant d'animateur de podcast" },
      { label: "Journaliste radio", value: "Voix claire, posée et dynamique de présentateur d'actualités" },
      { label: "Conteur immersif", value: "Narration posée, imagée et captivante façon documentaire" },
      { label: "Enthousiaste", value: "Plein d'énergie, enthousiaste et rythme légèrement soutenu" },
      { label: "Chuchotement mystérieux", value: "Voix basse, intime et pleine de suspense avec des pauses" },
      { label: "Taquin et léger", value: "Ton léger, amusé et plein d'esprit avec un léger sourire" },
      { label: "Explication posée", value: "Ton clair, structuré et pédagogue pour un tutoriel" },
      { label: "Conclusion sincère", value: "Doux, plus lent et reconnaissant pour remercier les auditeurs" },
    ],
    buildUniversalAiPrompt: (url) =>
      `Vous êtes connecté au studio natif macOS « HelioVox » via le serveur MCP (${url}).
Appelez d'abord \`heliovox_capabilities\` et \`heliovox_project_get\` pour découvrir les 36 outils et le projet actif.
Règles : gardez \`display_text\` propre pour les sous-titres SRT ; placez les 25 balises vocales officielles dans \`tts_text\` ; indiquez le ton global dans \`style\` ; appelez \`heliovox_tts_estimate\` avant toute génération en lot ; utilisez \`heliovox_sounds_builtin\`, \`heliovox_sounds_search_mixkit\` ou \`heliovox_sounds_browse_jp\` pour les musiques et SFX gratuits sans clé API.`,
  },
};
