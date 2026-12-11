import { listen } from "@tauri-apps/api/event";
import { ArrowUpRight, Search, Volume2, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { api, speakViaWebSpeech } from "../lib/api";
import type { EntryDetail, SearchHit, TranslateResult } from "../types/dictionary";

export function QuickLookupWindow() {
  const [text, setText] = useState("");
  const [hits, setHits] = useState<SearchHit[]>([]);
  const [entry, setEntry] = useState<EntryDetail | null>(null);
  const [translation, setTranslation] = useState<TranslateResult | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const reqSeqRef = useRef(0);

  useEffect(() => {
    api
      .getSettings()
      .then((s) => {
        document.documentElement.setAttribute("data-theme", s.theme || "light");
      })
      .catch(() => {});

    const unlistenPromise = listen<string>("quick-lookup-clipboard", (ev) => {
      const clip = (ev.payload || "").trim();
      if (clip && clip.length <= 280) {
        setText(clip);
      }
      setTimeout(() => {
        inputRef.current?.focus();
        inputRef.current?.select();
      }, 40);
    });

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        api.hideQuickPopup();
      }
    };
    window.addEventListener("keydown", onKeyDown);

    return () => {
      window.removeEventListener("keydown", onKeyDown);
      unlistenPromise.then((fn) => fn());
    };
  }, []);

  useEffect(() => {
    const q = text.trim();
    if (!q) {
      reqSeqRef.current += 1;
      setHits([]);
      setEntry(null);
      setTranslation(null);
      return;
    }

    let cancelled = false;
    const seq = ++reqSeqRef.current;
    const isSentence = q.split(/\s+/).length >= 3;
    const timer = setTimeout(async () => {
      if (cancelled || seq !== reqSeqRef.current) return;
      if (isSentence) {
        setEntry(null);
        setHits([]);
        const tr = await api.translateContext(q, "auto", "auto");
        if (!cancelled && seq === reqSeqRef.current) setTranslation(tr);
      } else {
        setTranslation(null);
        const res = await api.searchDictionary(q, "auto", undefined, 8);
        if (cancelled || seq !== reqSeqRef.current) return;
        setHits(res.hits);
        if (res.hits.length > 0) {
          const det = await api.getEntryDetail(res.hits[0].id);
          if (!cancelled && seq === reqSeqRef.current) setEntry(det);
        } else {
          setEntry(null);
          const tr = await api.translateContext(q, "auto", "auto");
          if (!cancelled && seq === reqSeqRef.current) setTranslation(tr);
        }
      }
    }, 160);

    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [text]);

  return (
    <div className="flex h-full w-full flex-col overflow-hidden bg-canvas text-ink-primary">
      {/* Thanh nhập tra nhanh */}
      <div
        className="flex items-center gap-2 border-b bg-paper px-3 py-2.5"
        style={{ borderColor: "var(--border-strong)" }}
      >
        <Search size={15} strokeWidth={1.5} className="text-ink-muted" />
        <input
          ref={inputRef}
          type="text"
          value={text}
          onChange={(e) => setText(e.target.value)}
          placeholder="Tra từ hoặc dịch nhanh Anh ↔ Việt..."
          className="h-7 flex-1 bg-transparent text-sm text-ink-primary placeholder:text-ink-muted focus:outline-none"
        />
        <span className="keycap">Esc</span>
        <button
          type="button"
          onClick={() => api.hideQuickPopup()}
          className="rounded p-1 text-ink-muted hover:bg-raised hover:text-ink-primary"
          aria-label="Đóng cửa sổ tra nhanh"
        >
          <X size={14} strokeWidth={1.5} />
        </button>
      </div>

      {/* Kết quả */}
      <div className="min-h-0 flex-1 overflow-y-auto p-4">
        {entry ? (
          <div>
            <div className="flex items-baseline justify-between gap-2">
              <div className="flex items-baseline gap-2">
                <h2 className="font-serif text-2xl font-semibold text-ink-primary">
                  {entry.word}
                </h2>
                <span className="font-mono text-xs text-ink-muted">
                  {entry.ipa_us || entry.ipa_uk || entry.ipa_vi}
                </span>
              </div>
              <div className="flex items-center gap-1">
                <button
                  type="button"
                  onClick={() =>
                    speakViaWebSpeech(
                      entry.word,
                      entry.direction === "en_vi" ? "en-US" : "vi-VN"
                    )
                  }
                  className="rounded p-1.5 text-ink-muted hover:bg-raised hover:text-ink-primary"
                  title="Phát âm"
                >
                  <Volume2 size={14} strokeWidth={1.5} />
                </button>
                <button
                  type="button"
                  onClick={() => api.openMainWithWord(entry.word)}
                  className="inline-flex items-center gap-1 rounded border bg-paper px-2 py-1 text-xs text-ink-secondary hover:bg-raised"
                  style={{ borderColor: "var(--border-strong)" }}
                >
                  <span>Mở đầy đủ</span>
                  <ArrowUpRight size={13} strokeWidth={1.5} />
                </button>
              </div>
            </div>

            <div className="mt-3 space-y-2">
              {entry.senses.slice(0, 6).map((s, idx) => (
                <div key={s.id} className="text-sm leading-5">
                  <span className="mr-1.5 font-mono text-xs text-vermilion">
                    {s.pos}
                  </span>
                  <span className="text-ink-primary">
                    {idx + 1}. {s.definition}
                  </span>
                </div>
              ))}
            </div>

            {hits.length > 1 && (
              <div className="mt-4 flex flex-wrap gap-1.5">
                {hits.slice(1, 6).map((h) => (
                  <button
                    key={h.id}
                    type="button"
                    onClick={async () => {
                      const det = await api.getEntryDetail(h.id);
                      setEntry(det);
                    }}
                    className="rounded border bg-paper px-2 py-0.5 text-xs text-ink-secondary hover:bg-raised"
                    style={{ borderColor: "var(--border-hairline)" }}
                  >
                    {h.word}
                  </button>
                ))}
              </div>
            )}
          </div>
        ) : translation ? (
          <div>
            <div className="flex items-center justify-between text-xs text-ink-muted">
              <span>
                Dịch theo ngữ cảnh:{" "}
                <strong className="font-medium text-vermilion">
                  {translation.resolved_context}
                </strong>
              </span>
              <button
                type="button"
                onClick={() => api.openMainWithWord(text)}
                className="inline-flex items-center gap-1 text-ink-secondary hover:text-ink-primary"
              >
                <span>Mở rộng</span>
                <ArrowUpRight size={13} strokeWidth={1.5} />
              </button>
            </div>
            <p className="mt-2.5 text-base leading-6 text-ink-primary">
              {translation.translated_text}
            </p>
            {translation.adjustments.length > 0 && (
              <div className="mt-3 space-y-1 border-t pt-2 text-xs text-ink-secondary">
                {translation.adjustments.map((a, i) => (
                  <div key={i}>• {a.reason}</div>
                ))}
              </div>
            )}
          </div>
        ) : (
          <p className="text-xs text-ink-muted">
            Sao chép một từ hoặc câu rồi nhấn Ctrl+Shift+D ở bất kỳ ứng dụng nào để tra ngay tại đây.
          </p>
        )}
      </div>
    </div>
  );
}
