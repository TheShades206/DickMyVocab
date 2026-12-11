import { ArrowLeftRight } from "lucide-react";
import type { DirectionMode } from "../types/dictionary";

interface Props {
  mode: DirectionMode;
  onChange: (mode: DirectionMode) => void;
  compact?: boolean;
}

const OPTIONS: Array<{ value: DirectionMode; label: string; dotColor?: string }> = [
  { value: "auto", label: "Tự động EN ⇄ VI" },
  { value: "en_vi", label: "Anh → Việt", dotColor: "var(--ink-indigo)" },
  { value: "vi_en", label: "Việt → Anh", dotColor: "var(--accent-vermilion)" },
];

export function DirectionToggle({ mode, onChange, compact = false }: Props) {
  const cycleNext = () => {
    const order: DirectionMode[] = ["auto", "en_vi", "vi_en"];
    const next = order[(order.indexOf(mode) + 1) % order.length];
    onChange(next);
  };

  return (
    <div
      className="inline-flex max-w-full flex-wrap items-center gap-1 rounded-lg border bg-raised p-1"
      style={{ borderColor: "var(--border-hairline)" }}
    >
      {OPTIONS.map((opt) => {
        const active = mode === opt.value;
        return (
          <button
            key={opt.value}
            type="button"
            onClick={() => onChange(opt.value)}
            className={`inline-flex items-center gap-1.5 rounded-md px-2.5 text-xs font-medium folio-transition ${
              compact ? "h-6" : "h-7"
            } ${
              active
                ? "bg-paper text-ink-primary border"
                : "text-ink-secondary hover:text-ink-primary"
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
            {opt.dotColor && (
              <span
                className="h-1.5 w-1.5 rounded-full"
                style={{ backgroundColor: opt.dotColor }}
              />
            )}
            <span>{opt.label}</span>
          </button>
        );
      })}
      {!compact && (
        <button
          type="button"
          onClick={cycleNext}
          title="Đổi chiều nhanh (phím Tab khi ở ô nhập)"
          className="ml-0.5 inline-flex h-7 items-center gap-1 rounded-md px-1.5 text-ink-muted hover:text-ink-primary folio-transition"
        >
          <ArrowLeftRight size={14} strokeWidth={1.5} />
          <span className="keycap">Tab</span>
        </button>
      )}
    </div>
  );
}
