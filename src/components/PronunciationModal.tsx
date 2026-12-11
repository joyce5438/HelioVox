import React, { useEffect, useMemo, useState } from "react";
import { BookmarkPlus, Check, Plus, RotateCcw, Search, Sparkles, Trash2, X } from "lucide-react";
import type { PronunciationRule, ScriptLine } from "../types";

interface TwDiffEntry {
  word: string;
  tw: string;
  cn: string;
  suggestion: string;
}

interface TrieNode {
  children: Map<string, TrieNode>;
  entry?: TwDiffEntry;
}

interface GroupedMatch {
  term: string;
  kind: "rule" | "tw" | "year";
  tw?: string;
  cn?: string;
  note: string;
  defaultReplacement: string;
  lineIndices: number[];
  count: number;
}

interface PronunciationModalProps {
  t: (key: string, params?: Record<string, string | number>) => string;
  lines: ScriptLine[];
  rules: PronunciationRule[];
  defaultCheckTw: boolean;
  onSaveRules: (rules: PronunciationRule[]) => Promise<void>;
  onApplyLinePatches: (patches: Record<string, string>) => void;
  onClose: () => void;
}

let cachedTriePromise: Promise<{ trie: TrieNode; count: number }> | null = null;

function loadTwTrie(): Promise<{ trie: TrieNode; count: number }> {
  if (!cachedTriePromise) {
    cachedTriePromise = fetch("/data/tw_pronunciation_diff.tsv")
      .then((res) => (res.ok ? res.text() : ""))
      .then((text) => {
        const root: TrieNode = { children: new Map() };
        let count = 0;
        for (const raw of text.split("\n")) {
          if (!raw) continue;
          const parts = raw.split("\t");
          if (parts.length < 3) continue;
          const [word, tw, cn, suggestion = ""] = parts;
          if (!word) continue;
          let node = root;
          for (const ch of word) {
            let next = node.children.get(ch);
            if (!next) {
              next = { children: new Map() };
              node.children.set(ch, next);
            }
            node = next;
          }
          node.entry = { word, tw, cn, suggestion };
          count++;
        }
        return { trie: root, count };
      })
      .catch(() => ({ trie: { children: new Map() }, count: 0 }));
  }
  return cachedTriePromise;
}

const DIGIT_ZH = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
function yearToChinese(yearStr: string): string {
  return [...yearStr].map((d) => DIGIT_ZH[Number(d)] ?? d).join("");
}

function isAsciiWord(term: string): boolean {
  return /^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(term);
}

function getProtectedRanges(text: string): [number, number][] {
  const ranges: [number, number][] = [];
  const re = /<[^<>\n]{1,40}>|\[[^\[\]\n]{1,40}\]/g;
  let m: RegExpExecArray | null;
  while ((m = re.exec(text)) !== null) {
    ranges.push([m.index, m.index + m[0].length]);
  }
  return ranges;
}

function overlaps(ranges: [number, number][], start: number, end: number): boolean {
  return ranges.some(([a, b]) => start < b && end > a);
}

function findTermOccurrences(text: string, term: string, blocked: [number, number][]): [number, number][] {
  const hits: [number, number][] = [];
  if (!term) return hits;
  if (isAsciiWord(term)) {
    const escaped = term.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    const re = new RegExp(`(?<![A-Za-z0-9])${escaped}(?![A-Za-z0-9])`, "g");
    let m: RegExpExecArray | null;
    while ((m = re.exec(text)) !== null) {
      const s = m.index;
      const e = s + m[0].length;
      if (!overlaps(blocked, s, e)) hits.push([s, e]);
    }
    return hits;
  }
  let pos = 0;
  while ((pos = text.indexOf(term, pos)) !== -1) {
    const end = pos + term.length;
    if (!overlaps(blocked, pos, end)) hits.push([pos, end]);
    pos = end;
  }
  return hits;
}

function replaceTermInText(text: string, term: string, replacement: string): string {
  if (!term || term === replacement) return text;
  const blocked = getProtectedRanges(text);
  const hits = findTermOccurrences(text, term, blocked);
  if (hits.length === 0) return text;
  let out = "";
  let cursor = 0;
  for (const [s, e] of hits) {
    out += text.slice(cursor, s) + replacement;
    cursor = e;
  }
  out += text.slice(cursor);
  return out;
}

