import {
  ArrowDownToLine,
  BookOpen,
  Minus,
  Plus,
  RefreshCw,
  RotateCcw,
  Wifi,
  WifiOff,
} from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { APP_VERSION } from "../data/changelog";
import { api } from "../lib/api";
import type {
  AppSettings,
  ContextMode,
  DictionaryStats,
  FontSizeOption,
  UpdateDownloadProgress,
  UpdateInfo,
} from "../types/dictionary";

interface Props {
  settings: AppSettings;
  stats: DictionaryStats | null;
  updateInfo: UpdateInfo | null;
  updateProgress: UpdateDownloadProgress | null;
  downloadingUpdate: boolean;
  onUpdateSettings: (next: AppSettings) => Promise<void>;
  onCheckUpdates: () => Promise<UpdateInfo | null>;
  onInstallUpdate: (info: UpdateInfo) => Promise<void>;
  onOpenChangelog: () => void;
}

const SCALE_PRESETS = [85, 90, 100, 110, 120, 130];

const FONT_SIZE_OPTIONS: Array<{ id: FontSizeOption; label: string }> = [
  { id: "small", label: "Nhỏ" },
  { id: "medium", label: "Vừa" },
  { id: "large", label: "Lớn" },
  { id: "xlarge", label: "Rất lớn" },
];

