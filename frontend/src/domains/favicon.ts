import { writable } from "svelte/store";
import { api } from "../services/api";

export const faviconVersions = writable<Record<number, number>>({});

export async function refreshFavicon(id: number) {
  await api("domains/" + id + "/favicon", "POST");
  faviconVersions.update(versions => ({ ...versions, [id]: Date.now() }));
}
