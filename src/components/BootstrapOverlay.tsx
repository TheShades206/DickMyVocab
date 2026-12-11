import logoDark from "../assets/logo-dark.png";
import logoLight from "../assets/logo-light.png";
import type { BootstrapStatus } from "../types/dictionary";

interface Props {
  status: BootstrapStatus;
  theme?: "light" | "dark";
}

export function BootstrapOverlay({ status, theme = "light" }: Props) {
  if (status.ready) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-canvas px-6">
      <div
        className="w-full max-w-md rounded-2xl border bg-paper p-6"
        style={{ borderColor: "var(--border-strong)", boxShadow: "var(--shadow-paper)" }}
      >
        <div className="flex items-center gap-3">
          <div
            className="flex h-10 w-10 shrink-0 items-center justify-center overflow-hidden rounded-lg border bg-raised"
            style={{ borderColor: "var(--border-strong)" }}
          >
            <img
              src={theme === "dark" ? logoDark : logoLight}
              alt="DickMyVocab"
              className="h-full w-full object-cover"
            />
          </div>
          <div>
            <h1 className="font-serif text-lg font-medium text-ink-primary">
              DickMyVocab
            </h1>
            <p className="text-xs text-ink-muted">
              Từ điển song ngữ Anh – Việt theo ngữ cảnh
            </p>
          </div>
        </div>

        <div className="mt-6">
          <div className="flex items-center justify-between text-xs text-ink-secondary">
            <span>{status.message}</span>
            <span className="font-mono tabular-nums text-ink-primary">
              {status.percent}%
            </span>
          </div>
          <div className="mt-2 h-2 w-full overflow-hidden rounded bg-raised">
            <div
              className="h-full rounded bg-vermilion folio-transition"
              style={{ width: `${Math.max(4, status.percent)}%` }}
            />
          </div>
          <p className="mt-3 text-xs text-ink-muted">
            Quá trình giải nén chỉ diễn ra một lần khi khởi chạy phiên bản dữ liệu mới.
          </p>
        </div>
      </div>
    </div>
  );
}
