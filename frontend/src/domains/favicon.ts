import { writable } from "svelte/store";
import { api } from "../services/api";

export const faviconVersions = writable<Record<number, number>>({});

export async function refreshFavicon(id: number) {
  await api("domains/" + id + "/favicon", "POST");
  faviconVersions.update(versions => ({ ...versions, [id]: Date.now() }));
}

// Sample at display resolution so even large source images require bounded work.
export function monochromeTone(image: HTMLImageElement): "dark" | "light" | undefined {
  const canvas = document.createElement("canvas");
  const size = 32;
  canvas.width = canvas.height = size;
  const context = canvas.getContext("2d");
  if (!context) return;
  context.drawImage(image, 0, 0, size, size);
  const pixels = context.getImageData(0, 0, size, size).data;
  let brightness = 0, weight = 0, borderBrightness = 0, borderWeight = 0;
  for (let i = 0; i < pixels.length; i += 4) {
    const [r, g, b, alpha] = pixels.subarray(i, i + 4);
    if (alpha < 32) continue;
    if (Math.max(r, g, b) - Math.min(r, g, b) > 16) return;
    const value = (r + g + b) / 3 * alpha;
    brightness += value;
    weight += alpha;
    const x = i / 4 % size, y = Math.floor(i / 4 / size);
    if (x === 0 || x === size - 1 || y === 0 || y === size - 1) {
      borderBrightness += value;
      borderWeight += alpha;
    }
  }
  if (!weight) return;
  // With a solid tile, match its background to the theme. Otherwise use the glyph.
  if (borderWeight > (4 * size - 4) * 255 * 0.9)
    return borderBrightness / borderWeight >= 128 ? "dark" : "light";
  return brightness / weight < 128 ? "dark" : "light";
}
