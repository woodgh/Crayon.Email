const enc = new TextEncoder();
const hex = (bytes) =>
  Array.from(new Uint8Array(bytes), (b) =>
    b.toString(16).padStart(2, "0"),
  ).join("");
export const random = () => hex(crypto.getRandomValues(new Uint8Array(32)));
export const hash = async (value) =>
  hex(await crypto.subtle.digest("SHA-256", enc.encode(value)));
export const now = () => Math.floor(Date.now() / 1000);
export const sessionName = "__Host-crayon_session";
export const transactionName = "__Host-crayon_oauth";
export function cookie(name, value, seconds) {
  return (
    name +
    "=" +
    value +
    "; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=" +
    seconds
  );
}
export function readCookie(request, name) {
  const value = (request.headers.get("Cookie") || "")
    .split(";")
    .map((s) => s.trim())
    .find((s) => s.startsWith(name + "="))
    ?.slice(name.length + 1);
  return /^[a-f0-9]{64}$/.test(value || "") ? value : null;
}
export async function mailToken(env, raw) {
  if (!env.SESSION_SECRET || env.SESSION_SECRET.length < 32)
    throw new Error("Missing session secret");
  const key = await crypto.subtle.importKey(
    "raw",
    enc.encode(env.SESSION_SECRET),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"],
  );
  return hex(
    await crypto.subtle.sign("HMAC", key, enc.encode("mail-session:" + raw)),
  );
}
export async function current(request, env) {
  const raw = readCookie(request, sessionName);
  if (!raw) return null;
  const digest = await hash(raw);
  const user = await env.DB.prepare(
    "SELECT u.id,u.email,u.name,u.avatar_url,s.plan,s.status,s.period_end,s.details,s.event_at FROM saas_sessions t JOIN saas_users u ON u.id=t.user_id JOIN saas_subscriptions s ON s.user_id=u.id WHERE t.token_hash=? AND t.expires_at>?",
  )
    .bind(digest, now())
    .first();
  return user ? { raw, digest, user } : null;
}
export function originUrl(env, path) {
  const origin = new URL(env.MAIL_ORIGIN);
  if (
    origin.protocol !== "https:" ||
    origin.origin !== env.MAIL_ORIGIN ||
    !path.startsWith("/") ||
    path.startsWith("//")
  )
    throw new Error("Invalid origin");
  return origin.origin + path;
}
export function originHeaders(env) {
  const headers = new Headers({
    "X-RMail-Request": "1",
    Authorization: "Bearer " + env.GATEWAY_TOKEN,
  });
  if (env.ACCESS_CLIENT_ID && env.ACCESS_CLIENT_SECRET) {
    headers.set("CF-Access-Client-Id", env.ACCESS_CLIENT_ID);
    headers.set("CF-Access-Client-Secret", env.ACCESS_CLIENT_SECRET);
  }
  return headers;
}
export function failure(status, error) {
  return Response.json({ error }, { status });
}
