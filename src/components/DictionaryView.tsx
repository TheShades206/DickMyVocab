import {
  ArrowRight,
  BookOpen,
  Clock,
  Search,
  Trash2,
  X,
} from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api } from "../lib/api";
import {
  type DictionaryStats,
  type DirectionMode,
  type EntryDetail,
  type FontSizeOption,
  type HistoryItem,
  type OnlineEnrichment,
  type SearchHit,
} from "../types/dictionary";
import { DirectionToggle } from "./DirectionToggle";
import { EntrySpecimenSheet } from "./EntrySpecimenSheet";

interface Props {
  stats: DictionaryStats | null;
  fontSize: FontSizeOption;
  onlineEnrichment: boolean;
  offlineMode: boolean;
  externalWordTrigger: string | null;
  onConsumeExternalWord: () => void;
}

const SAMPLE_WORDS = [
  { word: "bank", hint: "ngân hàng / bờ sông" },
  { word: "branch", hint: "nhánh mã / chi nhánh" },
  { word: "commit", hint: "ghi nhận / cam kết" },
  { word: "interest", hint: "lãi suất / sở thích" },
  { word: "phát triển", hint: "develop / grow" },
];

export function DictionaryView({
  stats,
  fontSize,
  onlineEnrichment,
  offlineMode,
  externalWordTrigger,
  onConsumeExternalWord,
}: Props) {
  const [query, setQuery] = useState("");
  const [dirMode, setDirMode] = useState<DirectionMode>("auto");
  const [domainFilter, setDomainFilter] = useState<string>("all");
  const [hits, setHits] = useState<SearchHit[]>([]);
  const [activeIndex, setActiveIndex] = useState<number>(0);
  const [selectedEntry, setSelectedEntry] = useState<EntryDetail | null>(null);
  const [enrichment, setEnrichment] = useState<OnlineEnrichment | null>(null);
  const [history, setHistory] = useState<HistoryItem[]>([]);
  const [searching, setSearching] = useState(false);

  const inputRef = useRef<HTMLInputElement>(null);
  const searchSeqRef = useRef(0);
  const selectedEntryIdRef = useRef<number | null>(null);

  useEffect(() => {
    selectedEntryIdRef.current = selectedEntry?.id ?? null;
  }, [selectedEntry]);

  const loadHistory = async () => {
    try {
      const list = await api.getHistory(30);
      setHistory(list);
    } catch {
      // Bỏ qua nếu chưa có dữ liệu
    }
  };

  useEffect(() => {
    loadHistory();
  }, []);

  // Phím tắt toàn cửa sổ: Ctrl+K tập trung vào thanh tìm kiếm
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        inputRef.current?.focus();
        inputRef.current?.select();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  // Nhận từ khóa từ Quick Popup hoặc màn hình khác
  useEffect(() => {
    if (externalWordTrigger) {
      setQuery(externalWordTrigger);
      onConsumeExternalWord();
      inputRef.current?.focus();
    }
  }, [externalWordTrigger, onConsumeExternalWord]);

  // Tìm kiếm tức thì khi người dùng gõ (debounce + sequence guard tránh lag & race condition)
  useEffect(() => {
    const q = query.trim();
    if (!q) {
      searchSeqRef.current += 1;
      setHits([]);
      setSearching(false);
      return;
    }

    let cancelled = false;
    const seq = ++searchSeqRef.current;
    const timer = setTimeout(async () => {
      if (cancelled || seq !== searchSeqRef.current) return;
      setSearching(true);
      try {
        const res = await api.searchDictionary(
          q,
          dirMode,
          domainFilter === "all" ? undefined : domainFilter,
          28
        );
        if (cancelled || seq !== searchSeqRef.current) return;
        setHits(res.hits);
        setActiveIndex(0);
        // Tự động mở kết quả đầu tiên nếu khớp chính xác và chưa mở
        if (
          res.hits.length > 0 &&
          res.hits[0].match_kind === "exact" &&
          res.hits[0].id !== selectedEntryIdRef.current
        ) {
          openEntry(res.hits[0], false);
        }
      } finally {
        if (!cancelled && seq === searchSeqRef.current) {
          setSearching(false);
        }
      }
    }, 130);

    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [query, dirMode, domainFilter]);

  const openEntry = async (hit: SearchHit, recordHistory = true) => {
    try {
      const detail = await api.getEntryDetail(hit.id);
      setSelectedEntry(detail);
      setEnrichment(null);

      if (recordHistory) {
        await api.addHistory(detail.word, detail.direction, detail.id);
        loadHistory();
      }

      if (
        !offlineMode &&
        onlineEnrichment &&
        detail.direction === "en_vi" &&
        !detail.word.includes(" ")
      ) {
        api
          .enrichEntry(detail.word, detail.direction)
          .then((enr) => setEnrichment(enr))
          .catch(() => {});
      }
    } catch {
      // Bỏ qua lỗi đọc lẻ
    }
  };

  const handleToggleBookmark = useCallback(async () => {
    setSelectedEntry((cur) => {
      if (!cur) return cur;
      const ipa = cur.ipa_us || cur.ipa_uk || cur.ipa_vi || "";
      const preview = cur.senses[0]?.definition ?? "";
      api
        .toggleBookmark(cur.id, cur.word, cur.direction, ipa, preview)
        .then((bookmarked) => {
          setSelectedEntry((latest) =>
            latest && latest.id === cur.id
              ? { ...latest, is_bookmarked: bookmarked }
              : latest
          );
        })
        .catch(() => {});
      return cur;
    });
  }, []);

  const handleCrossLookup = useCallback((word: string) => {
    setDirMode("auto");
    setQuery(word);
    inputRef.current?.focus();
  }, []);

  const handleInputKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Tab") {
      e.preventDefault();
      const order: DirectionMode[] = ["auto", "en_vi", "vi_en"];
      setDirMode(order[(order.indexOf(dirMode) + 1) % order.length]);
      return;
    }
    if (e.key === "ArrowDown" && hits.length > 0) {
      e.preventDefault();
      const next = Math.min(hits.length - 1, activeIndex + 1);
      setActiveIndex(next);
      openEntry(hits[next], false);
      return;
    }
    if (e.key === "ArrowUp" && hits.length > 0) {
      e.preventDefault();
      const prev = Math.max(0, activeIndex - 1);
      setActiveIndex(prev);
      openEntry(hits[prev], false);
      return;
    }
    if (e.key === "Enter" && hits.length > 0) {
      e.preventDefault();
      const target = hits[activeIndex] ?? hits[0];
      openEntry(target, true);
    }
  };

  const listItems = useMemo(() => {
    if (query.trim().length > 0) return { kind: "hits" as const, items: hits };
    return { kind: "history" as const, items: history };
  }, [query, hits, history]);

  return (
    <div className="flex h-full min-h-0 flex-col">
      {/* Thanh công cụ tìm kiếm cố định trên đầu */}
      <header
        className="flex flex-wrap items-center justify-between gap-3 border-b bg-canvas px-5 py-3 sm:px-7"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        <div className="relative flex min-w-0 flex-1 items-center">
          <Search
            size={16}
            strokeWidth={1.5}
            className="pointer-events-none absolute left-3 text-ink-muted"
          />
          <input
            ref={inputRef}
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={handleInputKeyDown}
            placeholder="Tra từ tiếng Anh hoặc tiếng Việt (có dấu hoặc không dấu)"
            className="h-9 w-full rounded-lg border bg-paper pl-9 pr-20 text-sm text-ink-primary placeholder:text-ink-muted focus:outline-none focus:ring-1 focus:ring-[var(--accent-vermilion)]"
            style={{ borderColor: "var(--border-strong)" }}
          />
          <div className="absolute right-2 flex items-center gap-1.5">
            {query && (
              <button
                type="button"
                onClick={() => setQuery("")}
                aria-label="Xóa từ khóa"
                className="rounded p-1 text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition"
              >
                <X size={14} strokeWidth={1.5} />
              </button>
            )}
            <span className="keycap">Ctrl+K</span>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <DirectionToggle mode={dirMode} onChange={setDirMode} />
          <select
            aria-label="Lọc theo lĩnh vực"
            value={domainFilter}
            onChange={(e) => setDomainFilter(e.target.value)}
            className="h-9 rounded-lg border bg-paper px-2.5 text-xs font-medium text-ink-secondary focus:outline-none"
            style={{ borderColor: "var(--border-strong)" }}
          >
            <option value="all">Mọi lĩnh vực</option>
            <option value="tech">Kỹ thuật / IT</option>
            <option value="finance">Tài chính</option>
            <option value="business">Công việc / Kinh doanh</option>
            <option value="academic">Học thuật</option>
            <option value="casual">Đời thường</option>
          </select>
        </div>
      </header>

      {/* Thân chia 2 cột: Danh sách mục từ trái + Trang mục từ phải */}
      <div className="flex min-h-0 flex-1 overflow-hidden">
        <aside
          className="flex w-52 shrink-0 flex-col border-r bg-canvas sm:w-64 xl:w-72"
          style={{ borderColor: "var(--border-hairline)" }}
        >
          <div
            className="flex h-10 items-center justify-between border-b px-4"
            style={{ borderColor: "var(--border-hairline)" }}
          >
            <span className="flex items-center gap-1.5 text-xs font-medium text-ink-secondary">
              {listItems.kind === "hits" ? (
                <>
                  <span>Kết quả</span>
                  <span className="font-mono text-ink-muted tabular-nums">
                    {searching ? "..." : hits.length}
                  </span>
                </>
              ) : (
                <>
                  <Clock size={14} strokeWidth={1.5} className="text-ink-muted" />
                  <span>Tra cứu gần đây</span>
                </>
              )}
            </span>

            {listItems.kind === "history" && history.length > 0 && (
              <button
                type="button"
                onClick={async () => {
                  await api.clearHistory();
                  setHistory([]);
                }}
                title="Xóa lịch sử"
                className="rounded p-1 text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition"
              >
                <Trash2 size={13} strokeWidth={1.5} />
              </button>
            )}
          </div>

          <div className="min-h-0 flex-1 overflow-y-auto p-2">
            {listItems.kind === "hits" ? (
              hits.length === 0 ? (
                <div className="px-3 py-6 text-xs leading-5 text-ink-muted">
                  {searching
                    ? "Đang tìm trong kho từ điển..."
                    : "Không có mục từ khớp trực tiếp. Bạn có thể chuyển sang tab Dịch ngữ cảnh để dịch cả cụm hoặc câu."}
                </div>
              ) : (
                <ul className="space-y-0.5">
                  {hits.map((hit, idx) => {
                    const isSelected = selectedEntry?.id === hit.id || idx === activeIndex;
                    const isEn = hit.direction === "en_vi";
                    return (
                      <li key={hit.id}>
                        <button
                          type="button"
                          onClick={() => {
                            setActiveIndex(idx);
                            openEntry(hit, true);
                          }}
                          className={`flex w-full items-start gap-2.5 rounded-lg px-2.5 py-2 text-left folio-transition ${
                            isSelected
                              ? "bg-paper border"
                              : "hover:bg-raised"
                          }`}
                          style={
                            isSelected
                              ? {
                                  borderColor: "var(--border-strong)",
                                  boxShadow: "var(--shadow-paper)",
                                }
                              : undefined
                          }
                        >
                          <span
                            className="mt-1.5 h-2 w-2 shrink-0 rounded-full"
                            title={isEn ? "Anh → Việt" : "Việt → Anh"}
                            style={{
                              backgroundColor: isEn
                                ? "var(--ink-indigo)"
                                : "var(--accent-vermilion)",
                            }}
                          />
                          <div className="min-w-0 flex-1">
                            <div className="flex items-baseline justify-between gap-2">
                              <span className="truncate text-[13.5px] font-medium text-ink-primary">
                                {hit.word}
                              </span>
                              {hit.match_kind === "fuzzy" && (
                                <span className="font-mono text-[10px] text-ink-muted">
                                  gần đúng
                                </span>
                              )}
                            </div>
                            {hit.preview && (
                              <p className="mt-0.5 truncate text-xs text-ink-muted">
                                {hit.preview}
                              </p>
                            )}
                          </div>
                        </button>
                      </li>
                    );
                  })}
                </ul>
              )
            ) : history.length === 0 ? (
              <div className="px-3 py-6 text-xs leading-5 text-ink-muted">
                Các từ bạn vừa tra sẽ xuất hiện ở đây để mở lại nhanh chóng.
              </div>
            ) : (
              <ul className="space-y-0.5">
                {history.map((item) => {
                  const isEn = item.direction === "en_vi";
                  return (
                    <li key={item.id}>
                      <button
                        type="button"
                        onClick={() => {
                          if (item.entry_id) {
                            openEntry(
                              {
                                id: item.entry_id,
                                word: item.word,
                                direction: item.direction,
                                ipa: "",
                                preview: "",
                                sources: [],
                                domains: [],
                                match_kind: "history",
                              },
                              false
                            );
                          } else {
                            setQuery(item.word);
                          }
                        }}
                        className="flex h-8 w-full items-center gap-2.5 rounded-lg px-2.5 text-left hover:bg-raised folio-transition"
                      >
                        <span
                          className="h-1.5 w-1.5 shrink-0 rounded-full"
                          style={{
                            backgroundColor: isEn
                              ? "var(--ink-indigo)"
                              : "var(--accent-vermilion)",
                          }}
                        />
                        <span className="truncate text-[13px] text-ink-primary">
                          {item.word}
                        </span>
                      </button>
                    </li>
                  );
                })}
              </ul>
            )}
          </div>
        </aside>

        {/* Cột nội dung trang mục từ bên phải */}
        <main className="min-h-0 min-w-0 flex-1 overflow-x-hidden overflow-y-auto px-5 py-6 sm:px-8">
          {selectedEntry ? (
            <EntrySpecimenSheet
              entry={selectedEntry}
              enrichment={enrichment}
              fontSize={fontSize}
              onToggleBookmark={handleToggleBookmark}
              onCrossLookup={handleCrossLookup}
            />
          ) : (
            <div className="w-full pt-2 folio-enter">
              <div className="flex items-center gap-2 text-xs text-ink-muted">
                <BookOpen size={15} strokeWidth={1.5} className="text-vermilion" />
                <span>Từ điển song ngữ Anh ↔ Việt ngoại tuyến</span>
              </div>
              <h2 className="mt-2 font-serif text-3xl font-medium text-ink-primary">
                Trang tra cứu giấy mực
              </h2>
              <p className="mt-2 max-w-3xl text-sm leading-6 text-ink-secondary">
                Gõ bất kỳ từ tiếng Anh hoặc tiếng Việt vào ô tìm kiếm phía trên. Hỗ trợ gõ tiếng Việt không dấu, sửa lỗi chính tả nhẹ và phân biệt nghĩa theo từng lĩnh vực.
              </p>

              <div className="editorial-double-rule my-6" />

              {/* Thống kê kho từ điển thực tế */}
              {stats && (
                <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
                  <div
                    className="rounded-xl border bg-paper p-3.5"
                    style={{ borderColor: "var(--border-hairline)" }}
                  >
                    <div className="text-xs text-ink-muted">Tổng mục từ</div>
                    <div className="mt-1 font-mono text-2xl font-medium text-ink-primary tabular-nums">
                      {stats.entry_count.toLocaleString("vi-VN")}
                    </div>
                  </div>
                  <div
                    className="rounded-xl border bg-paper p-3.5"
                    style={{ borderColor: "var(--border-hairline)" }}
                  >
                    <div className="text-xs text-ink-muted">Anh → Việt</div>
                    <div
                      className="mt-1 font-mono text-2xl font-medium tabular-nums"
                      style={{ color: "var(--ink-indigo)" }}
                    >
                      {stats.en_vi_count.toLocaleString("vi-VN")}
                    </div>
                  </div>
                  <div
                    className="rounded-xl border bg-paper p-3.5"
                    style={{ borderColor: "var(--border-hairline)" }}
                  >
                    <div className="text-xs text-ink-muted">Việt → Anh</div>
                    <div className="mt-1 font-mono text-2xl font-medium text-vermilion tabular-nums">
                      {stats.vi_en_count.toLocaleString("vi-VN")}
                    </div>
                  </div>
                  <div
                    className="rounded-xl border bg-paper p-3.5"
                    style={{ borderColor: "var(--border-hairline)" }}
                  >
                    <div className="text-xs text-ink-muted">Định nghĩa & ví dụ</div>
                    <div className="mt-1 font-mono text-2xl font-medium text-ink-primary tabular-nums">
                      {(stats.sense_count + stats.example_count).toLocaleString("vi-VN")}
                    </div>
                  </div>
                </div>
              )}

              {/* Từ mẫu đa ngữ cảnh để trải nghiệm nhanh */}
              <div className="mt-7">
                <h3 className="text-xs font-medium text-ink-secondary">
                  Thử tra các từ đa nghĩa theo ngữ cảnh
                </h3>
                <div className="mt-2.5 grid grid-cols-1 gap-2.5 md:grid-cols-2 xl:grid-cols-3">
                  {SAMPLE_WORDS.map((item) => (
                    <button
                      key={item.word}
                      type="button"
                      onClick={() => handleCrossLookup(item.word)}
                      className="flex items-center justify-between rounded-xl border bg-paper px-4 py-3 text-left hover:bg-raised folio-transition"
                      style={{ borderColor: "var(--border-hairline)" }}
                    >
                      <div>
                        <div className="font-serif text-base font-medium text-ink-primary">
                          {item.word}
                        </div>
                        <div className="text-xs text-ink-muted">{item.hint}</div>
                      </div>
                      <ArrowRight size={15} strokeWidth={1.5} className="text-ink-muted" />
                    </button>
                  ))}
                </div>
              </div>

              {stats && stats.sources.length > 0 && (
                <p className="mt-6 font-mono text-[11px] text-ink-muted">
                  Nguồn tổng hợp: {stats.sources.join(" · ")} · Hồ sơ {stats.profile || "full"}
                </p>
              )}
            </div>
          )}
        </main>
      </div>
    </div>
  );
}
