import { ChevronDown, ChevronUp, X } from "lucide-react";
import { useEffect, useState } from "react";
import logoDark from "../assets/logo-dark.png";
import logoLight from "../assets/logo-light.png";
import { APP_VERSION, CHANGELOG_RELEASES } from "../data/changelog";

interface Props {
  open: boolean;
  theme?: "light" | "dark";
  onClose: () => void;
  onHideUntilNextVersion: () => void;
}

export function ChangelogModal({
  open,
  theme = "light",
  onClose,
  onHideUntilNextVersion,
}: Props) {
  const [showOlder, setShowOlder] = useState(false);

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  const latest = CHANGELOG_RELEASES[0];
  const older = CHANGELOG_RELEASES.slice(1);

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="changelog-modal-title"
      className="fixed inset-0 z-50 flex items-center justify-center p-4"
      style={{ backgroundColor: "rgba(18, 17, 15, 0.45)" }}
      onClick={onClose}
    >
      <div
        className="flex max-h-[85vh] w-full max-w-xl flex-col overflow-hidden rounded-2xl border bg-paper folio-enter"
        style={{
          borderColor: "var(--border-strong)",
          boxShadow: "var(--shadow-popover)",
        }}
        onClick={(e) => e.stopPropagation()}
      >
        {/* Đầu popup */}
        <header className="flex items-start justify-between gap-4 px-6 pt-5 pb-4">
          <div className="flex items-center gap-3">
            <div
              className="flex h-9 w-9 shrink-0 items-center justify-center overflow-hidden rounded-lg border bg-raised"
              style={{ borderColor: "var(--border-strong)" }}
            >
              <img
                src={theme === "dark" ? logoDark : logoLight}
                alt="DickMyVocab"
                className="h-full w-full object-cover"
              />
            </div>
            <div>
              <div className="flex items-center gap-2">
                <h2
                  id="changelog-modal-title"
                  className="font-serif text-xl font-medium text-ink-primary"
                >
                  Nhật ký cập nhật
                </h2>
                <span
                  className="rounded border bg-raised px-1.5 py-0.5 font-mono text-[11px] font-medium text-vermilion"
                  style={{ borderColor: "var(--border-strong)" }}
                >
                  v{APP_VERSION}
                </span>
              </div>
              <p className="mt-0.5 text-xs text-ink-muted">
                DickMyVocab — Cập nhật ngày {latest.date}
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={onClose}
            aria-label="Đóng cửa sổ"
            className="rounded-lg p-1.5 text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition"
          >
            <X size={16} strokeWidth={1.5} />
          </button>
        </header>

        <div className="mx-6 editorial-double-rule" />

        {/* Nội dung thay đổi */}
        <div className="min-h-0 flex-1 overflow-y-auto px-6 py-4">
          <div>
            <h3 className="font-serif text-base font-medium text-ink-primary">
              {latest.title}
            </h3>
            <ul className="mt-3 space-y-2.5">
              {latest.highlights.map((item, idx) => (
                <li
                  key={idx}
                  className="flex items-start gap-2.5 text-[13.5px] leading-6 text-ink-secondary"
                >
                  <span className="mt-0.5 w-5 shrink-0 font-mono text-xs text-vermilion tabular-nums">
                    {idx + 1}.
                  </span>
                  <span>{item}</span>
                </li>
              ))}
            </ul>
          </div>

          {older.length > 0 && (
            <div
              className="mt-5 border-t pt-3"
              style={{ borderColor: "var(--border-hairline)" }}
            >
              <button
                type="button"
                onClick={() => setShowOlder((v) => !v)}
                className="inline-flex items-center gap-1.5 text-xs font-medium text-ink-muted hover:text-ink-primary folio-transition"
              >
                {showOlder ? (
                  <ChevronUp size={14} strokeWidth={1.5} />
                ) : (
                  <ChevronDown size={14} strokeWidth={1.5} />
                )}
                <span>
                  {showOlder
                    ? "Ẩn các phiên bản trước"
                    : `Xem lịch sử phiên bản trước (${older.length})`}
                </span>
              </button>

              {showOlder && (
                <div className="mt-3 space-y-4">
                  {older.map((rel) => (
                    <div
                      key={rel.version}
                      className="rounded-xl border bg-canvas p-3.5"
                      style={{ borderColor: "var(--border-hairline)" }}
                    >
                      <div className="flex items-center justify-between gap-2">
                        <span className="font-mono text-xs font-medium text-ink-primary">
                          v{rel.version}
                        </span>
                        <span className="font-mono text-[11px] text-ink-muted">
                          {rel.date}
                        </span>
                      </div>
                      <div className="mt-1 text-xs font-medium text-ink-secondary">
                        {rel.title}
                      </div>
                      <ul className="mt-2 space-y-1 text-xs leading-5 text-ink-muted">
                        {rel.highlights.map((h, i) => (
                          <li key={i}>• {h}</li>
                        ))}
                      </ul>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>

        {/* Chân popup */}
        <footer
          className="flex flex-wrap items-center justify-between gap-3 border-t bg-canvas px-6 py-3.5"
          style={{ borderColor: "var(--border-hairline)" }}
        >
          <button
            type="button"
            onClick={onHideUntilNextVersion}
            className="text-xs font-medium text-ink-muted hover:text-ink-primary folio-transition"
          >
            Ẩn tới bản cập nhật tiếp theo
          </button>

          <div className="flex items-center gap-2">
            <span className="keycap">Esc</span>
            <button
              type="button"
              onClick={onClose}
              className="h-8 rounded-lg bg-vermilion px-4 text-xs font-medium text-paper hover:opacity-90 folio-transition"
            >
              Đóng
            </button>
          </div>
        </footer>
      </div>
    </div>
  );
}
