import type { ThemeId } from "@lumen/shared-types";

export interface LumenTheme {
  id: ThemeId;
  label: string;
  colors: [string, string, string];
  background: string;
}

export const THEMES: Record<ThemeId, LumenTheme> = {
  cyberpunk: {
    id: "cyberpunk",
    label: "Cyberpunk",
    colors: ["#00e5ff", "#c026d3", "#ff3d8b"],
    background: "#08070d"
  },
  midnight: {
    id: "midnight",
    label: "Midnight",
    colors: ["#4f8cff", "#9b5cff", "#f8fbff"],
    background: "#050814"
  },
  aurora: {
    id: "aurora",
    label: "Aurora",
    colors: ["#55f7a7", "#22d3ee", "#a78bfa"],
    background: "#04100f"
  }
};

export function themeById(id: ThemeId): LumenTheme {
  return THEMES[id] ?? THEMES.cyberpunk;
}
