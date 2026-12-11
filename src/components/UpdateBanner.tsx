import { ArrowDownToLine, ExternalLink, X } from "lucide-react";
import type { UpdateDownloadProgress, UpdateInfo } from "../types/dictionary";

interface Props {
  updateInfo: UpdateInfo;
  progress: UpdateDownloadProgress | null;
  downloading: boolean;
  onInstall: () => void;
  onDismiss: () => void;
}

export function UpdateBanner({
  updateInfo,
  progress,
  downloading,
  onInstall,
  onDismiss,
}: Props) {
  if (!updateInfo.has_update) return null;

  const sizeMb =
    updateInfo.asset_size > 0
      ? ` (${(updateInfo.asset_size / (1024 * 1024)).toFixed(1)} MB)`
      : "";

  return (
    <div
      className="flex flex-wrap items-center justify-between gap-3 border-b bg-raised px-5 py-2 text-xs"
      style={{ borderColor: "var(--border-strong)" }}
    >
      <div className="flex items-center gap-2.5 text-ink-primary">
        <span className="h-2 w-2 rounded-full bg-vermilion" />
        <span className="font-medium">
          Có phiên bản mới{" "}
          <span className="font-mono text-vermilion">
            v{updateInfo.latest_version}
          </span>
        </span>
        <span className="text-ink-muted">
          (hiện tại{" "}
          <span className="font-mono">v{updateInfo.current_version}</span>)
        </span>
        {downloading && progress && (
          <span className="font-mono text-ink-secondary tabular-nums">
            — {progress.status} {progress.percent}%
          </span>
        )}
      </div>

      <div className="flex items-center gap-2">
        {updateInfo.download_url ? (
          <button
            type="button"
            disabled={downloading}
            onClick={onInstall}
            className="inline-flex h-7 items-center gap-1.5 rounded-md bg-vermilion px-2.5 text-xs font-medium text-paper hover:opacity-90 disabled:opacity-60 folio-transition"
          >
            <ArrowDownToLine size={14} strokeWidth={1.5} />
            <span>
              {downloading ? "Đang tải..." : `Cập nhật ngay${sizeMb}`}
            </span>
          </button>
        ) : (
          <a
            href={updateInfo.html_url}
            target="_blank"
            rel="noreferrer"
            className="inline-flex h-7 items-center gap-1.5 rounded-md bg-vermilion px-2.5 text-xs font-medium text-paper"
          >
            <ExternalLink size={14} strokeWidth={1.5} />
            <span>Mở trang tải</span>
          </a>
        )}

        <button
          type="button"
          onClick={onDismiss}
          title="Để sau"
          aria-label="Đóng thông báo cập nhật"
          className="rounded p-1 text-ink-muted hover:bg-paper hover:text-ink-primary folio-transition"
        >
          <X size={14} strokeWidth={1.5} />
        </button>
      </div>
    </div>
  );
}
