/** Only the hosted dashboard opts into the API host's isolated, HttpOnly session. */
export const cloudOrigin = "https://api.crayon.email";
export function isCloudSite() { return location.origin === "https://crayon.email"; }
let hosted = false;
let authenticated = false;
export function usingCloud() { return authenticated; }
export function cloudEnabled() { return hosted; }
export function clearCloud() { authenticated = false; }
export function apiUrl(path: string) {
  return (authenticated ? cloudOrigin : "") + "/api/" + path;
}
export async function restoreCloud(enabled: boolean) {
  hosted = enabled && isCloudSite();
  authenticated = false;
  if (hosted) {
    const result = await fetch(cloudOrigin + "/auth/me", { credentials: "include", cache: "no-store" });
    if (result.ok) authenticated = true;
    else if (result.status !== 401) throw new Error("network");
  }
}

export async function googleAvailable(): Promise<boolean> {
  if (!hosted) return false;
  try {
    const response = await fetch(cloudOrigin + "/auth/providers", { cache: "no-store" });
    return response.ok && (await response.json()).includes("google");
  } catch { return false; }
}

export async function linkGoogle(ticket: {user_id: string; ticket: string}) {
  const response = await fetch(cloudOrigin + "/auth/google/link", {
    method: "POST", credentials: "include",
    headers: {"Content-Type": "application/json", "X-RMail-Request": "1"},
    body: JSON.stringify(ticket),
  });
  if (!response.ok) throw new Error("sso_failed");
  const {url} = await response.json();
  if (new URL(url).origin !== "https://accounts.google.com") throw new Error("sso_failed");
  location.assign(url);
}
