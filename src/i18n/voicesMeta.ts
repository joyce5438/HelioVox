export interface VoiceMeta {
  name: string;
  gender: "female" | "male";
  langTag: string; // e.g. "24+ Langs", "Multi · ZH/EN/JA", "ZH · Multi", "EN"
  langGroup: "multi" | "zh" | "en";
  descEn: string;
  descZh: string;
}

export const GEMINI_24_LANGS_TOOLTIP =
  "English, Mandarin (ZH-TW / ZH-CN), Japanese, Korean, Spanish, French, German, Italian, Portuguese, Thai, Vietnamese, Indonesian, Hindi, Arabic, Russian, Dutch, Polish, Turkish, Swedish, Ukrainian, Romanian, Tamil, Bengali, Marathi";

export const DEFAULT_FAV_GEMINI_VOICES = ["Puck", "Kore", "Zephyr", "Charon"];
export const DEFAULT_FAV_SEED_VOICES = [
  "zh_female_vv_uranus_bigtts",
  "multi_female_sarah_v3_uranus_bigtts",
  "multi_male_alex_v3_uranus_bigtts",
  "zh_male_taocheng_uranus_bigtts",
];
export const DEFAULT_FAV_FISH_VOICES = [
  "default",
  "933563129e564b19a115bedd57b7406a",
  "802e3bc2b27e49c2995d23ef70e6ac89",
  "7f92f8afb8ec43bf81429cc1c9199cb1",
];
export const DEFAULT_FAV_ELEVENLABS_VOICES = [
  "EXAVITQu4vr4xnSDxMaL",
  "21m00Tcm4TlvDq8ikWAM",
  "JBFqnCBsd6RMkjVDRZzb",
  "pNInz6obpgDQGcFmaJgB",
];

