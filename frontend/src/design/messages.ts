import { writable } from "svelte/store";

type Message = { text: string; error: boolean };
export const messages = writable<Message[]>([]);

export function notify(text: string, error: boolean) {
  if (!text.trim()) return;
  messages.update(queue => queue.some(item => item.text === text && item.error === error)
    ? queue : [...queue, { text, error }]);
}
