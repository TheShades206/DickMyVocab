import { Bookmark, Copy, Check, Globe, Volume2 } from "lucide-react";
import { memo, useMemo, useState } from "react";
import { api, speakViaWebSpeech } from "../lib/api";
import {
  DOMAIN_LABELS_VI,
  type EntryDetail,
  type FontSizeOption,
  type OnlineEnrichment,
  type SenseItem,
} from "../types/dictionary";

interface Props {
  entry: EntryDetail;
  enrichment: OnlineEnrichment | null;
  fontSize: FontSizeOption;
  onToggleBookmark: () => void;
  onCrossLookup: (word: string) => void;
}

export const EntrySpecimenSheet = memo(function EntrySpecimenSheet({
  entry,
  enrichment,
  fontSize,
  onToggleBookmark,
  onCrossLookup,
}: Props) {
  const [copied, setCopied] = useState(false);
  const [playingAccent, setPlayingAccent] = useState<string | null>(null);

  const isEnVi = entry.direction === "en_vi";
  const ipaUk = entry.ipa_uk || enrichment?.ipa_uk || "";
  const ipaUs = entry.ipa_us || enrichment?.ipa_us || "";
  const ipaVi = entry.ipa_vi || "";

  // Gom nhóm nghĩa theo (pos + source) để trình bày kiểu cột Marginalia sạch sẽ
  const groupedSenses = useMemo(() => {
    const groups: Array<{
      key: string;
      pos: string;
      source: string;
      items: SenseItem[];
    }> = [];
    const map = new Map<string, number>();

    for (const s of entry.senses) {
      const posLabel = s.pos || "khác";
      const key = `${posLabel}__${s.source}`;
      const idx = map.get(key);
      if (idx !== undefined) {
        groups[idx].items.push(s);
      } else {
        map.set(key, groups.length);
        groups.push({ key, pos: posLabel, source: s.source, items: [s] });
      }
    }
    return groups;
  }, [entry.senses]);

  const allSynonyms = useMemo(() => {
    const set = new Set<string>(entry.synonyms);
    enrichment?.extra_synonyms.forEach((w) => set.add(w));
    return Array.from(set).slice(0, 16);
  }, [entry.synonyms, enrichment]);

  const allAntonyms = useMemo(() => {
    const set = new Set<string>(entry.antonyms);
    enrichment?.extra_antonyms.forEach((w) => set.add(w));
    return Array.from(set).slice(0, 12);
  }, [entry.antonyms, enrichment]);

  const playPronunciation = async (accent: "uk" | "us" | "vi") => {
    setPlayingAccent(accent);
    try {
      const remoteUrl =
        accent === "uk"
          ? enrichment?.audio_uk_url
          : accent === "us"
          ? enrichment?.audio_us_url
          : null;
      if (remoteUrl) {
        const dataUri = await api.fetchPronunciationAudio(remoteUrl);
        const audio = new Audio(dataUri);
        await audio.play();
      } else {
        const lang = accent === "uk" ? "en-GB" : accent === "us" ? "en-US" : "vi-VN";
        speakViaWebSpeech(entry.word, lang);
      }
    } catch {
      const lang = accent === "uk" ? "en-GB" : accent === "us" ? "en-US" : "vi-VN";
      speakViaWebSpeech(entry.word, lang);
    } finally {
      setTimeout(() => setPlayingAccent(null), 500);
    }
  };

  const handleCopyWord = () => {
    navigator.clipboard.writeText(entry.word);
    setCopied(true);
    setTimeout(() => setCopied(false), 1200);
  };

  const bodySizeClass =
    fontSize === "small"
      ? "text-[13px] leading-5"
      : fontSize === "large"
      ? "text-[16px] leading-7"
      : fontSize === "xlarge"
      ? "text-[18px] leading-8"
      : "text-[14.5px] leading-6";

  return (
    <article className="w-full min-w-0 pb-12 folio-enter">
      {/* Đầu trang mục từ (Editorial Header) */}
      <header className="pb-4">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-2 text-xs text-ink-muted">
              <span
                className="inline-flex items-center gap-1.5 font-medium"
                style={{
                  color: isEnVi ? "var(--ink-indigo)" : "var(--accent-vermilion)",
                }}
              >
                <span
                  className="h-2 w-2 rounded-full"
                  style={{
                    backgroundColor: isEnVi
                      ? "var(--ink-indigo)"
                      : "var(--accent-vermilion)",
                  }}
                />
                {isEnVi ? "Tiếng Anh → Tiếng Việt" : "Tiếng Việt → Tiếng Anh"}
              </span>
              <span aria-hidden="true">·</span>
              <span className="font-mono text-[11px]">
                {entry.sources.join(" + ")}
              </span>
            </div>

            <h1 className="mt-2 break-words font-serif text-4xl font-semibold tracking-tight text-ink-primary">
              {entry.word}
            </h1>

            {/* Hàng phiên âm IPA & nút phát âm */}
            <div className="mt-3 flex flex-wrap items-center gap-2">
              {isEnVi ? (
                <>
                  <button
                    type="button"
                    onClick={() => playPronunciation("us")}
                    className={`inline-flex h-8 items-center gap-2 rounded-lg border px-2.5 text-xs folio-transition ${
                      playingAccent === "us"
                        ? "bg-raised border-strong"
                        : "bg-paper hover:bg-raised"
                    }`}
                    style={{ borderColor: "var(--border-strong)" }}
                  >
                    <Volume2 size={15} strokeWidth={1.5} className="text-ink-indigo" />
                    <span className="font-medium text-ink-secondary">US</span>
                    {ipaUs && (
                      <span className="font-mono text-ink-primary">{ipaUs}</span>
                    )}
                  </button>

                  <button
                    type="button"
                    onClick={() => playPronunciation("uk")}
                    className={`inline-flex h-8 items-center gap-2 rounded-lg border px-2.5 text-xs folio-transition ${
                      playingAccent === "uk"
                        ? "bg-raised border-strong"
                        : "bg-paper hover:bg-raised"
                    }`}
                    style={{ borderColor: "var(--border-strong)" }}
                  >
                    <Volume2 size={15} strokeWidth={1.5} className="text-ink-secondary" />
                    <span className="font-medium text-ink-secondary">UK</span>
                    {ipaUk && (
                      <span className="font-mono text-ink-primary">{ipaUk}</span>
                    )}
                  </button>
                </>
              ) : (
                <button
                  type="button"
                  onClick={() => playPronunciation("vi")}
                  className="inline-flex h-8 items-center gap-2 rounded-lg border bg-paper px-2.5 text-xs hover:bg-raised folio-transition"
                  style={{ borderColor: "var(--border-strong)" }}
                >
                  <Volume2 size={15} strokeWidth={1.5} className="text-vermilion" />
                  <span className="font-medium text-ink-secondary">Phát âm Việt</span>
                  {ipaVi && (
                    <span className="font-mono text-ink-primary">{ipaVi}</span>
                  )}
                </button>
              )}
            </div>
          </div>

          {/* Hành động nhanh */}
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={handleCopyWord}
              title="Sao chép từ"
              className="inline-flex h-8 items-center gap-1.5 rounded-lg border bg-paper px-3 text-xs font-medium text-ink-secondary hover:bg-raised hover:text-ink-primary folio-transition"
              style={{ borderColor: "var(--border-strong)" }}
            >
              {copied ? (
                <Check size={15} strokeWidth={1.5} style={{ color: "var(--semantic-positive)" }} />
              ) : (
                <Copy size={15} strokeWidth={1.5} />
              )}
              <span>{copied ? "Đã chép" : "Chép"}</span>
            </button>

            <button
              type="button"
              onClick={onToggleBookmark}
              className={`inline-flex h-8 items-center gap-1.5 rounded-lg border px-3 text-xs font-medium folio-transition ${
                entry.is_bookmarked
                  ? "bg-vermilion text-paper border-transparent"
                  : "bg-paper text-ink-secondary hover:bg-raised hover:text-ink-primary"
              }`}
              style={
                entry.is_bookmarked
                  ? undefined
                  : { borderColor: "var(--border-strong)" }
              }
            >
              <Bookmark
                size={15}
                strokeWidth={1.5}
                fill={entry.is_bookmarked ? "currentColor" : "none"}
              />
              <span>{entry.is_bookmarked ? "Đã lưu" : "Lưu sổ từ"}</span>
            </button>
          </div>
        </div>
      </header>

      <div className="editorial-double-rule mb-6" />

      {/* Khối sắc thái đa ngữ cảnh (nếu từ mang nghĩa khác nhau theo lĩnh vực) */}
      {entry.context_nuances.length > 0 && (
        <section
          className="mb-6 rounded-xl border bg-paper p-4"
          style={{ borderColor: "var(--border-strong)", boxShadow: "var(--shadow-paper)" }}
        >
          <div className="flex items-center justify-between">
            <h2 className="text-xs font-semibold text-ink-primary">
              Phân biệt nghĩa theo ngữ cảnh
            </h2>
            <span className="font-mono text-[11px] text-ink-muted tabular-nums">
              {entry.context_nuances.length} ngữ cảnh
            </span>
          </div>
          <div className="mt-3 grid grid-cols-1 gap-2.5 md:grid-cols-2 xl:grid-cols-3">
            {entry.context_nuances.map((cn, idx) => (
              <div
                key={`${cn.domain}-${idx}`}
                className="rounded-lg border bg-canvas px-3 py-2"
                style={{ borderColor: "var(--border-hairline)" }}
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="font-mono text-[11px] font-medium text-vermilion">
                    {DOMAIN_LABELS_VI[cn.domain] ?? cn.domain}
                  </span>
                  <span className="text-sm font-medium text-ink-primary">
                    {cn.target_term}
                  </span>
                </div>
                {cn.note && (
                  <p className="mt-1 text-xs text-ink-muted">{cn.note}</p>
                )}
              </div>
            ))}
          </div>
        </section>
      )}

      {/* Bảng nghĩa theo bố cục Marginalia 2 cột */}
      <section className="space-y-6">
        {groupedSenses.map((group) => (
          <div
            key={group.key}
            className="grid grid-cols-1 gap-3 border-b pb-5 last:border-b-0 sm:grid-cols-[136px_1fr] sm:gap-6"
            style={{ borderColor: "var(--border-hairline)" }}
          >
            {/* Cột lề Marginalia */}
            <div className="flex flex-row items-baseline justify-between sm:flex-col sm:justify-start sm:pt-0.5">
              <span className="font-serif text-sm font-medium text-vermilion">
                {group.pos}
              </span>
              <span className="font-mono text-[11px] text-ink-muted sm:mt-1">
                {group.source}
              </span>
            </div>

            {/* Cột danh sách nghĩa */}
            <ol className="space-y-2.5">
              {group.items.map((sense, idx) => (
                <li key={sense.id} className="flex items-start gap-2.5">
                  <span className="mt-0.5 w-5 shrink-0 font-mono text-xs text-ink-muted tabular-nums">
                    {idx + 1}.
                  </span>
                  <div className="min-w-0 flex-1">
                    <p className={`${bodySizeClass} text-ink-primary`}>
                      {sense.domain !== "general" && (
                        <span
                          className="mr-2 inline-block rounded border bg-raised px-1.5 py-0.5 font-mono text-[11px] text-ink-secondary"
                          style={{ borderColor: "var(--border-hairline)" }}
                        >
                          {DOMAIN_LABELS_VI[sense.domain] ?? sense.domain}
                        </span>
                      )}
                      {sense.definition}
                    </p>
                  </div>
                </li>
              ))}
            </ol>
          </div>
        ))}
      </section>

      {/* Định nghĩa Anh-Anh chuẩn từ Free Dictionary API (nếu có mạng) */}
      {enrichment && enrichment.extra_english_defs.length > 0 && (
        <section
          className="mt-6 rounded-xl border bg-paper p-4"
          style={{ borderColor: "var(--border-hairline)" }}
        >
          <div className="flex items-center gap-2 text-xs font-medium text-ink-secondary">
            <Globe size={15} strokeWidth={1.5} className="text-ink-indigo" />
            <span>Định nghĩa Anh – Anh tham khảo trực tuyến</span>
          </div>
          <ul className="mt-2.5 space-y-1.5">
            {enrichment.extra_english_defs.map((d, i) => (
              <li key={i} className="text-xs leading-5 text-ink-secondary">
                {d}
              </li>
            ))}
          </ul>
        </section>
      )}

      {/* Câu ví dụ song ngữ (bấm vào bất kỳ từ nào để tra chéo tức thì) */}
      {entry.examples.length > 0 && (
        <section className="mt-7">
          <div className="mb-3 flex items-center justify-between">
            <h2 className="text-sm font-medium text-ink-primary">
              Ví dụ trong ngữ cảnh thực tế
            </h2>
            <span className="text-xs text-ink-muted">
              Nhấp vào một từ trong ví dụ để tra nhanh
            </span>
          </div>
          <div className="space-y-2.5">
            {entry.examples.map((ex) => (
              <div
                key={ex.id}
                className="rounded-xl border bg-paper p-3.5"
                style={{ borderColor: "var(--border-hairline)" }}
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <p className="text-[14px] font-medium leading-6 text-ink-primary">
                    {ex.source_text.split(/(\s+)/).map((part, idx) => {
                      const clean = part.replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, "");
                      if (!clean || /^\s+$/.test(part)) {
                        return <span key={idx}>{part}</span>;
                      }
                      return (
                        <button
                          key={idx}
                          type="button"
                          onClick={() => onCrossLookup(clean)}
                          className="rounded px-0.5 hover:bg-raised hover:text-vermilion folio-transition"
                        >
                          {part}
                        </button>
                      );
                    })}
                  </p>
                  {ex.domain !== "general" && (
                    <span className="font-mono text-[11px] text-ink-muted">
                      {DOMAIN_LABELS_VI[ex.domain] ?? ex.domain}
                    </span>
                  )}
                </div>
                <p className="mt-1 text-[13.5px] leading-5 text-ink-secondary">
                  {ex.target_text}
                </p>
              </div>
            ))}
          </div>
        </section>
      )}

      {/* Đồng nghĩa / Trái nghĩa */}
      {(allSynonyms.length > 0 || allAntonyms.length > 0) && (
        <section className="mt-7 grid grid-cols-1 gap-4 sm:grid-cols-2">
          {allSynonyms.length > 0 && (
            <div
              className="rounded-xl border bg-paper p-4"
              style={{ borderColor: "var(--border-hairline)" }}
            >
              <h3 className="text-xs font-medium text-ink-secondary">
                Từ đồng nghĩa
              </h3>
              <div className="mt-2.5 flex flex-wrap gap-1.5">
                {allSynonyms.map((syn) => (
                  <button
                    key={syn}
                    type="button"
                    onClick={() => onCrossLookup(syn)}
                    className="rounded-md border bg-canvas px-2.5 py-1 text-xs text-ink-primary hover:bg-raised folio-transition"
                    style={{ borderColor: "var(--border-hairline)" }}
                  >
                    {syn}
                  </button>
                ))}
              </div>
            </div>
          )}

          {allAntonyms.length > 0 && (
            <div
              className="rounded-xl border bg-paper p-4"
              style={{ borderColor: "var(--border-hairline)" }}
            >
              <h3 className="text-xs font-medium text-ink-secondary">
                Từ trái nghĩa
              </h3>
              <div className="mt-2.5 flex flex-wrap gap-1.5">
                {allAntonyms.map((ant) => (
                  <button
                    key={ant}
                    type="button"
                    onClick={() => onCrossLookup(ant)}
                    className="rounded-md border bg-canvas px-2.5 py-1 text-xs text-ink-primary hover:bg-raised folio-transition"
                    style={{ borderColor: "var(--border-hairline)" }}
                  >
                    {ant}
                  </button>
                ))}
              </div>
            </div>
          )}
        </section>
      )}
    </article>
  );
});
