import {
  BookOpen,
  Bookmark,
  Languages,
  Moon,
  PanelLeftClose,
  PanelLeftOpen,
  Settings,
  Sun,
  Wifi,
  WifiOff,
} from "lucide-react";
import { useState } from "react";
import logoDark from "../assets/logo-dark.png";
import logoLight from "../assets/logo-light.png";
import type { NavTab } from "../types/dictionary";

interface Props {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  theme: "light" | "dark";
  onToggleTheme: () => void;
  expanded: boolean;
  onToggleExpanded: () => void;
  offlineMode: boolean;
  onToggleOffline: () => void;
}

const NAV_ITEMS: Array<{
  id: NavTab;
  label: string;
  shortcut: string;
  Icon: typeof BookOpen;
}> = [
  { id: "dictionary", label: "Từ điển", shortcut: "1", Icon: BookOpen },
  { id: "translate", label: "Dịch ngữ cảnh", shortcut: "2", Icon: Languages },
  { id: "notebook", label: "Sổ từ vựng", shortcut: "3", Icon: Bookmark },
  { id: "settings", label: "Cài đặt", shortcut: "4", Icon: Settings },
];

export function ThumbIndexSpine({
  activeTab,
  onSelectTab,
  theme,
  onToggleTheme,
  expanded,
  onToggleExpanded,
  offlineMode,
  onToggleOffline,
}: Props) {
  const [hoverLogo, setHoverLogo] = useState(false);

  return (
    <aside
      aria-label="Thanh điều hướng chính"
      className={`flex h-full shrink-0 flex-col justify-between border-r bg-spine py-4 folio-transition ${
        expanded ? "w-[216px] px-3" : "w-14 items-center"
      }`}
      style={{ borderColor: "var(--border-hairline)" }}
    >
      <div
        className={`flex flex-col gap-4 ${
          expanded ? "w-full" : "items-center"
        }`}
      >
        {/* Đầu thanh bên: Biểu tượng D khi di chuột vào sẽ đổi thành Mở/Đóng thanh bên */}
        <div
          className={`flex items-center ${
            expanded ? "justify-between gap-2 px-0.5" : "justify-center"
          }`}
        >
          <div className="flex items-center gap-2.5 min-w-0">
            <button
              type="button"
              onClick={onToggleExpanded}
              onMouseEnter={() => setHoverLogo(true)}
              onMouseLeave={() => setHoverLogo(false)}
              title={expanded ? "Đóng thanh bên" : "Mở thanh bên"}
              aria-label={expanded ? "Đóng thanh bên" : "Mở thanh bên"}
              className="flex h-9 w-9 shrink-0 items-center justify-center overflow-hidden rounded-lg border bg-paper text-vermilion hover:bg-raised folio-transition"
              style={{ borderColor: "var(--border-strong)" }}
            >
              {hoverLogo ? (
                expanded ? (
                  <PanelLeftClose size={17} strokeWidth={1.5} />
                ) : (
                  <PanelLeftOpen size={17} strokeWidth={1.5} />
                )
              ) : (
                <img
                  src={theme === "dark" ? logoDark : logoLight}
                  alt="DickMyVocab"
                  className="h-full w-full object-cover"
                />
              )}
            </button>

            {expanded && (
              <div className="min-w-0">
                <div className="truncate font-serif text-[15px] font-semibold leading-tight text-ink-primary">
                  DickMyVocab
                </div>
                <div className="font-mono text-[11px] leading-tight text-ink-muted">
                  Anh ↔ Việt
                </div>
              </div>
            )}
          </div>

          {expanded && (
            <button
              type="button"
              onClick={onToggleExpanded}
              title="Đóng thanh bên"
              aria-label="Đóng thanh bên"
              className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition"
            >
              <PanelLeftClose size={16} strokeWidth={1.5} />
            </button>
          )}
        </div>

        <div
          className={`h-px bg-raised ${expanded ? "w-full" : "w-6"}`}
        />

        <nav
          className={`flex flex-col gap-1.5 ${
            expanded ? "w-full" : "items-center"
          }`}
        >
          {NAV_ITEMS.map(({ id, label, shortcut, Icon }) => {
            const active = activeTab === id;
            return (
              <button
                key={id}
                type="button"
                title={`${label} (Alt+${shortcut})`}
                aria-label={label}
                aria-current={active ? "page" : undefined}
                onClick={() => onSelectTab(id)}
                className={`relative flex h-9 items-center rounded-lg folio-transition ${
                  expanded
                    ? "w-full justify-between px-2.5"
                    : "w-9 justify-center"
                } ${
                  active
                    ? "bg-paper text-vermilion border"
                    : "text-ink-muted hover:bg-raised hover:text-ink-primary"
                }`}
                style={
                  active
                    ? {
                        borderColor: "var(--border-strong)",
                        boxShadow: "var(--shadow-paper)",
                      }
                    : undefined
                }
              >
                {active && !expanded && (
                  <span
                    aria-hidden="true"
                    className="absolute -left-[9px] h-5 w-1 rounded-r bg-vermilion"
                  />
                )}
                <span className="flex items-center gap-2.5 min-w-0">
                  <Icon size={17} strokeWidth={1.5} className="shrink-0" />
                  {expanded && (
                    <span
                      className={`truncate text-[13px] font-medium ${
                        active ? "text-ink-primary" : "text-ink-secondary"
                      }`}
                    >
                      {label}
                    </span>
                  )}
                </span>
                {expanded && <span className="keycap">Alt+{shortcut}</span>}
              </button>
            );
          })}
        </nav>
      </div>

      {/* Nhóm điều khiển nhanh ở đáy thanh bên: Gạt Online/Offline + Đổi Sáng/Tối */}
      <div
        className={`flex flex-col gap-2 ${
          expanded ? "w-full" : "items-center"
        }`}
      >
        <div
          className={`h-px bg-raised ${expanded ? "w-full" : "w-6"}`}
        />

        {/* Nút gạt Online / Offline hoàn toàn */}
        <button
          type="button"
          role="switch"
          aria-checked={!offlineMode}
          onClick={onToggleOffline}
          title={
            offlineMode
              ? "Đang Offline hoàn toàn — Nhấn để bật Online"
              : "Đang Online — Nhấn để chuyển sang Offline hoàn toàn"
          }
          className={`flex h-9 items-center rounded-lg border folio-transition ${
            expanded
              ? "w-full justify-between px-2.5 bg-paper hover:bg-raised"
              : "relative w-9 justify-center bg-paper hover:bg-raised"
          }`}
          style={{ borderColor: "var(--border-strong)" }}
        >
          <span className="flex items-center gap-2 min-w-0">
            {offlineMode ? (
              <WifiOff
                size={15}
                strokeWidth={1.5}
                className="shrink-0 text-vermilion"
              />
            ) : (
              <Wifi
                size={15}
                strokeWidth={1.5}
                style={{ color: "var(--semantic-positive)" }}
                className="shrink-0"
              />
            )}
            {expanded && (
              <span className="truncate text-xs font-medium text-ink-primary">
                {offlineMode ? "Offline hoàn toàn" : "Chế độ Online"}
              </span>
            )}
          </span>

          {expanded ? (
            <span
              aria-hidden="true"
              className={`relative inline-flex h-4 w-7 shrink-0 items-center rounded-full p-0.5 folio-transition ${
                offlineMode ? "bg-raised" : "bg-vermilion"
              }`}
            >
              <span
                className={`h-3 w-3 rounded-full bg-paper folio-transition ${
                  offlineMode ? "translate-x-0" : "translate-x-3"
                }`}
              />
            </span>
          ) : (
            <span
              aria-hidden="true"
              className="absolute right-1.5 top-1.5 h-1.5 w-1.5 rounded-full"
              style={{
                backgroundColor: offlineMode
                  ? "var(--accent-vermilion)"
                  : "var(--semantic-positive)",
              }}
            />
          )}
        </button>

        <button
          type="button"
          onClick={onToggleTheme}
          title={
            theme === "light"
              ? "Chuyển sang nền tối"
              : "Chuyển sang nền giấy sáng"
          }
          aria-label="Đổi giao diện sáng tối"
          className={`flex h-9 items-center rounded-lg text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition ${
            expanded ? "w-full gap-2.5 px-2.5" : "w-9 justify-center"
          }`}
        >
          {theme === "light" ? (
            <Moon size={16} strokeWidth={1.5} className="shrink-0" />
          ) : (
            <Sun size={16} strokeWidth={1.5} className="shrink-0" />
          )}
          {expanded && (
            <span className="text-xs font-medium text-ink-secondary">
              {theme === "light" ? "Nền giấy sáng" : "Nền than tối"}
            </span>
          )}
        </button>
      </div>
    </aside>
  );
}
