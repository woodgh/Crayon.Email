import { createSubscriber } from "svelte/reactivity";

export const defaultColor = "#6485ba";
export type MailLabel = { id: string; name: string; color: string };
const labelsKey = (login: string) => "crayon.mail-labels." + login;
const assignmentKey = (login: string, mailbox: number, uid: number) =>
  "crayon.mail-label-assignment." + JSON.stringify([login, mailbox, uid]);

const subscribe = createSubscriber(update => {
  window.addEventListener("storage", update);
  window.addEventListener("crayon-label-change", update);
  return () => {
    window.removeEventListener("storage", update);
    window.removeEventListener("crayon-label-change", update);
  };
});

function read(key: string): unknown[] {
  subscribe();
  const value: unknown = JSON.parse(localStorage.getItem(key) ?? "[]");
  return Array.isArray(value) ? value : [];
}
function write(key: string, values: unknown[]) {
  if (values.length) localStorage.setItem(key, JSON.stringify(values));
  else localStorage.removeItem(key);
  window.dispatchEvent(new Event("crayon-label-change"));
}

export function readLabels(login: string): MailLabel[] {
  try {
    return read(labelsKey(login)).flatMap(item => {
      if (typeof item === "string") return [{ id: item, name: item, color: defaultColor }];
      if (!item || typeof item !== "object" || !("name" in item) || typeof item.name !== "string") return [];
      const color = "color" in item && typeof item.color === "string" && /^#[0-9a-f]{6}$/i.test(item.color)
        ? item.color : defaultColor;
      const id = "id" in item && typeof item.id === "string" ? item.id : item.name;
      return [{ id, name: item.name, color }];
    });
  } catch { return []; }
}

export function saveLabel(login: string, label: Omit<MailLabel, "id">, id?: string) {
  const current = readLabels(login);
  if (current.some(item => item.id !== id && item.name.toLowerCase() === label.name.toLowerCase())) return false;
  if (id !== undefined && !current.some(item => item.id === id)) throw new Error("Missing label");
  const updated = id === undefined
    ? [...current, { ...label, id: crypto.randomUUID() }]
    : current.map(item => item.id === id ? { ...label, id } : item);
  write(labelsKey(login), updated);
  return true;
}

export function assignedLabels(login: string, mailbox: number, uid: number): MailLabel[] {
  try {
    const names = read(assignmentKey(login, mailbox, uid));
    return names.length ? readLabels(login).filter(label => names.includes(label.id)) : [];
  } catch { return []; }
}

export function setLabel(login: string, mailbox: number, uid: number, id: string, checked: boolean) {
  const key = assignmentKey(login, mailbox, uid);
  const names = new Set(read(key).filter((item): item is string => typeof item === "string"));
  if (checked) names.add(id);
  else names.delete(id);
  write(key, [...names]);
}

export function matchesLabel(login: string, mailbox: number, uid: number, label: string) {
  return !label || assignedLabels(login, mailbox, uid).some(item => item.id === label);
}
