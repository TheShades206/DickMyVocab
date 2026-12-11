import {
  BookOpen,
  Bookmark,
  Languages,
  Moon,
  Settings,
  Sun,
} from "lucide-react";
import type { NavTab } from "../types/dictionary";

interface Props {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  theme: "light" | "dark";
  onToggleTheme: () => void;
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
}: Props) {
  return (
    <aside
      aria-label="Thanh điều hướng chính"
      className="flex h-full w-14 shrink-0 flex-col items-center justify-between border-r bg-spine py-4"
      style={{ borderColor: "var(--border-hairline)" }}
    >
      <div className="flex flex-col items-center gap-4">
        {/* Monogram đặc trưng phong cách gáy sách Paper & Ink */}
        <div
          title="DickMyVocab — Anh ↔ Việt"
          className="flex h-9 w-9 items-center justify-center rounded-lg border bg-paper font-serif text-lg font-semibold text-vermilion"
          style={{ borderColor: "var(--border-strong)" }}
        >
          D
        </div>

        <div className="h-px w-6 bg-raised" />

        <nav className="flex flex-col items-center gap-2">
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
                className={`relative flex h-9 w-9 items-center justify-center rounded-lg folio-transition ${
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
                {active && (
                  <span
                    aria-hidden="true"
                    className="absolute -left-[9px] h-5 w-1 rounded-r bg-vermilion"
                  />
                )}
                <Icon size={17} strokeWidth={1.5} />
              </button>
            );
          })}
        </nav>
      </div>

      <button
        type="button"
        onClick={onToggleTheme}
        title={theme === "light" ? "Chuyển sang nền tối" : "Chuyển sang nền giấy sáng"}
        aria-label="Đổi giao diện sáng tối"
        className="flex h-9 w-9 items-center justify-center rounded-lg text-ink-muted hover:bg-raised hover:text-ink-primary folio-transition"
      >
        {theme === "light" ? (
          <Moon size={16} strokeWidth={1.5} />
        ) : (
          <Sun size={16} strokeWidth={1.5} />
        )}
      </button>
    </aside>
  );
}
