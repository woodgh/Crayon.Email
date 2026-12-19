// Static page requests remain on Pages; legacy same-origin APIs use the tenant-aware Rust backend.
export async function onRequest({ request, env, next }) {
  const url = new URL(request.url);
  if (!url.pathname.startsWith("/api/") && !url.pathname.startsWith("/ads/"))
    return next();
  if (!env.MAIL_ORIGIN) return new Response(null, { status: 503 });
  const origin = new URL(env.MAIL_ORIGIN);
  if (
    origin.origin !== env.MAIL_ORIGIN ||
    origin.protocol !== "https:" ||
    origin.host === url.host
  )
    return new Response(null, { status: 503 });
  const headers = new Headers();
  for (const name of [
    "Accept",
    "Content-Type",
    "Cookie",
    "X-RMail-Request",
    "Range",
    "Sec-Fetch-Site",
  ]) {
    if (request.headers.has(name)) headers.set(name, request.headers.get(name));
  }
  const browser = request.headers.get("Origin");
  if (browser) {
    const apple =
      url.pathname === "/api/sso/callback" &&
      request.method === "POST" &&
      browser === "https://appleid.apple.com";
    if (browser !== url.origin && !apple)
      return new Response(null, { status: 403 });
    headers.set("Origin", apple ? browser : origin.origin);
  }
  if (env.ACCESS_CLIENT_ID && env.ACCESS_CLIENT_SECRET) {
    headers.set("CF-Access-Client-Id", env.ACCESS_CLIENT_ID);
    headers.set("CF-Access-Client-Secret", env.ACCESS_CLIENT_SECRET);
  }
  return fetch(origin.origin + url.pathname + url.search, {
    method: request.method,
    headers,
    body: request.body,
    redirect: "manual",
  });
}
