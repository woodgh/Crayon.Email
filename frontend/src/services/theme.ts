const key = "rmail.theme";
export const themes = ["dark", "light", "system"] as const;
type Theme = typeof themes[number];

function parse(value: string | null): Theme {
  if (value === "raspberry" || value === "dark") return "dark";
  if (value === "strawberry" || value === "light") return "light";
  return "system";
}

const systemAppearance = window.matchMedia("(prefers-color-scheme: dark)");

function updateFavicon() {
  const selection = document.documentElement.dataset.theme;
  const dark = selection ? selection === "dark" : systemAppearance.matches;
  const icon = document.querySelector<HTMLLinkElement>("#app-favicon");
  if (icon) icon.href = dark ? "/assets/crayon-dark-32.png" : "/assets/crayon-32.png";
}

systemAppearance.addEventListener("change", updateFavicon);

function apply(theme: Theme): Theme {
  if (theme === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = theme;
  updateFavicon();
  return theme;
}

export function loadTheme(): Theme {
  try {
    // 고른 적이 없으면 어두운 화면으로 시작한다.
    const stored = localStorage.getItem(key);
    return apply(stored === null ? "dark" : parse(stored));
  } catch {
    return apply("dark");
  }
}

export function selectTheme(value: string): Theme {
  const theme = apply(parse(value));
  try {
    localStorage.setItem(key, theme);
  } catch {
    // The current tab can still use the selection when storage is unavailable.
  }
  return theme;
}