export const GEMINI_VOICE_META: Record<string, VoiceMeta> = {
  Zephyr: { name: "Zephyr", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Bright & Lively", descZh: "明亮活潑" },
  Puck: { name: "Puck", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Upbeat & Natural", descZh: "自然開朗" },
  Charon: { name: "Charon", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Calm & Informative", descZh: "沉穩知性" },
  Kore: { name: "Kore", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Firm & Clear", descZh: "堅定清晰" },
  Fenrir: { name: "Fenrir", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Excitable & Energetic", descZh: "熱情充沛" },
  Leda: { name: "Leda", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Youthful & Breezy", descZh: "年輕輕快" },
  Orus: { name: "Orus", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Firm & Grounded", descZh: "理性穩重" },
  Aoede: { name: "Aoede", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Soft & Breezy", descZh: "柔和自然" },
  Callirrhoe: { name: "Callirrhoe", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Easy-going & Relaxed", descZh: "隨性輕鬆" },
  Autonoe: { name: "Autonoe", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Bright & Crisp", descZh: "明朗爽快" },
  Enceladus: { name: "Enceladus", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Breathy & Warm", descZh: "氣音感性" },
  Iapetus: { name: "Iapetus", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Clear & Articulate", descZh: "咬字清晰" },
  Umbriel: { name: "Umbriel", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Easy-going & Poised", descZh: "從容自在" },
  Algieba: { name: "Algieba", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Smooth & Fluid", descZh: "滑順流暢" },
  Despina: { name: "Despina", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Smooth & Warm", descZh: "溫潤流暢" },
  Erinome: { name: "Erinome", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Clear & Direct", descZh: "乾淨俐落" },
  Algenib: { name: "Algenib", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Gravelly & Deep", descZh: "沙啞磁性" },
  Rasalgethi: { name: "Rasalgethi", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Informative Explainer", descZh: "資訊解說" },
  Laomedeia: { name: "Laomedeia", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Upbeat & Cheerful", descZh: "樂觀上揚" },
  Achernar: { name: "Achernar", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Soft & Delicate", descZh: "輕柔細膩" },
  Alnilam: { name: "Alnilam", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Firm & Authoritative", descZh: "堅定有力" },
  Schedar: { name: "Schedar", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Even & Balanced", descZh: "平穩均勻" },
  Gacrux: { name: "Gacrux", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Mature & Steady", descZh: "成熟穩健" },
  Pulcherrima: { name: "Pulcherrima", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Forward & Crisp", descZh: "直接明快" },
  Achird: { name: "Achird", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Friendly & Approachable", descZh: "友善親切" },
  Zubenelgenubi: { name: "Zubenelgenubi", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Casual Conversational", descZh: "輕鬆口語" },
  Vindemiatrix: { name: "Vindemiatrix", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Gentle & Graceful", descZh: "溫和優雅" },
  Sadachbia: { name: "Sadachbia", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Lively & Expressive", descZh: "生動活潑" },
  Sadaltager: { name: "Sadaltager", gender: "male", langTag: "24+ Langs", langGroup: "multi", descEn: "Knowledgeable & Calm", descZh: "博學沉穩" },
  Sulafat: { name: "Sulafat", gender: "female", langTag: "24+ Langs", langGroup: "multi", descEn: "Warm & Comforting", descZh: "溫暖包覆" },
};

export const SEED_VOICE_META: Record<string, VoiceMeta> = {
  // Seed TTS 2.0 / 3.0 Universal Multilingual & Role Voices (uranus_bigtts)
  zh_female_vv_uranus_bigtts: { name: "Vivi", gender: "female", langTag: "Multi · ZH/EN/JA/ES", langGroup: "multi", descEn: "Natural Multilingual Host", descZh: "自然多語播客女聲" },
  multi_female_sarah_v3_uranus_bigtts: { name: "Sarah", gender: "female", langTag: "Multi · 100+", langGroup: "multi", descEn: "Expressive Global Female", descZh: "高表現力國際多語女聲" },
  multi_male_alex_v3_uranus_bigtts: { name: "Alex", gender: "male", langTag: "Multi · 100+", langGroup: "multi", descEn: "Warm Global Broadcast", descZh: "溫潤國際廣播男聲" },
  zh_female_xiaohe_uranus_bigtts: { name: "Xiaohe", gender: "female", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Friendly & Conversational", descZh: "親切自然對話女聲" },
  zh_male_taocheng_uranus_bigtts: { name: "Xiaotian", gender: "male", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Warm Podcast Host", descZh: "溫潤自然播客男聲" },
  zh_male_m191_uranus_bigtts: { name: "Yunzhou", gender: "male", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Deep Calm Storyteller", descZh: "沉穩敘事說書男聲" },
  zh_male_liufei_uranus_bigtts: { name: "Felix", gender: "male", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Energetic & Bold", descZh: "陽光活力男聲" },
  zh_female_sophie_uranus_bigtts: { name: "Sophie 2.0", gender: "female", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Charming & Elegant", descZh: "魅力優雅女聲" },
  zh_female_qingxinnvsheng_uranus_bigtts: { name: "Celeste", gender: "female", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Fresh & Gentle", descZh: "清新柔美女聲" },
  zh_female_cancan_uranus_bigtts: { name: "Cancan", gender: "female", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Intellectual & Poised", descZh: "知性端莊女聲" },
  zh_female_sajiaoxuemei_uranus_bigtts: { name: "Xuemei", gender: "female", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Playful & Sweet", descZh: "甜美嬌俏女聲" },
  zh_female_tianmeixiaoyuan_uranus_bigtts: { name: "Xiaoyuan", gender: "female", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Sweet & Cheerful", descZh: "甜美開朗女聲" },
  zh_female_tianmeitaozi_uranus_bigtts: { name: "Peach", gender: "female", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Bright & Sweet", descZh: "元氣甜美桃子" },
  zh_female_shuangkuaisisi_uranus_bigtts: { name: "Sisi 2.0", gender: "female", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Crisp & Lively", descZh: "爽快俐落女聲" },
  zh_female_linjianvhai_uranus_bigtts: { name: "Linjia", gender: "female", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Warm Girl Next Door", descZh: "鄰家女孩女聲" },
  zh_female_peiqi_uranus_bigtts: { name: "Peppa", gender: "female", langTag: "Multi · Role", langGroup: "multi", descEn: "Playful Character", descZh: "俏皮卡通角色音" },
  zh_male_shaonianzixin_uranus_bigtts: { name: "Brayan", gender: "male", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Youthful & Fresh", descZh: "清新少年男聲" },
  zh_male_ruyayichen_uranus_bigtts: { name: "Yichen", gender: "male", langTag: "Multi · ZH/EN", langGroup: "multi", descEn: "Refined & Literary", descZh: "儒雅旁白男聲" },
  en_female_stokie_uranus_bigtts: { name: "Stokie", gender: "female", langTag: "EN · US", langGroup: "en", descEn: "Trendy & Casual", descZh: "自然時尚美式女聲" },
  en_female_dacey_uranus_bigtts: { name: "Dacey 2.0", gender: "female", langTag: "EN · US", langGroup: "en", descEn: "Warm & Engaging", descZh: "溫暖親和美式女聲" },
  en_male_tim_uranus_bigtts: { name: "Tim", gender: "male", langTag: "EN · US", langGroup: "en", descEn: "Clear Studio US Male", descZh: "清晰美式播音男聲" },
  en_female_allison_uranus_bigtts: { name: "Allison", gender: "female", langTag: "EN · US", langGroup: "en", descEn: "Crisp & Articulate", descZh: "俐落清晰美式女聲" },
  en_female_brittney_uranus_bigtts: { name: "Brittney", gender: "female", langTag: "EN · US", langGroup: "en", descEn: "Upbeat & Modern", descZh: "輕快現代美式女聲" },
  "en_female_authoritative-british_uranus_bigtts": { name: "Victoria", gender: "female", langTag: "EN · UK", langGroup: "en", descEn: "Authoritative British", descZh: "權威英式新聞女聲" },
  // Seed TTS 1.0 Emotional, English & Multilingual Voices
  en_female_candice_emo_v2_mars_bigtts: { name: "Candice", gender: "female", langTag: "EN · US · Emo", langGroup: "en", descEn: "Warm Emotional", descZh: "溫暖情感美式女聲" },
  en_female_skye_emo_v2_mars_bigtts: { name: "Serena", gender: "female", langTag: "EN · US · Emo", langGroup: "en", descEn: "Vivid Emotional", descZh: "生動情感美式女聲" },
  en_male_glen_emo_v2_mars_bigtts: { name: "Glen", gender: "male", langTag: "EN · US · Emo", langGroup: "en", descEn: "Clear Emotional", descZh: "清晰情感美式男聲" },
  en_male_sylus_emo_v2_mars_bigtts: { name: "Sylus", gender: "male", langTag: "EN · US · Emo", langGroup: "en", descEn: "Deep Authoritative", descZh: "低沉權威美式男聲" },
  en_male_corey_emo_v2_mars_bigtts: { name: "Corey", gender: "male", langTag: "EN · UK · Emo", langGroup: "en", descEn: "Clear British", descZh: "清晰情感英式男聲" },
  en_female_nadia_tips_emo_v2_mars_bigtts: { name: "Nadia", gender: "female", langTag: "EN · UK · Emo", langGroup: "en", descEn: "Sweet British", descZh: "甜美情感英式女聲" },
  en_female_lauren_moon_bigtts: { name: "Lauren", gender: "female", langTag: "EN · US", langGroup: "en", descEn: "Warm Documentary Narrator", descZh: "溫暖美式紀錄片女聲" },
  en_male_campaign_jamal_moon_bigtts: { name: "Jamal", gender: "male", langTag: "EN · US", langGroup: "en", descEn: "Energetic Announcer", descZh: "熱血播報美式男聲" },
  en_male_smith_mars_bigtts: { name: "Smith", gender: "male", langTag: "EN · UK", langGroup: "en", descEn: "Refined British Male", descZh: "優雅英式紳士男聲" },
  zh_female_shuangkuaisisi_moon_bigtts: { name: "Sisi", gender: "female", langTag: "ZH · EN", langGroup: "zh", descEn: "Lively & Upbeat", descZh: "爽快活潑俐落女聲" },
  zh_male_wennuanahu_moon_bigtts: { name: "Ahu", gender: "male", langTag: "ZH · EN", langGroup: "zh", descEn: "Sunny & Approachable", descZh: "陽光溫暖親切男聲" },
  zh_male_jingqiangkun_moon_bigtts: { name: "Kun", gender: "male", langTag: "ZH", langGroup: "zh", descEn: "Expressive Colloquial", descZh: "特色京味口語男聲" },
  multi_female_sophie_conversation_moon_bigtts: { name: "Sophie", gender: "female", langTag: "Multi · EN/FR/ES", langGroup: "multi", descEn: "Natural Multilingual Chat", descZh: "自然歐美多語對談女聲" },
  multi_female_maomao_conversation_wvae_bigtts: { name: "Maomao", gender: "female", langTag: "Multi · ZH/JA", langGroup: "multi", descEn: "Youthful & Playful", descZh: "元氣輕快雙語女聲" },
  multi_male_wanqudashu_moon_bigtts: { name: "Wanqu", gender: "male", langTag: "ZH · Multi", langGroup: "zh", descEn: "Mature & Charismatic", descZh: "成熟磁性大叔男聲" },
  en_female_dacey_conversation_wvae_bigtts: { name: "Dacey", gender: "female", langTag: "EN · US", langGroup: "en", descEn: "Conversational US Female", descZh: "美式口語自然女聲" },
};

export const FISH_VOICE_META: Record<string, VoiceMeta> = {
  default: { name: "S3 Pro Default", gender: "female", langTag: "68 Langs · Free", langGroup: "multi", descEn: "Adaptive Multilingual Voice", descZh: "官方預設多語聲線" },
  "933563129e564b19a115bedd57b7406a": { name: "Sarah (Fish)", gender: "female", langTag: "EN · Multi", langGroup: "en", descEn: "Warm Conversational Female", descZh: "溫暖自然美式女聲" },
  "802e3bc2b27e49c2995d23ef70e6ac89": { name: "Energetic Male", gender: "male", langTag: "EN · Multi", langGroup: "en", descEn: "Dynamic Studio Host", descZh: "活力播客男聲" },
  "54e3a85ac9594ffa83264b8a494b901b": { name: "SpongeBob Style", gender: "male", langTag: "EN · Role", langGroup: "en", descEn: "Playful Cartoon Character", descZh: "趣味卡通角色音" },
  "7f92f8afb8ec43bf81429cc1c9199cb1": { name: "AD Host (ZH)", gender: "male", langTag: "ZH · Multi", langGroup: "zh", descEn: "Crisp Broadcast Narrator", descZh: "磁性專業播報男聲" },
  "e58b0d7efca34eb38d5c4985e378abcb": { name: "Gentle Narrator", gender: "female", langTag: "ZH · Multi", langGroup: "zh", descEn: "Soft Audiobook Female", descZh: "溫柔有聲書女聲" },
};

export const ELEVENLABS_VOICE_META: Record<string, VoiceMeta> = {
  EXAVITQu4vr4xnSDxMaL: { name: "Sarah", gender: "female", langTag: "70+ Langs", langGroup: "multi", descEn: "Warm Professional Narration", descZh: "溫潤專業敘事" },
  "21m00Tcm4TlvDq8ikWAM": { name: "Rachel", gender: "female", langTag: "70+ Langs", langGroup: "multi", descEn: "Natural Clear Voiceover", descZh: "自然清晰旁白" },
  Xb7hH8MSUJpSbSDYk0k2: { name: "Alice", gender: "female", langTag: "70+ Langs", langGroup: "multi", descEn: "Confident British News", descZh: "自信知性英式" },
  cgSgspJ2msm6clMCkdW9: { name: "Jessica", gender: "female", langTag: "70+ Langs", langGroup: "multi", descEn: "Expressive & Playful", descZh: "活潑表現力強" },
  XrExE9yKIg1WjnnlVkGX: { name: "Matilda", gender: "female", langTag: "70+ Langs", langGroup: "multi", descEn: "Warm Storyteller", descZh: "溫暖說書人" },
  FGY2WhTYpPnrIDTdsKH5: { name: "Laura", gender: "female", langTag: "70+ Langs", langGroup: "multi", descEn: "Upbeat Conversational", descZh: "輕快親切對話" },
  JBFqnCBsd6RMkjVDRZzb: { name: "George", gender: "male", langTag: "70+ Langs", langGroup: "multi", descEn: "Warm British Storyteller", descZh: "沉穩磁性說書" },
  pNInz6obpgDQGcFmaJgB: { name: "Adam", gender: "male", langTag: "70+ Langs", langGroup: "multi", descEn: "Deep Broadcast Anchor", descZh: "厚實新聞播報" },
  onwK4e9ZLuTAKqWW03F9: { name: "Daniel", gender: "male", langTag: "70+ Langs", langGroup: "multi", descEn: "Authoritative British Host", descZh: "權威英式主播" },
  iP95p4xoKVk53GoZ742B: { name: "Chris", gender: "male", langTag: "70+ Langs", langGroup: "multi", descEn: "Casual Natural Chat", descZh: "隨性自然聊天" },
  nPczCjzI2devNBz1zQrb: { name: "Brian", gender: "male", langTag: "70+ Langs", langGroup: "multi", descEn: "Deep Documentary Narrator", descZh: "溫暖深沉紀錄片" },
  cjVigY5qzO86Huf0OWal: { name: "Eric", gender: "male", langTag: "70+ Langs", langGroup: "multi", descEn: "Friendly Business Host", descZh: "友善穩重商務" },
};

export function getVoiceMeta(
  voiceId: string,
  fallbackName: string,
  provider: "gemini" | "seed" | "fish" | "elevenlabs",
  locale: string
): { name: string; genderSymbol: string; gender: "female" | "male" | "custom"; langTag: string; langGroup: "multi" | "zh" | "en"; desc: string } {
  const dict =
    provider === "seed"
      ? SEED_VOICE_META
      : provider === "fish"
      ? FISH_VOICE_META
      : provider === "elevenlabs"
      ? ELEVENLABS_VOICE_META
      : GEMINI_VOICE_META;
  const m = dict[voiceId];
  const isZh = locale === "zh-TW" || locale === "zh-CN";
  if (m) {
    return {
      name: m.name,
      genderSymbol: m.gender === "female" ? "♀" : "♂",
      gender: m.gender,
      langTag: m.langTag,
      langGroup: m.langGroup,
      desc: isZh ? m.descZh : m.descEn,
    };
  }
  return {
    name: fallbackName || voiceId,
    genderSymbol: "★",
    gender: "custom",
    langTag:
      provider === "seed"
        ? "Custom ID"
        : provider === "fish"
        ? "Fish ID"
        : provider === "elevenlabs"
        ? "EL Voice"
        : "Cloned",
    langGroup: "multi",
    desc: voiceId,
  };
}
