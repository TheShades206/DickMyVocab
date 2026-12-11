import {
  ArrowLeftRight,
  Check,
  Columns3,
  Copy,
  RefreshCw,
  Volume2,
  Wifi,
  WifiOff,
  X,
} from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { api, speakViaWebSpeech } from "../lib/api";
import {
  DOMAIN_LABELS_VI,
  type ContextComparisonItem,
  type ContextMode,
  type DirectionMode,
  type FontSizeOption,
  type SensitiveTerm,
  type TranslateResult,
} from "../types/dictionary";
import { DirectionToggle } from "./DirectionToggle";

const CONTEXT_OPTIONS: Array<{ id: ContextMode; label: string; desc: string }> = [
  { id: "auto", label: "Tự động", desc: "Tự nhận diện lĩnh vực từ câu" },
  { id: "casual", label: "Đời thường", desc: "Tự nhiên, thân mật" },
  { id: "business", label: "Công việc", desc: "Lịch sự, email & họp" },
  { id: "tech", label: "Kỹ thuật / IT", desc: "Thuật ngữ phần mềm" },
  { id: "academic", label: "Học thuật", desc: "Nghiên cứu, khách quan" },
  { id: "finance", label: "Tài chính", desc: "Ngân hàng & chứng khoán" },
];

const QUICK_EXAMPLES = [
  "Please deploy the new branch to the production server.",
  "He went to the bank to check the interest rate on his loan.",
  "We need to commit to this schedule and fix the critical issue.",
  "Vui lòng tạo một nhánh mới trước khi hợp nhất mã nguồn.",
];

interface Props {
  defaultContext: ContextMode;
  fontSize: FontSizeOption;
  offlineMode: boolean;
  onJumpToDictionary: (word: string) => void;
}

