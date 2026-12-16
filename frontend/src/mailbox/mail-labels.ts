import { createSubscriber } from "svelte/reactivity";

export const defaultColor = "#6485ba";
export type MailLabel = { name: string; color: string };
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
      if (typeof item === "string") return [{ name: item, color: defaultColor }];
      if (!item || typeof item !== "object" || !("name" in item) || typeof item.name !== "string") return [];
      const color = "color" in item && typeof item.color === "string" && /^#[0-9a-f]{6}$/i.test(item.color)
        ? item.color : defaultColor;
      return [{ name: item.name, color }];
    });
  } catch { return []; }
}

export function addLabel(login: string, label: MailLabel) {
  const current = readLabels(login);
  if (current.some(item => item.name.toLowerCase() === label.name.toLowerCase())) return false;
  write(labelsKey(login), [...current, label]);
  return true;
}

export function assignedLabels(login: string, mailbox: number, uid: number): MailLabel[] {
  try {
    const names = read(assignmentKey(login, mailbox, uid));
    return names.length ? readLabels(login).filter(label => names.includes(label.name)) : [];
  } catch { return []; }
}

export function setLabel(login: string, mailbox: number, uid: number, name: string, checked: boolean) {
  const key = assignmentKey(login, mailbox, uid);
  const names = new Set(read(key).filter((item): item is string => typeof item === "string"));
  if (checked) names.add(name);
  else names.delete(name);
  write(key, [...names]);
}
