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

let chosen: Theme = "dark";
let pinned: Theme | null = null;

function show(theme: Theme) {
  if (theme === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = theme;
  updateFavicon();
}

function apply(theme: Theme): Theme {
  chosen = theme;
  show(pinned ?? theme);
  return theme;
}

// 랜딩처럼 테마를 고를 수 없는 화면은 사용자 선택과 상관없이 정한 테마로 보여 준다. null이면 사용자 선택으로 돌아간다.
export function pinTheme(theme: Theme | null) {
  pinned = theme;
  show(theme ?? chosen);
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