export function ContextTranslatorView({
  defaultContext,
  fontSize,
  offlineMode,
  onJumpToDictionary,
}: Props) {
  const [sourceText, setSourceText] = useState(
    "Please deploy the new branch to the production server."
  );
  const [dirMode, setDirMode] = useState<DirectionMode>("auto");
  const [ctxMode, setCtxMode] = useState<ContextMode>(defaultContext);
  const [result, setResult] = useState<TranslateResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [comparing, setComparing] = useState(false);
  const [comparisons, setComparisons] = useState<ContextComparisonItem[]>([]);
  const [activeTerm, setActiveTerm] = useState<SensitiveTerm | null>(null);
  const [copied, setCopied] = useState(false);

  const runTranslate = async (
    text: string,
    dMode: DirectionMode,
    cMode: ContextMode
  ) => {
    if (!text.trim()) {
      setResult(null);
      setActiveTerm(null);
      return;
    }
    setLoading(true);
    try {
      const res = await api.translateContext(text, dMode, cMode);
      setResult(res);
      setActiveTerm(res.sensitive_terms[0] ?? null);
    } finally {
      setLoading(false);
    }
  };

  // Dịch trực tiếp khi người dùng gõ, đổi ngữ cảnh hoặc chuyển Online/Offline (debounce 420ms)
  useEffect(() => {
    const timer = setTimeout(() => {
      runTranslate(sourceText, dirMode, ctxMode);
    }, 420);
    return () => clearTimeout(timer);
  }, [sourceText, dirMode, ctxMode, offlineMode]);

  const textSizeClass =
    fontSize === "small"
      ? "text-[13.5px] leading-5"
      : fontSize === "large"
      ? "text-[16.5px] leading-7"
      : fontSize === "xlarge"
      ? "text-[18.5px] leading-8"
      : "text-[15px] leading-6";

  const handleCompareContexts = async () => {
    if (!sourceText.trim()) return;
    setComparing(true);
    try {
      const list = await api.compareContexts(sourceText, dirMode);
      setComparisons(list);
    } finally {
      setComparing(false);
    }
  };

  const handleSwapText = () => {
    if (!result?.translated_text) return;
    const nextDir: DirectionMode =
      result.direction === "en_vi" ? "vi_en" : "en_vi";
    setDirMode(nextDir);
    setSourceText(result.translated_text);
    setComparisons([]);
  };

  const handleCopyResult = () => {
    if (!result?.translated_text) return;
    navigator.clipboard.writeText(result.translated_text);
    setCopied(true);
    setTimeout(() => setCopied(false), 1200);
  };

  // Dựng các đoạn text có gạch chân nét chấm đỏ son cho từ đa nghĩa
  const annotatedSegments = useMemo(() => {
    if (!result || result.sensitive_terms.length === 0) return null;
    const chars = Array.from(sourceText);
    const terms = [...result.sensitive_terms].sort(
      (a, b) => a.start_char - b.start_char
    );
    const parts: Array<{ text: string; term?: SensitiveTerm }> = [];
    let cursor = 0;

    for (const t of terms) {
      if (t.start_char < cursor || t.end_char > chars.length) continue;
      if (t.start_char > cursor) {
        parts.push({ text: chars.slice(cursor, t.start_char).join("") });
      }
      parts.push({
        text: chars.slice(t.start_char, t.end_char).join(""),
        term: t,
      });
      cursor = t.end_char;
    }
    if (cursor < chars.length) {
      parts.push({ text: chars.slice(cursor).join("") });
    }
    return parts;
  }, [sourceText, result]);

  return (
    <div className="flex h-full min-h-0 flex-col overflow-x-hidden overflow-y-auto px-5 py-5 sm:px-7">
      {/* Tiêu đề & chọn chiều dịch */}
      <header className="flex flex-wrap items-center justify-between gap-3 pb-4">
        <div>
          <h1 className="font-serif text-2xl font-medium text-ink-primary">
            Dịch trực tiếp theo ngữ cảnh
          </h1>
          <p className="mt-0.5 text-xs text-ink-muted">
            Chạy hoàn toàn bằng thuật toán phân tích ngữ cảnh & văn phong — không cần AI cục bộ hay API key
          </p>
        </div>

        <DirectionToggle mode={dirMode} onChange={setDirMode} />
      </header>

      {/* Thước chọn 6 ngữ cảnh */}
      <section
        className="rounded-xl border bg-paper p-2"
        style={{ borderColor: "var(--border-strong)", boxShadow: "var(--shadow-paper)" }}
      >
        <div className="flex flex-wrap items-center gap-1.5">
          {CONTEXT_OPTIONS.map((opt) => {
            const active = ctxMode === opt.id;
            const isAutoDetected =
              ctxMode === "auto" && result?.resolved_context === opt.id;
            return (
              <button
                key={opt.id}
                type="button"
                title={opt.desc}
                onClick={() => setCtxMode(opt.id)}
                className={`inline-flex h-8 items-center gap-1.5 rounded-lg px-3 text-xs font-medium folio-transition ${
                  active
                    ? "bg-vermilion text-paper"
                    : isAutoDetected
                    ? "bg-raised text-vermilion border"
                    : "text-ink-secondary hover:bg-raised hover:text-ink-primary"
                }`}
                style={
                  isAutoDetected
                    ? { borderColor: "var(--accent-vermilion)" }
                    : undefined
                }
              >
                <span>{opt.label}</span>
                {isAutoDetected && (
                  <span className="font-mono text-[10px] opacity-80">
                    (đã chọn)
                  </span>
                )}
              </button>
            );
          })}
        </div>
      </section>

      {/* 2 khung dịch song song */}
      <section className="mt-4 grid grid-cols-1 gap-4 lg:grid-cols-2">
        {/* Khung văn bản nguồn */}
        <div
          className="flex flex-col rounded-2xl border bg-paper p-4"
          style={{ borderColor: "var(--border-strong)", boxShadow: "var(--shadow-paper)" }}
        >
          <div className="mb-2 flex items-center justify-between">
            <span className="flex items-center gap-2 text-xs font-medium text-ink-secondary">
              <span
                className="h-2 w-2 rounded-full"
                style={{
                  backgroundColor:
                    result?.direction === "vi_en"
                      ? "var(--accent-vermilion)"
                      : "var(--ink-indigo)",
                }}
              />
              {result?.direction === "vi_en" ? "Tiếng Việt" : "Tiếng Anh"}
            </span>
            <div className="flex items-center gap-1">
              <button
                type="button"
                onClick={() =>
                  speakViaWebSpeech(
                    sourceText,
                    result?.direction === "vi_en" ? "vi-VN" : "en-US"
                  )
                }
                title="Đọc văn bản nguồn"
                className="rounded-md p-1.5 text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition"
              >
                <Volume2 size={15} strokeWidth={1.5} />
              </button>
              {sourceText && (
                <button
                  type="button"
                  onClick={() => {
                    setSourceText("");
                    setComparisons([]);
                  }}
                  title="Xóa văn bản"
                  className="rounded-md p-1.5 text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition"
                >
                  <X size={15} strokeWidth={1.5} />
                </button>
              )}
            </div>
          </div>

          <textarea
            value={sourceText}
            onChange={(e) => setSourceText(e.target.value)}
            rows={5}
            placeholder="Nhập hoặc dán câu/đoạn văn tiếng Anh hoặc tiếng Việt để dịch trực tiếp theo ngữ cảnh..."
            className={`w-full resize-none bg-transparent ${textSizeClass} text-ink-primary placeholder:text-ink-muted focus:outline-none`}
          />

          {/* Lớp gạch chân các từ nhạy ngữ cảnh */}
          {annotatedSegments && (
            <div
              className="mt-3 rounded-lg border bg-canvas px-3 py-2 text-xs leading-6"
              style={{ borderColor: "var(--border-hairline)" }}
            >
              <span className="mr-2 font-mono text-[11px] text-ink-muted">
                Từ đa nghĩa:
              </span>
              {annotatedSegments.map((seg, i) =>
                seg.term ? (
                  <button
                    key={i}
                    type="button"
                    onClick={() => setActiveTerm(seg.term!)}
                    className="sensitive-underline font-medium text-ink-primary"
                  >
                    {seg.text}
                  </button>
                ) : (
                  <span key={i} className="text-ink-secondary">
                    {seg.text}
                  </span>
                )
              )}
            </div>
          )}
        </div>

        {/* Khung kết quả dịch */}
        <div
          className="flex flex-col justify-between rounded-2xl border bg-paper p-4"
          style={{ borderColor: "var(--border-strong)", boxShadow: "var(--shadow-paper)" }}
        >
          <div>
            <div className="mb-2 flex items-center justify-between">
              <span className="flex items-center gap-2 text-xs font-medium text-ink-secondary">
                <span
                  className="h-2 w-2 rounded-full"
                  style={{
                    backgroundColor:
                      result?.direction === "vi_en"
                        ? "var(--ink-indigo)"
                        : "var(--accent-vermilion)",
                  }}
                />
                {result?.direction === "vi_en" ? "Tiếng Anh" : "Tiếng Việt"}
                {result && (
                  <span className="rounded bg-raised px-1.5 py-0.5 font-mono text-[11px] text-vermilion">
                    {DOMAIN_LABELS_VI[result.resolved_context] ??
                      result.resolved_context}
                  </span>
                )}
              </span>

              <div className="flex items-center gap-1">
                {result && (
                  <span
                    className="mr-1 inline-flex items-center gap-1 font-mono text-[11px] text-ink-muted"
                    title={result.engine_used}
                  >
                    {result.is_offline ? (
                      <WifiOff size={13} strokeWidth={1.5} />
                    ) : (
                      <Wifi size={13} strokeWidth={1.5} />
                    )}
                    {result.is_offline ? "Offline" : "Online"}
                  </span>
                )}
                <button
                  type="button"
                  onClick={handleSwapText}
                  title="Đảo chiều dịch"
                  className="rounded-md p-1.5 text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition"
                >
                  <ArrowLeftRight size={15} strokeWidth={1.5} />
                </button>
                <button
                  type="button"
                  onClick={() =>
                    result?.translated_text &&
                    speakViaWebSpeech(
                      result.translated_text,
                      result.direction === "vi_en" ? "en-US" : "vi-VN"
                    )
                  }
                  title="Nghe phát âm bản dịch"
                  className="rounded-md p-1.5 text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition"
                >
                  <Volume2 size={15} strokeWidth={1.5} />
                </button>
                <button
                  type="button"
                  onClick={handleCopyResult}
                  title="Sao chép bản dịch"
                  className="rounded-md p-1.5 text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition"
                >
                  {copied ? (
                    <Check
                      size={15}
                      strokeWidth={1.5}
                      style={{ color: "var(--semantic-positive)" }}
                    />
                  ) : (
                    <Copy size={15} strokeWidth={1.5} />
                  )}
                </button>
              </div>
            </div>

            <div className={`min-h-[120px] whitespace-pre-wrap ${textSizeClass} text-ink-primary`}>
              {loading && !result ? (
                <span className="text-ink-muted">Đang phân tích ngữ cảnh...</span>
              ) : result?.translated_text ? (
                result.translated_text
              ) : (
                <span className="text-ink-muted">
                  Bản dịch sẽ hiển thị trực tiếp tại đây khi bạn gõ.
                </span>
              )}
            </div>
          </div>

          {/* Ghi chú hiệu chỉnh văn phong & thuật ngữ */}
          {result && (result.adjustments.length > 0 || result.register_notes.length > 0) && (
            <div
              className="mt-3 space-y-1 border-t pt-2.5 text-xs text-ink-secondary"
              style={{ borderColor: "var(--border-hairline)" }}
            >
              {result.adjustments.map((adj, i) => (
                <div key={i} className="flex items-start gap-2">
                  <span className="font-mono text-[11px] font-medium text-vermilion">
                    [{adj.source_term}]
                  </span>
                  <span>{adj.reason}</span>
                </div>
              ))}
              {result.register_notes.map((note, i) => (
                <div key={`rn-${i}`} className="text-ink-muted">
                  • {note}
                </div>
              ))}
            </div>
          )}
        </div>
      </section>

      {/* Thanh hành động phụ + câu mẫu */}
      <section className="mt-4 flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-1.5">
          <span className="text-xs text-ink-muted">Mẫu thử:</span>
          {QUICK_EXAMPLES.map((ex, i) => (
            <button
              key={i}
              type="button"
              onClick={() => {
                setSourceText(ex);
                setComparisons([]);
              }}
              className="max-w-[200px] truncate rounded-md border bg-paper px-2.5 py-1 text-xs text-ink-secondary hover:bg-raised hover:text-ink-primary folio-transition"
              style={{ borderColor: "var(--border-hairline)" }}
            >
              {ex}
            </button>
          ))}
        </div>

        <button
          type="button"
          onClick={handleCompareContexts}
          disabled={comparing || !sourceText.trim()}
          className="inline-flex h-8 items-center gap-1.5 rounded-lg border bg-paper px-3 text-xs font-medium text-ink-primary hover:bg-raised disabled:opacity-50 folio-transition"
          style={{ borderColor: "var(--border-strong)" }}
        >
          {comparing ? (
            <RefreshCw size={14} strokeWidth={1.5} className="animate-spin" />
          ) : (
            <Columns3 size={14} strokeWidth={1.5} className="text-vermilion" />
          )}
          <span>So sánh câu này ở mọi ngữ cảnh</span>
        </button>
      </section>

      {/* Thẻ giải thích từ đa nghĩa đang chọn */}
      {activeTerm && (
        <section
          className="mt-5 rounded-xl border bg-paper p-4 folio-enter"
          style={{ borderColor: "var(--border-strong)" }}
        >
          <div className="flex items-center justify-between gap-3">
            <div>
              <span className="text-xs text-ink-muted">
                Sắc thái từ đa nghĩa trong câu:
              </span>
              <h2 className="font-serif text-lg font-medium text-ink-primary">
                {activeTerm.term}
              </h2>
            </div>
            <button
              type="button"
              onClick={() => onJumpToDictionary(activeTerm.term)}
              className="rounded-lg border bg-canvas px-2.5 py-1 text-xs font-medium text-ink-primary hover:bg-raised folio-transition"
              style={{ borderColor: "var(--border-strong)" }}
            >
              Mở trong từ điển
            </button>
          </div>

          <div className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
            <div
              className="rounded-lg border bg-canvas p-2.5"
              style={{ borderColor: "var(--accent-vermilion)" }}
            >
              <div className="font-mono text-[11px] font-medium text-vermilion">
                {DOMAIN_LABELS_VI[activeTerm.active_domain] ??
                  activeTerm.active_domain}{" "}
                (đang dùng)
              </div>
              <div className="mt-0.5 text-sm font-medium text-ink-primary">
                {activeTerm.active_meaning}
              </div>
            </div>

            {activeTerm.other_meanings.map((om, idx) => (
              <div
                key={idx}
                className="rounded-lg border bg-canvas p-2.5"
                style={{ borderColor: "var(--border-hairline)" }}
              >
                <div className="font-mono text-[11px] text-ink-muted">
                  {DOMAIN_LABELS_VI[om.domain] ?? om.domain}
                </div>
                <div className="mt-0.5 text-sm text-ink-primary">
                  {om.meaning}
                </div>
              </div>
            ))}
          </div>
        </section>
      )}

      {/* Bảng đối chiếu đa ngữ cảnh */}
      {comparisons.length > 0 && (
        <section className="mt-5 pb-8 folio-enter">
          <h2 className="mb-2.5 text-sm font-medium text-ink-primary">
            Đối chiếu cùng câu theo từng ngữ cảnh
          </h2>
          <div className="grid grid-cols-1 gap-3 md:grid-cols-2 xl:grid-cols-3">
            {comparisons.map((item) => (
              <div
                key={item.context}
                className="rounded-xl border bg-paper p-3.5"
                style={{ borderColor: "var(--border-hairline)" }}
              >
                <div className="flex items-center justify-between">
                  <span className="font-mono text-xs font-medium text-vermilion">
                    {item.context_label}
                  </span>
                  <button
                    type="button"
                    onClick={() => setCtxMode(item.context)}
                    className="text-xs text-ink-muted hover:text-ink-primary folio-transition"
                  >
                    Áp dụng
                  </button>
                </div>
                <p className="mt-1.5 text-sm leading-6 text-ink-primary">
                  {item.translated_text}
                </p>
              </div>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}
