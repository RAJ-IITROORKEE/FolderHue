// Preset folder colors: five shades per hue, medium to dark (the Tailwind
// 500-900 steps). Folder icons read better in deeper shades, so lighter
// tints are left to the custom color picker.

export interface Hue {
  name: string;
  shades: readonly [string, string, string, string, string];
}

export const HUES: readonly Hue[] = [
  { name: "Red", shades: ["#ef4444", "#dc2626", "#b91c1c", "#991b1b", "#7f1d1d"] },
  { name: "Orange", shades: ["#f97316", "#ea580c", "#c2410c", "#9a3412", "#7c2d12"] },
  { name: "Amber", shades: ["#f59e0b", "#d97706", "#b45309", "#92400e", "#78350f"] },
  { name: "Green", shades: ["#22c55e", "#16a34a", "#15803d", "#166534", "#14532d"] },
  { name: "Emerald", shades: ["#10b981", "#059669", "#047857", "#065f46", "#064e3b"] },
  { name: "Teal", shades: ["#14b8a6", "#0d9488", "#0f766e", "#115e59", "#134e4a"] },
  { name: "Blue", shades: ["#3b82f6", "#2563eb", "#1d4ed8", "#1e40af", "#1e3a8a"] },
  { name: "Indigo", shades: ["#6366f1", "#4f46e5", "#4338ca", "#3730a3", "#312e81"] },
  { name: "Violet", shades: ["#8b5cf6", "#7c3aed", "#6d28d9", "#5b21b6", "#4c1d95"] },
  { name: "Pink", shades: ["#ec4899", "#db2777", "#be185d", "#9d174d", "#831843"] },
  { name: "Slate", shades: ["#64748b", "#475569", "#334155", "#1e293b", "#0f172a"] },
];

/** Names of the five shades, lightest first. */
export const SHADE_NAMES = ["medium", "deep", "dark", "darker", "darkest"] as const;

/** Mixes `amount` (0 to 1) of black into a `#rrggbb` color. */
export function darken(hex: string, amount: number): string {
  const channels = [1, 3, 5].map((start) => Number.parseInt(hex.slice(start, start + 2), 16));
  if (channels.some((channel) => Number.isNaN(channel))) {
    return hex;
  }
  return `#${channels
    .map((channel) =>
      Math.round(channel * (1 - amount))
        .toString(16)
        .padStart(2, "0"),
    )
    .join("")}`;
}

/** Tab color that goes with a folder color: the same hue, clearly darker. */
export function tabColorFor(folderColor: string): string {
  return darken(folderColor, 0.32);
}