export const PronunciationModal = React.memo(function PronunciationModal({
  t,
  lines,
  rules,
  defaultCheckTw,
  onSaveRules,
  onApplyLinePatches,
  onClose,
}: PronunciationModalProps) {
  const [activeTab, setActiveTab] = useState<"scan" | "rules">("scan");
  const [trieData, setTrieData] = useState<{ trie: TrieNode; count: number } | null>(null);
  const [checkTwDiff, setCheckTwDiff] = useState<boolean>(defaultCheckTw);
  const [checkYears, setCheckYears] = useState<boolean>(true);
  const [scanQuery, setScanQuery] = useState("");
  const [ruleQuery, setRuleQuery] = useState("");
  const [draftEdits, setDraftEdits] = useState<Record<string, string>>({});
  const [snapshotBeforeApply, setSnapshotBeforeApply] = useState<Record<string, string> | null>(null);
  const [newTerm, setNewTerm] = useState("");
  const [newReplacement, setNewReplacement] = useState("");
  const [statusMsg, setStatusMsg] = useState("");

  useEffect(() => {
    void loadTwTrie().then(setTrieData);
  }, []);

  const matches = useMemo<GroupedMatch[]>(() => {
    const grouped = new Map<string, GroupedMatch>();
    const addHit = (
      term: string,
      kind: "rule" | "tw" | "year",
      defaultReplacement: string,
      note: string,
      lineNum: number,
      tw?: string,
      cn?: string
    ) => {
      const existing = grouped.get(term);
      if (existing) {
        existing.count += 1;
        if (!existing.lineIndices.includes(lineNum)) existing.lineIndices.push(lineNum);
      } else {
        grouped.set(term, {
          term,
          kind,
          tw,
          cn,
          note,
          defaultReplacement,
          lineIndices: [lineNum],
          count: 1,
        });
      }
    };

    const sortedRules = [...rules]
      .filter((r) => r.term.trim() && r.replacement.trim())
      .sort((a, b) => b.term.length - a.term.length);

    lines.forEach((line, idx) => {
      const lineNum = idx + 1;
      const text = line.tts_text || "";
      if (!text.trim()) return;
      const blocked = getProtectedRanges(text);
      const matchedRanges: [number, number][] = [];

      for (const r of sortedRules) {
        const hits = findTermOccurrences(text, r.term, [...blocked, ...matchedRanges]);
        for (const [s, e] of hits) {
          matchedRanges.push([s, e]);
          addHit(r.term, "rule", r.replacement, r.note || t("pron.personal"), lineNum);
        }
      }

      if (checkYears) {
        const yearRe = /(?<![A-Za-z0-9])(18\d{2}|19\d{2}|20\d{2})(?![A-Za-z0-9])/g;
        let ym: RegExpExecArray | null;
        while ((ym = yearRe.exec(text)) !== null) {
          const s = ym.index;
          const e = s + ym[0].length;
          if (!overlaps(blocked, s, e) && !overlaps(matchedRanges, s, e)) {
            matchedRanges.push([s, e]);
            addHit(ym[0], "year", yearToChinese(ym[0]), t("pron.yearHint"), lineNum);
          }
        }
      }

      if (checkTwDiff && trieData && trieData.count > 0) {
        for (let i = 0; i < text.length; ) {
          let node: TrieNode | undefined = trieData.trie;
          let chosen: { end: number; entry: TwDiffEntry } | null = null;
          let j = i;
          while (j < text.length && node) {
            const cp = String.fromCodePoint(text.codePointAt(j)!);
            node = node.children.get(cp);
            if (!node) break;
            j += cp.length;
            if (node.entry) {
              chosen = { end: j, entry: node.entry };
            }
          }
          if (
            chosen &&
            !overlaps(blocked, i, chosen.end) &&
            !overlaps(matchedRanges, i, chosen.end)
          ) {
            matchedRanges.push([i, chosen.end]);
            const ent = chosen.entry;
            addHit(
              ent.word,
              "tw",
              ent.suggestion,
              ent.suggestion ? t("pron.suggestHint") : t("pron.diffHint"),
              lineNum,
              ent.tw,
              ent.cn
            );
            i = chosen.end;
            continue;
          }
          i += String.fromCodePoint(text.codePointAt(i)!).length;
        }
      }
    });

    const order = { rule: 0, year: 1, tw: 2 };
    return Array.from(grouped.values()).sort(
      (a, b) => order[a.kind] - order[b.kind] || a.lineIndices[0] - b.lineIndices[0]
    );
  }, [lines, rules, checkTwDiff, checkYears, trieData, t]);

  const filteredMatches = useMemo(() => {
    const q = scanQuery.trim().toLowerCase();
    if (!q) return matches;
    return matches.filter(
      (m) =>
        m.term.toLowerCase().includes(q) ||
        m.defaultReplacement.toLowerCase().includes(q) ||
        (m.tw || "").toLowerCase().includes(q)
    );
  }, [matches, scanQuery]);

  const filteredRules = useMemo(() => {
    const q = ruleQuery.trim().toLowerCase();
    if (!q) return rules;
    return rules.filter(
      (r) =>
        r.term.toLowerCase().includes(q) ||
        r.replacement.toLowerCase().includes(q) ||
        (r.note || "").toLowerCase().includes(q)
    );
  }, [rules, ruleQuery]);

  const getEffectiveReplacement = (m: GroupedMatch) =>
    draftEdits[m.term] !== undefined ? draftEdits[m.term] : m.defaultReplacement;

  const applyPairs = (pairs: { term: string; replacement: string }[]) => {
    const validPairs = pairs.filter((p) => p.term && p.replacement.trim() && p.term !== p.replacement.trim());
    if (validPairs.length === 0) {
      setStatusMsg(t("pron.noReplacements"));
      return;
    }
    const prevSnap: Record<string, string> = {};
    const patches: Record<string, string> = {};
    for (const line of lines) {
      let nextText = line.tts_text;
      for (const p of validPairs) {
        nextText = replaceTermInText(nextText, p.term, p.replacement.trim());
      }
      if (nextText !== line.tts_text) {
        prevSnap[line.id] = line.tts_text;
        patches[line.id] = nextText;
      }
    }
    const changedLines = Object.keys(patches).length;
    if (changedLines === 0) {
      setStatusMsg(t("pron.unchanged"));
      return;
    }
    if (!snapshotBeforeApply) {
      setSnapshotBeforeApply(prevSnap);
    }
    onApplyLinePatches(patches);
    setStatusMsg(t("pron.updated", { count: changedLines }));
  };

  const handleApplyAll = () => {
    applyPairs(
      matches.map((m) => ({
        term: m.term,
        replacement: getEffectiveReplacement(m),
      }))
    );
  };

  const handleRestore = () => {
    if (!snapshotBeforeApply) return;
    onApplyLinePatches(snapshotBeforeApply);
    setSnapshotBeforeApply(null);
    setStatusMsg(t("pron.restored"));
  };

  const upsertRule = async (termRaw: string, replacementRaw: string) => {
    const term = termRaw.trim();
    const replacement = replacementRaw.trim();
    if (!term || !replacement) return;
    const next: PronunciationRule[] = [
      { term, replacement, note: t("pron.personal") },
      ...rules.filter((r) => r.term !== term),
    ];
    await onSaveRules(next);
    setStatusMsg(t("pron.saved", { term, replacement }));
  };

  const handleAddRule = async () => {
    await upsertRule(newTerm, newReplacement);
    setNewTerm("");
    setNewReplacement("");
  };

  const handleDeleteRule = async (term: string) => {
    const next = rules.filter((r) => r.term !== term);
    await onSaveRules(next);
  };

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="glass-strong modal-box modal-wide"
        style={{
          width: 820,
          maxWidth: "94vw",
          height: "min(84vh, 660px)",
          display: "flex",
          flexDirection: "column",
          overflow: "hidden",
        }}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="modal-header">
          <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
            <Sparkles size={15} color="var(--accent)" />
            {t("pron.title")}
          </span>
          <button className="btn btn-icon" onClick={onClose}>
            <X size={14} />
          </button>
        </div>

        {/* Full-width 2-Tab Switcher so both Scan Results and 100+ Personal Rules have full space */}
        <div className="segmented-control i18n-pron-tabs" style={{ flexShrink: 0 }}>
          <button
            className={`seg-btn ${activeTab === "scan" ? "active" : ""}`}
            onClick={() => setActiveTab("scan")}
          >
            {t("pron.scan")} ({matches.length})
          </button>
          <button
            className={`seg-btn ${activeTab === "rules" ? "active" : ""}`}
            onClick={() => setActiveTab("rules")}
          >
            {t("pron.rules")} ({rules.length})
          </button>
        </div>

        {statusMsg && (
          <div style={{ fontSize: 12, color: "var(--accent-strong)", fontWeight: 600, flexShrink: 0 }}>
            ✓ {statusMsg}
          </div>
        )}

        {activeTab === "scan" ? (
          <div style={{ display: "flex", flexDirection: "column", gap: 10, flex: 1, minHeight: 0 }}>
            <div style={{ display: "flex", gap: 12, flexWrap: "wrap", alignItems: "center", flexShrink: 0 }}>
              <label style={{ display: "inline-flex", alignItems: "center", gap: 6, fontSize: 12, cursor: "pointer" }}>
                <input
                  type="checkbox"
                  checked={checkTwDiff}
                  onChange={(e) => setCheckTwDiff(e.target.checked)}
                />
                <span>{t("pron.checkTw")} (Moedict: {trieData ? t("pron.words", { count: trieData.count.toLocaleString() }) : t("pron.loading")})</span>
              </label>
              <label style={{ display: "inline-flex", alignItems: "center", gap: 6, fontSize: 12, cursor: "pointer" }}>
                <input
                  type="checkbox"
                  checked={checkYears}
                  onChange={(e) => setCheckYears(e.target.checked)}
                />
                <span>{t("pron.years")}</span>
              </label>
            </div>

            <div style={{ display: "flex", gap: 8, alignItems: "center", flexWrap: "wrap", flexShrink: 0 }}>
              <button
                className="btn btn-sm btn-primary"
                disabled={matches.every((m) => !getEffectiveReplacement(m).trim())}
                onClick={handleApplyAll}
              >
                <Check size={12} /> {t("pron.applyAll")} ({matches.filter((m) => getEffectiveReplacement(m).trim()).length})
              </button>
              {snapshotBeforeApply && (
                <button className="btn btn-sm" onClick={handleRestore}>
                  <RotateCcw size={12} /> {t("pron.restore")}
                </button>
              )}
              <div style={{ position: "relative", flex: "1 1 180px", maxWidth: 240, marginLeft: "auto" }}>
                <Search
                  size={12}
                  style={{ position: "absolute", left: 9, top: "50%", transform: "translateY(-50%)", color: "var(--text-muted)" }}
                />
                <input
                  className="text-input"
                  style={{ fontSize: 12, paddingLeft: 28, width: "100%" }}
                  value={scanQuery}
                  onChange={(e) => setScanQuery(e.target.value)}
                  placeholder={t("pron.filter")}
                />
              </div>
              <span style={{ fontSize: 11.5, color: "var(--text-muted)", whiteSpace: "nowrap" }}>
                {t("pron.counts", { lines: lines.length, count: matches.length })}
              </span>
            </div>

            <div className="voice-card-list" style={{ flex: 1, minHeight: 0, overflowY: "auto" }}>
              {filteredMatches.length === 0 ? (
                <div className="inspector-card" style={{ padding: 28, textAlign: "center", color: "var(--text-secondary)", fontSize: 12.5 }}>
                  {t("pron.empty")}
                </div>
              ) : (
                filteredMatches.map((m) => {
                  const val = getEffectiveReplacement(m);
                  const hasVal = Boolean(val.trim() && val.trim() !== m.term);
                  return (
                    <div key={m.term} className="voice-item-card" style={{ alignItems: "center", gap: 12 }}>
                      <div style={{ display: "flex", flexDirection: "column", gap: 3, minWidth: 0, flex: 1 }}>
                        <div style={{ display: "flex", alignItems: "center", gap: 7, flexWrap: "wrap" }}>
                          <strong style={{ fontSize: 14 }}>{m.term}</strong>
                          <span className={`meta-pill ${m.kind === "rule" ? "accent" : ""}`}>
                            {m.kind === "rule" ? t("pron.personal") : m.kind === "year" ? t("pron.year") : t("pron.difference")}
                          </span>
                          <span style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
                            {t("pron.occurs", { lines: m.lineIndices.join(", #"), count: m.count })}
                          </span>
                        </div>
                        {m.tw && m.cn ? (
                          <div style={{ fontSize: 12, color: "var(--text-secondary)" }}>
                            {t("pron.tw")} <code>{m.tw}</code> · {t("pron.cn")} <code>{m.cn}</code> — {m.note}
                          </div>
                        ) : (
                          <div style={{ fontSize: 12, color: "var(--text-secondary)" }}>{m.note}</div>
                        )}
                      </div>
                      <div style={{ display: "flex", alignItems: "center", gap: 6, flexShrink: 0 }}>
                        <input
                          className="text-input"
                          style={{ width: 124, fontSize: 12, padding: "5px 8px" }}
                          value={val}
                          placeholder={t("pron.replacement")}
                          onChange={(e) =>
                            setDraftEdits((prev) => ({ ...prev, [m.term]: e.target.value }))
                          }
                        />
                        <button
                          className="btn btn-sm btn-primary"
                          disabled={!hasVal}
                          onClick={() => applyPairs([{ term: m.term, replacement: val }])}
                        >
                          {t("pron.apply")}
                        </button>
                        {m.kind !== "rule" && (
                          <button
                            className="btn btn-sm btn-icon"
                            title={t("pron.saveRule")}
                            disabled={!hasVal}
                            onClick={() => void upsertRule(m.term, val)}
                          >
                            <BookmarkPlus size={13} />
                          </button>
                        )}
                      </div>
                    </div>
                  );
                })
              )}
            </div>
          </div>
        ) : (
          <div style={{ display: "flex", flexDirection: "column", gap: 10, flex: 1, minHeight: 0 }}>
            <div style={{ fontSize: 12, color: "var(--text-secondary)", lineHeight: 1.5, flexShrink: 0 }}>
              {t("pron.help")}
            </div>

            <div style={{ display: "flex", gap: 8, alignItems: "center", flexShrink: 0 }}>
              <input
                className="text-input"
                style={{ flex: 1, fontSize: 12.5 }}
                value={newTerm}
                onChange={(e) => setNewTerm(e.target.value)}
                placeholder={t("pron.termPlaceholder")}
              />
              <input
                className="text-input"
                style={{ flex: 1, fontSize: 12.5 }}
                value={newReplacement}
                onChange={(e) => setNewReplacement(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") void handleAddRule();
                }}
                placeholder={t("pron.replacementPlaceholder")}
              />
              <button
                className="btn btn-sm btn-primary"
                disabled={!newTerm.trim() || !newReplacement.trim()}
                onClick={() => void handleAddRule()}
              >
                <Plus size={12} /> {t("pron.add")}
              </button>
            </div>

            <div style={{ display: "flex", gap: 8, alignItems: "center", flexShrink: 0 }}>
              <div style={{ position: "relative", flex: 1 }}>
                <Search
                  size={13}
                  style={{ position: "absolute", left: 10, top: "50%", transform: "translateY(-50%)", color: "var(--text-muted)" }}
                />
                <input
                  className="text-input"
                  style={{ fontSize: 12.5, paddingLeft: 30, width: "100%" }}
                  value={ruleQuery}
                  onChange={(e) => setRuleQuery(e.target.value)}
                  placeholder={t("pron.searchRules", { count: rules.length })}
                />
              </div>
              {ruleQuery && (
                <span style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
                  {t("pron.matches", { found: filteredRules.length, total: rules.length })}
                </span>
              )}
            </div>

            <div
              style={{
                flex: 1,
                minHeight: 0,
                overflowY: "auto",
                display: "grid",
                gridTemplateColumns: "repeat(auto-fill, minmax(230px, 1fr))",
                gap: 8,
                alignContent: "start",
                paddingRight: 2,
              }}
            >
              {filteredRules.length === 0 ? (
                <div style={{ fontSize: 12.5, color: "var(--text-muted)", padding: 12 }}>
                  {t("pron.noRules")}
                </div>
              ) : (
                filteredRules.map((r) => (
                  <div
                    key={r.term}
                    className="voice-item-card"
                    style={{ padding: "8px 10px", alignItems: "center", gap: 8 }}
                  >
                    <span
                      style={{
                        fontSize: 12.5,
                        fontWeight: 600,
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                        whiteSpace: "nowrap",
                      }}
                      title={`${r.term} → ${r.replacement}`}
                    >
                      {r.term} <span style={{ color: "var(--text-muted)" }}>→</span> {r.replacement}
                    </span>
                    <button
                      className="btn btn-sm btn-icon"
                      title={t("pron.remove")}
                      onClick={() => void handleDeleteRule(r.term)}
                    >
                      <Trash2 size={12} />
                    </button>
                  </div>
                ))
              )}
            </div>
          </div>
        )}

        <div style={{ fontSize: 11, color: "var(--text-muted)", lineHeight: 1.5, flexShrink: 0 }}>
          {t("pron.source")}
        </div>
      </div>
    </div>
  );
});
