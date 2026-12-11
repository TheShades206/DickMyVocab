import { Download, Search, Trash2 } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { api } from "../lib/api";
import type { BookmarkItem } from "../types/dictionary";

interface Props {
  onOpenWord: (word: string) => void;
}

export function VocabularyNotebookView({ onOpenWord }: Props) {
  const [items, setItems] = useState<BookmarkItem[]>([]);
  const [filter, setFilter] = useState("");
  const [editingKey, setEditingKey] = useState<string | null>(null);
  const [noteDraft, setNoteDraft] = useState("");
  const [exportMessage, setExportMessage] = useState<string | null>(null);

  const loadBookmarks = async () => {
    const list = await api.getBookmarks();
    setItems(list);
  };

  useEffect(() => {
    loadBookmarks().catch(() => {});
  }, []);

  const filtered = useMemo(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return items;
    return items.filter(
      (b) =>
        b.word.toLowerCase().includes(q) ||
        b.preview.toLowerCase().includes(q) ||
        b.note.toLowerCase().includes(q)
    );
  }, [items, filter]);

  const handleDelete = async (b: BookmarkItem) => {
    await api.toggleBookmark(b.entry_id, b.word, b.direction, b.ipa, b.preview);
    setItems((prev) =>
      prev.filter((x) => !(x.word === b.word && x.direction === b.direction))
    );
  };

  const handleSaveNote = async (b: BookmarkItem) => {
    await api.updateBookmarkNote(b.word, b.direction, noteDraft);
    setItems((prev) =>
      prev.map((x) =>
        x.word === b.word && x.direction === b.direction
          ? { ...x, note: noteDraft }
          : x
      )
    );
    setEditingKey(null);
  };

  const handleExport = async (format: "csv" | "json") => {
    const content = await api.exportBookmarks(format);
    const blob = new Blob([content], {
      type: format === "csv" ? "text/csv;charset=utf-8;" : "application/json",
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `dickmyvocab-bookmarks.${format}`;
    a.click();
    URL.revokeObjectURL(url);
    setExportMessage(`Đã xuất ${items.length} mục từ (${format.toUpperCase()})`);
    setTimeout(() => setExportMessage(null), 2500);
  };

  return (
    <div className="flex h-full min-h-0 flex-col overflow-x-hidden overflow-y-auto px-5 py-5 sm:px-7">
      <header className="flex flex-wrap items-center justify-between gap-3 pb-4">
        <div>
          <h1 className="font-serif text-2xl font-medium text-ink-primary">
            Sổ tay từ vựng
          </h1>
          <p className="mt-0.5 text-xs text-ink-muted tabular-nums">
            {items.length} từ đã lưu
          </p>
        </div>

        <div className="flex items-center gap-2">
          {exportMessage && (
            <span className="text-xs text-ink-secondary">{exportMessage}</span>
          )}
          <button
            type="button"
            onClick={() => handleExport("csv")}
            disabled={items.length === 0}
            className="inline-flex h-8 items-center gap-1.5 rounded-lg border bg-paper px-3 text-xs font-medium text-ink-secondary hover:bg-raised hover:text-ink-primary disabled:opacity-40 folio-transition"
            style={{ borderColor: "var(--border-strong)" }}
          >
            <Download size={14} strokeWidth={1.5} />
            <span>Xuất CSV</span>
          </button>
          <button
            type="button"
            onClick={() => handleExport("json")}
            disabled={items.length === 0}
            className="inline-flex h-8 items-center gap-1.5 rounded-lg border bg-paper px-3 text-xs font-medium text-ink-secondary hover:bg-raised hover:text-ink-primary disabled:opacity-40 folio-transition"
            style={{ borderColor: "var(--border-strong)" }}
          >
            <Download size={14} strokeWidth={1.5} />
            <span>Xuất JSON</span>
          </button>
        </div>
      </header>

      <div className="relative mb-4 w-full max-w-xl">
        <Search
          size={15}
          strokeWidth={1.5}
          className="pointer-events-none absolute left-3 top-2.5 text-ink-muted"
        />
        <input
          type="text"
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
          placeholder="Lọc trong sổ từ vựng..."
          className="h-9 w-full rounded-lg border bg-paper pl-9 pr-3 text-sm text-ink-primary placeholder:text-ink-muted focus:outline-none"
          style={{ borderColor: "var(--border-strong)" }}
        />
      </div>

      {filtered.length === 0 ? (
        <div
          className="rounded-2xl border bg-paper p-8 text-center"
          style={{ borderColor: "var(--border-hairline)" }}
        >
          <p className="font-serif text-lg text-ink-primary">
            Sổ tay chưa có từ nào
          </p>
          <p className="mt-1 text-xs text-ink-muted">
            Khi tra từ điển, hãy nhấn nút "Lưu sổ từ" để ghi lại các từ vựng quan trọng và thêm ghi chú cá nhân.
          </p>
        </div>
      ) : (
        <div className="grid grid-cols-1 gap-3 pb-8 md:grid-cols-2 xl:grid-cols-3">
          {filtered.map((b) => {
            const key = `${b.word}__${b.direction}`;
            const isEditing = editingKey === key;
            const isEn = b.direction === "en_vi";
            return (
              <div
                key={key}
                className="flex flex-col justify-between rounded-xl border bg-paper p-4"
                style={{ borderColor: "var(--border-hairline)" }}
              >
                <div>
                  <div className="flex items-start justify-between gap-2">
                    <button
                      type="button"
                      onClick={() => onOpenWord(b.word)}
                      className="text-left"
                    >
                      <div className="flex items-center gap-2">
                        <span
                          className="h-2 w-2 rounded-full"
                          style={{
                            backgroundColor: isEn
                              ? "var(--ink-indigo)"
                              : "var(--accent-vermilion)",
                          }}
                        />
                        <span className="font-serif text-lg font-medium text-ink-primary hover:text-vermilion folio-transition">
                          {b.word}
                        </span>
                        {b.ipa && (
                          <span className="font-mono text-xs text-ink-muted">
                            {b.ipa}
                          </span>
                        )}
                      </div>
                    </button>
                    <button
                      type="button"
                      onClick={() => handleDelete(b)}
                      title="Xóa khỏi sổ"
                      className="rounded p-1 text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition"
                    >
                      <Trash2 size={14} strokeWidth={1.5} />
                    </button>
                  </div>

                  {b.preview && (
                    <p className="mt-1.5 text-sm text-ink-secondary">
                      {b.preview}
                    </p>
                  )}
                </div>

                <div
                  className="mt-3 border-t pt-2.5"
                  style={{ borderColor: "var(--border-hairline)" }}
                >
                  {isEditing ? (
                    <div className="flex items-center gap-2">
                      <input
                        type="text"
                        value={noteDraft}
                        onChange={(e) => setNoteDraft(e.target.value)}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") handleSaveNote(b);
                          if (e.key === "Escape") setEditingKey(null);
                        }}
                        autoFocus
                        placeholder="Nhập ghi chú nhớ từ..."
                        className="h-7 flex-1 rounded border bg-canvas px-2 text-xs text-ink-primary focus:outline-none"
                        style={{ borderColor: "var(--border-strong)" }}
                      />
                      <button
                        type="button"
                        onClick={() => handleSaveNote(b)}
                        className="h-7 rounded bg-vermilion px-2.5 text-xs font-medium text-paper"
                      >
                        Lưu
                      </button>
                    </div>
                  ) : (
                    <button
                      type="button"
                      onClick={() => {
                        setEditingKey(key);
                        setNoteDraft(b.note);
                      }}
                      className="text-left text-xs text-ink-muted hover:text-ink-primary folio-transition"
                    >
                      {b.note ? `Ghi chú: ${b.note}` : "Thêm ghi chú cá nhân..."}
                    </button>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
