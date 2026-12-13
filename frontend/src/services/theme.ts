const key = "rmail.theme";
export const themes = ["dark", "light", "system"] as const;
type Theme = typeof themes[number];

function parse(value: string | null): Theme {
  if (value === "raspberry" || value === "blueberry" || value === "dark") return "dark";
  if (value === "strawberry" || value === "light") return "light";
  return "system";
}

function apply(theme: Theme): Theme {
  if (theme === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = theme;
  return theme;
}

export function loadTheme(): Theme {
  try {
    return apply(parse(localStorage.getItem(key)));
  } catch {
    return apply("system");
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
