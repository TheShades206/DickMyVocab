/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  darkMode: ["class", '[data-theme="dark"]'],
  theme: {
    extend: {
      fontFamily: {
        sans: ['"Be Vietnam Pro"', "system-ui", "sans-serif"],
        serif: ['"Lora"', "Georgia", "serif"],
        mono: ['"JetBrains Mono"', "Consolas", "monospace"],
      },
      colors: {
        spine: "var(--bg-spine)",
        canvas: "var(--bg-canvas)",
        paper: "var(--bg-paper)",
        raised: "var(--bg-raised)",
        ink: {
          primary: "var(--text-primary)",
          secondary: "var(--text-secondary)",
          muted: "var(--text-muted)",
          indigo: "var(--ink-indigo)",
        },
        vermilion: "var(--accent-vermilion)",
      },
    },
  },
  plugins: [],
};