export function SettingsView({
  settings,
  stats,
  updateInfo,
  updateProgress,
  downloadingUpdate,
  onUpdateSettings,
  onCheckUpdates,
  onInstallUpdate,
  onOpenChangelog,
}: Props) {
  const [savedNotice, setSavedNotice] = useState(false);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const [checkedOnce, setCheckedOnce] = useState(false);
  const [containerWidth, setContainerWidth] = useState(1000);
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const updateWidth = () => setContainerWidth(el.clientWidth);
    updateWidth();
    const ro = new ResizeObserver((entries) => {
      for (const entry of entries) {
        setContainerWidth(entry.contentRect.width);
      }
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  // Tự chia 2 cột khi mở rộng (>= 860px), nhưng thu về 1 cột nếu Scale > 100%
  const useTwoColumns = containerWidth >= 860 && settings.ui_scale <= 100;

  const patch = async (partial: Partial<AppSettings>) => {
    const next = { ...settings, ...partial };
    await onUpdateSettings(next);
    setSavedNotice(true);
    setTimeout(() => setSavedNotice(false), 1500);
  };

  const handleManualCheck = async () => {
    setCheckingUpdate(true);
    setUpdateError(null);
    try {
      await onCheckUpdates();
      setCheckedOnce(true);
    } catch (err) {
      setUpdateError(String(err));
    } finally {
      setCheckingUpdate(false);
    }
  };

  const adjustScale = (delta: number) => {
    const nextScale = Math.min(130, Math.max(85, settings.ui_scale + delta));
    patch({ ui_scale: nextScale });
  };

  const connectionCard = (
    <section
      className="rounded-2xl border bg-paper p-5"
      style={{
        borderColor: settings.offline_mode
          ? "var(--accent-vermilion)"
          : "var(--border-hairline)",
      }}
    >
      <div className="flex items-start justify-between gap-4">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            {settings.offline_mode ? (
              <WifiOff size={16} strokeWidth={1.5} className="text-vermilion" />
            ) : (
              <Wifi
                size={16}
                strokeWidth={1.5}
                style={{ color: "var(--semantic-positive)" }}
              />
            )}
            <h2 className="text-sm font-medium text-ink-primary">
              Chế độ kết nối (Online / Offline hoàn toàn)
            </h2>
          </div>
          <p className="mt-1 text-xs leading-5 text-ink-muted">
            {settings.offline_mode
              ? "Đang bật Offline hoàn toàn: mọi kết nối mạng (dịch trực tuyến, làm giàu từ điển, tải âm thanh ngoài, kiểm tra cập nhật) đều đã bị ngắt."
              : "Đang ở chế độ Online: cho phép kết hợp dịch câu trực tuyến, tải phát âm bản xứ UK/US và kiểm tra bản cập nhật mới."}
          </p>
        </div>

        <button
          type="button"
          role="switch"
          aria-checked={!settings.offline_mode}
          onClick={() => patch({ offline_mode: !settings.offline_mode })}
          className={`inline-flex h-8 shrink-0 items-center gap-2 rounded-lg border px-3 text-xs font-medium folio-transition ${
            settings.offline_mode
              ? "bg-raised text-vermilion"
              : "bg-vermilion text-paper border-transparent"
          }`}
          style={
            settings.offline_mode
              ? { borderColor: "var(--accent-vermilion)" }
              : undefined
          }
        >
          <span>{settings.offline_mode ? "Offline" : "Online"}</span>
        </button>
      </div>
    </section>
  );

  const appearanceCard = (
    <section
      className="rounded-2xl border bg-paper p-5"
      style={{ borderColor: "var(--border-hairline)" }}
    >
      <h2 className="text-sm font-medium text-ink-primary">
        Hiển thị giấy mực, Scale & Cỡ chữ
      </h2>

      {/* Chế độ màu */}
      <div className="mt-4 flex flex-wrap items-center justify-between gap-4">
        <div>
          <div className="text-sm text-ink-primary">Chế độ màu</div>
          <div className="text-xs text-ink-muted">
            Giấy ấm ban ngày hoặc than ấm ban đêm
          </div>
        </div>
        <div className="inline-flex rounded-lg border bg-raised p-1">
          {(["light", "dark"] as const).map((t) => (
            <button
              key={t}
              type="button"
              onClick={() => patch({ theme: t })}
              className={`h-7 rounded-md px-3 text-xs font-medium folio-transition ${
                settings.theme === t
                  ? "bg-paper text-ink-primary border"
                  : "text-ink-secondary hover:text-ink-primary"
              }`}
              style={
                settings.theme === t
                  ? { borderColor: "var(--border-strong)" }
                  : undefined
              }
            >
              {t === "light" ? "Giấy sáng" : "Than tối"}
            </button>
          ))}
        </div>
      </div>

      {/* Tỷ lệ Scale toàn ứng dụng */}
      <div
        className="mt-4 border-t pt-4"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <div className="text-sm text-ink-primary">Tỷ lệ hiển thị (Scale)</div>
            <div className="text-xs text-ink-muted">
              Phóng to hoặc thu nhỏ toàn bộ giao diện (Ctrl+= / Ctrl+- / Ctrl+0)
            </div>
          </div>

          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => adjustScale(-5)}
              disabled={settings.ui_scale <= 85}
              aria-label="Giảm tỷ lệ"
              className="flex h-7 w-7 items-center justify-center rounded-md border bg-canvas text-ink-secondary hover:bg-raised disabled:opacity-40 folio-transition"
              style={{ borderColor: "var(--border-strong)" }}
            >
              <Minus size={14} strokeWidth={1.5} />
            </button>
            <span className="w-12 text-center font-mono text-xs font-medium text-ink-primary tabular-nums">
              {settings.ui_scale}%
            </span>
            <button
              type="button"
              onClick={() => adjustScale(5)}
              disabled={settings.ui_scale >= 130}
              aria-label="Tăng tỷ lệ"
              className="flex h-7 w-7 items-center justify-center rounded-md border bg-canvas text-ink-secondary hover:bg-raised disabled:opacity-40 folio-transition"
              style={{ borderColor: "var(--border-strong)" }}
            >
              <Plus size={14} strokeWidth={1.5} />
            </button>
            {settings.ui_scale !== 100 && (
              <button
                type="button"
                onClick={() => patch({ ui_scale: 100 })}
                title="Đặt lại 100%"
                className="flex h-7 w-7 items-center justify-center rounded-md border bg-canvas text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition"
                style={{ borderColor: "var(--border-strong)" }}
              >
                <RotateCcw size={13} strokeWidth={1.5} />
              </button>
            )}
          </div>
        </div>

        <div className="mt-2.5 flex flex-wrap gap-1.5">
          {SCALE_PRESETS.map((pct) => {
            const active = settings.ui_scale === pct;
            return (
              <button
                key={pct}
                type="button"
                onClick={() => patch({ ui_scale: pct })}
                className={`h-7 rounded-md border px-2.5 font-mono text-xs tabular-nums folio-transition ${
                  active
                    ? "bg-vermilion text-paper border-transparent"
                    : "bg-canvas text-ink-secondary hover:bg-raised"
                }`}
                style={
                  active ? undefined : { borderColor: "var(--border-hairline)" }
                }
              >
                {pct}%
              </button>
            );
          })}
        </div>

        {settings.ui_scale > 100 && (
          <p className="mt-2 text-[11px] text-ink-muted">
            Khi Scale trên 100%, trang Cài đặt tự động giữ bố cục 1 cột để chữ dễ đọc và không bị hẹp.
          </p>
        )}
      </div>

      {/* Cỡ chữ định nghĩa */}
      <div
        className="mt-4 flex flex-wrap items-center justify-between gap-4 border-t pt-4"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        <div>
          <div className="text-sm text-ink-primary">Cỡ chữ đọc & dịch</div>
          <div className="text-xs text-ink-muted">
            Áp dụng cho phần nghĩa từ điển và khung dịch câu
          </div>
        </div>
        <div className="inline-flex rounded-lg border bg-raised p-1">
          {FONT_SIZE_OPTIONS.map((s) => (
            <button
              key={s.id}
              type="button"
              onClick={() => patch({ font_size: s.id })}
              className={`h-7 rounded-md px-2.5 text-xs font-medium folio-transition ${
                settings.font_size === s.id
                  ? "bg-paper text-ink-primary border"
                  : "text-ink-secondary hover:text-ink-primary"
              }`}
              style={
                settings.font_size === s.id
                  ? { borderColor: "var(--border-strong)" }
                  : undefined
              }
            >
              {s.label}
            </button>
          ))}
        </div>
      </div>
    </section>
  );

  const lookupCard = (
    <section
      className="rounded-2xl border bg-paper p-5"
      style={{ borderColor: "var(--border-hairline)" }}
    >
      <h2 className="text-sm font-medium text-ink-primary">
        Tra cứu & Ngữ cảnh mặc định
      </h2>

      <div className="mt-4 flex items-center justify-between gap-4">
        <div>
          <div className="text-sm text-ink-primary">
            Bổ sung phát âm bản xứ & đồng nghĩa trực tuyến
          </div>
          <div className="text-xs text-ink-muted">
            {settings.offline_mode
              ? "Đang tạm ngắt do bật chế độ Offline hoàn toàn."
              : "Tự tải audio UK/US từ Free Dictionary API & đồng nghĩa từ Datamuse khi có mạng."}
          </div>
        </div>
        <button
          type="button"
          disabled={settings.offline_mode}
          onClick={() =>
            patch({ online_enrichment: !settings.online_enrichment })
          }
          className={`h-8 shrink-0 rounded-lg border px-3 text-xs font-medium disabled:opacity-45 folio-transition ${
            settings.online_enrichment && !settings.offline_mode
              ? "bg-vermilion text-paper border-transparent"
              : "bg-raised text-ink-secondary"
          }`}
        >
          {settings.online_enrichment ? "Đang bật" : "Đang tắt"}
        </button>
      </div>

      <div
        className="mt-4 flex items-center justify-between gap-4 border-t pt-4"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        <div>
          <div className="text-sm text-ink-primary">
            Ngữ cảnh mặc định khi dịch câu
          </div>
          <div className="text-xs text-ink-muted">
            Hoạt động hoàn toàn bằng bộ quy tắc thuật toán cục bộ, không dùng AI hay API key
          </div>
        </div>
        <select
          value={settings.default_context}
          onChange={(e) =>
            patch({ default_context: e.target.value as ContextMode })
          }
          className="h-8 rounded-lg border bg-canvas px-2.5 text-xs font-medium text-ink-primary focus:outline-none"
          style={{ borderColor: "var(--border-strong)" }}
        >
          <option value="auto">Tự động nhận diện</option>
          <option value="casual">Đời thường</option>
          <option value="business">Công việc / Email</option>
          <option value="tech">Kỹ thuật / IT</option>
          <option value="academic">Học thuật</option>
          <option value="finance">Tài chính</option>
        </select>
      </div>
    </section>
  );

  const updaterCard = (
    <section
      className="rounded-2xl border bg-paper p-5"
      style={{ borderColor: "var(--border-hairline)" }}
    >
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-sm font-medium text-ink-primary">
            Cập nhật ứng dụng & Changelog
          </h2>
          <p className="mt-0.5 text-xs text-ink-muted">
            Phiên bản hiện tại{" "}
            <span className="font-mono text-ink-secondary">
              v{updateInfo?.current_version ?? APP_VERSION}
            </span>{" "}
            · GitHub Releases
          </p>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={onOpenChangelog}
            className="inline-flex h-8 items-center gap-1.5 rounded-lg border bg-canvas px-2.5 text-xs font-medium text-ink-secondary hover:bg-raised hover:text-ink-primary folio-transition"
            style={{ borderColor: "var(--border-strong)" }}
          >
            <BookOpen size={14} strokeWidth={1.5} />
            <span>Xem Changelog</span>
          </button>

          <button
            type="button"
            disabled={checkingUpdate || downloadingUpdate || settings.offline_mode}
            onClick={handleManualCheck}
            className="inline-flex h-8 items-center gap-1.5 rounded-lg border bg-canvas px-3 text-xs font-medium text-ink-primary hover:bg-raised disabled:opacity-45 folio-transition"
            style={{ borderColor: "var(--border-strong)" }}
          >
            <RefreshCw
              size={14}
              strokeWidth={1.5}
              className={checkingUpdate ? "animate-spin" : ""}
            />
            <span>
              {checkingUpdate ? "Đang kiểm tra..." : "Kiểm tra bản mới"}
            </span>
          </button>
        </div>
      </div>

      <div
        className="mt-4 flex flex-wrap items-center justify-between gap-4 border-t pt-4"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        <div className="min-w-0 flex-1">
          <div className="text-sm text-ink-primary">
            Tự động kiểm tra bản mới khi mở app
          </div>
          <div className="text-xs text-ink-muted">
            {settings.offline_mode
              ? "Tạm ngưng khi đang bật chế độ Offline hoàn toàn"
              : "Thông báo ngay khi có bản phát hành mới trên GitHub"}
          </div>
        </div>
        <button
          type="button"
          onClick={() =>
            patch({ auto_check_updates: !settings.auto_check_updates })
          }
          className={`h-8 shrink-0 rounded-lg border px-3 text-xs font-medium folio-transition ${
            settings.auto_check_updates
              ? "bg-vermilion text-paper border-transparent"
              : "bg-raised text-ink-secondary"
          }`}
        >
          {settings.auto_check_updates ? "Đang bật" : "Đang tắt"}
        </button>
      </div>

      <div
        className="mt-4 flex flex-wrap items-center justify-between gap-4 border-t pt-4"
        style={{ borderColor: "var(--border-hairline)" }}
      >
        <div className="min-w-0 flex-1">
          <div className="text-sm text-ink-primary">
            Hiện popup Changelog mỗi khi mở app
          </div>
          <div className="text-xs text-ink-muted">
            Tóm tắt các thay đổi mới nhất ngay khi khởi chạy DickMyVocab
          </div>
        </div>
        <button
          type="button"
          onClick={() =>
            patch({
              show_changelog_on_launch: !settings.show_changelog_on_launch,
            })
          }
          className={`h-8 shrink-0 rounded-lg border px-3 text-xs font-medium folio-transition ${
            settings.show_changelog_on_launch
              ? "bg-vermilion text-paper border-transparent"
              : "bg-raised text-ink-secondary"
          }`}
        >
          {settings.show_changelog_on_launch ? "Đang bật" : "Đang tắt"}
        </button>
      </div>

      {updateError && (
        <p
          className="mt-3 text-xs"
          style={{ color: "var(--semantic-negative)" }}
        >
          {updateError}
        </p>
      )}

      {checkedOnce && updateInfo && !updateInfo.has_update && !updateError && (
        <p
          className="mt-3 text-xs"
          style={{ color: "var(--semantic-positive)" }}
        >
          Bạn đang sử dụng phiên bản mới nhất (v{updateInfo.current_version}).
        </p>
      )}

      {updateInfo && updateInfo.has_update && (
        <div
          className="mt-4 rounded-xl border bg-canvas p-4"
          style={{ borderColor: "var(--accent-vermilion)" }}
        >
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <div className="text-sm font-medium text-ink-primary">
                Phiên bản mới{" "}
                <span className="font-mono text-vermilion">
                  v{updateInfo.latest_version}
                </span>
              </div>
              {updateInfo.release_notes && (
                <p className="mt-1 whitespace-pre-wrap text-xs text-ink-secondary">
                  {updateInfo.release_notes}
                </p>
              )}
            </div>

            {updateInfo.download_url && (
              <button
                type="button"
                disabled={downloadingUpdate}
                onClick={() => onInstallUpdate(updateInfo)}
                className="inline-flex h-8 items-center gap-1.5 rounded-lg bg-vermilion px-3 text-xs font-medium text-paper hover:opacity-90 disabled:opacity-60 folio-transition"
              >
                <ArrowDownToLine size={14} strokeWidth={1.5} />
                <span>
                  {downloadingUpdate ? "Đang tải..." : "Tải & cài đặt ngay"}
                </span>
              </button>
            )}
          </div>

          {downloadingUpdate && updateProgress && (
            <div className="mt-3">
              <div className="flex justify-between text-xs text-ink-secondary">
                <span>{updateProgress.status}</span>
                <span className="font-mono tabular-nums">
                  {updateProgress.percent}%
                </span>
              </div>
              <div className="mt-1.5 h-1.5 w-full overflow-hidden rounded bg-raised">
                <div
                  className="h-full bg-vermilion folio-transition"
                  style={{
                    width: `${Math.max(4, updateProgress.percent)}%`,
                  }}
                />
              </div>
            </div>
          )}
        </div>
      )}
    </section>
  );

  const shortcutsCard = (
    <section
      className="rounded-2xl border bg-paper p-5"
      style={{ borderColor: "var(--border-hairline)" }}
    >
      <h2 className="text-sm font-medium text-ink-primary">
        Phím tắt thao tác nhanh
      </h2>
      <div className="mt-3 space-y-2.5 text-xs">
        <div className="flex items-center justify-between gap-2">
          <span className="text-ink-secondary">
            Bật cửa sổ Tra nhanh từ bất kỳ ứng dụng nào (đọc clipboard)
          </span>
          <span className="keycap">Ctrl+Shift+D</span>
        </div>
        <div className="flex items-center justify-between gap-2">
          <span className="text-ink-secondary">
            Tập trung nhanh vào ô tìm kiếm từ điển
          </span>
          <span className="keycap">Ctrl+K</span>
        </div>
        <div className="flex items-center justify-between gap-2">
          <span className="text-ink-secondary">
            Đổi chiều dịch nhanh Anh ↔ Việt khi ở ô tìm kiếm
          </span>
          <span className="keycap">Tab</span>
        </div>
        <div className="flex items-center justify-between gap-2">
          <span className="text-ink-secondary">
            Phóng to / Thu nhỏ / Đặt lại Scale giao diện
          </span>
          <span className="keycap">Ctrl+= / - / 0</span>
        </div>
        <div className="flex items-center justify-between gap-2">
          <span className="text-ink-secondary">
            Chuyển tab Từ điển / Dịch ngữ cảnh / Sổ từ / Cài đặt
          </span>
          <span className="keycap">Alt+1 .. 4</span>
        </div>
      </div>
    </section>
  );

  const dataCard = stats ? (
    <section
      className="rounded-2xl border bg-paper p-5"
      style={{ borderColor: "var(--border-hairline)" }}
    >
      <h2 className="text-sm font-medium text-ink-primary">
        Thông tin kho dữ liệu tích hợp
      </h2>
      <div className="mt-3 grid grid-cols-2 gap-y-2 text-xs">
        <span className="text-ink-muted">Tổng mục từ song ngữ</span>
        <span className="font-mono text-right text-ink-primary tabular-nums">
          {stats.entry_count.toLocaleString("vi-VN")}
        </span>
        <span className="text-ink-muted">Số nghĩa & thuật ngữ ngữ cảnh</span>
        <span className="font-mono text-right text-ink-primary tabular-nums">
          {(stats.sense_count + stats.domain_term_count).toLocaleString("vi-VN")}
        </span>
        <span className="text-ink-muted">Câu ví dụ song ngữ</span>
        <span className="font-mono text-right text-ink-primary tabular-nums">
          {stats.example_count.toLocaleString("vi-VN")}
        </span>
        <span className="text-ink-muted">Nguồn dữ liệu</span>
        <span className="font-mono text-right text-ink-secondary">
          {stats.sources.join(", ")}
        </span>
        <span className="text-ink-muted">Phiên bản dữ liệu</span>
        <span className="font-mono text-right text-ink-secondary">
          {stats.version} ({stats.profile})
        </span>
      </div>
      <div className="mt-4 flex justify-end">
        <button
          type="button"
          onClick={() => api.clearHistory()}
          className="h-8 rounded-lg border bg-canvas px-3 text-xs text-ink-secondary hover:bg-raised hover:text-ink-primary folio-transition"
          style={{ borderColor: "var(--border-strong)" }}
        >
          Xóa toàn bộ lịch sử tra cứu
        </button>
      </div>
    </section>
  ) : null;

  return (
    <div
      ref={containerRef}
      className="h-full min-h-0 overflow-x-hidden overflow-y-auto px-5 py-5 sm:px-7"
    >
      <div className="w-full pb-12">
        <header className="flex flex-wrap items-center justify-between gap-3 pb-4">
          <div>
            <h1 className="font-serif text-2xl font-medium text-ink-primary">
              Cài đặt & Kho dữ liệu
            </h1>
            <p className="mt-0.5 text-xs text-ink-muted">
              Tùy chỉnh kết nối Offline, tỷ lệ hiển thị, cỡ chữ, thanh bên và cập nhật của DickMyVocab
            </p>
          </div>
          {savedNotice && (
            <span
              className="text-xs font-medium"
              style={{ color: "var(--semantic-positive)" }}
            >
              Đã lưu thay đổi
            </span>
          )}
        </header>

        {useTwoColumns ? (
          <div className="grid grid-cols-2 items-start gap-5">
            <div className="space-y-4">
              {connectionCard}
              {appearanceCard}
              {lookupCard}
            </div>
            <div className="space-y-4">
              {updaterCard}
              {shortcutsCard}
              {dataCard}
            </div>
          </div>
        ) : (
          <div className="space-y-4">
            {connectionCard}
            {appearanceCard}
            {lookupCard}
            {updaterCard}
            {shortcutsCard}
            {dataCard}
          </div>
        )}
      </div>
    </div>
  );
}
