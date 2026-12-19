import { ensureSchema } from "./migrations.js";
import { configured, start, callback } from "./google.js";
import { checkout, webhook } from "./billing.js";
import {
  current,
  mailToken,
  originHeaders,
  originUrl,
  failure,
  sessionName,
  cookie,
} from "./session.js";

async function origin(request, env, session, override) {
  const url = new URL(request.url),
    path = override ?? url.pathname + url.search;
  const headers = originHeaders(env);
  headers.set("Cookie", "__Host-rmail=" + (await mailToken(env, session.raw)));
  for (const field of ["content-type", "range", "accept"])
    if (request.headers.has(field))
      headers.set(field, request.headers.get(field));
  const response = await fetch(originUrl(env, path), {
    method: override ? "GET" : request.method,
    body: override ? null : request.body,
    headers,
    redirect: "manual",
  });
  const safe = new Headers();
  for (const field of [
    "content-type",
    "content-disposition",
    "content-security-policy",
    "content-range",
    "accept-ranges",
    "x-content-type-options",
  ])
    if (response.headers.has(field))
      safe.set(field, response.headers.get(field));
  return new Response(response.body, {
    status: response.status,
    headers: safe,
  });
}

async function handle(request, env) {
  const url = new URL(request.url),
    path = url.pathname,
    method = request.method;
  if (method === "OPTIONS") return new Response(null, { status: 204 });
  if (path === "/auth/providers" && method === "GET")
    return Response.json(configured(env) ? ["google"] : []);
  if (path === "/internal/schema" && method === "POST") {
    if (
      !env.GATEWAY_TOKEN ||
      env.GATEWAY_TOKEN.length < 32 ||
      request.headers.get("Authorization") !== "Bearer " + env.GATEWAY_TOKEN
    )
      return failure(403, "denied");
    await ensureSchema(env.DB);
    const version = request.headers.get("X-Crayon-Migration"),
      checksum = request.headers.get("X-Crayon-Checksum");
    if (
      !version ||
      !checksum ||
      (await env.DB.prepare(
        "SELECT checksum FROM saas_migrations WHERE version=?",
      )
        .bind(version)
        .first("checksum")) !== checksum
    )
      return failure(409, "schema_mismatch");
    return new Response(null, {
      status: 204,
      headers: { "X-Crayon-Checksum": checksum },
    });
  }
  await ensureSchema(env.DB);
  if (path === "/webhooks/polar" && method === "POST")
    return webhook(request, env);
  if (path === "/auth/google/link" && method === "POST") {
    if (
      request.headers.get("Origin") !== env.APP_URL ||
      request.headers.get("X-RMail-Request") !== "1"
    )
      return failure(403, "origin_denied");
    if (
      !(
        await env.LOGIN_LIMIT.limit({
          key: request.headers.get("CF-Connecting-IP") ?? "unknown",
        })
      ).success
    )
      return failure(429, "throttled");
    const link = await request.json();
    if (
      !/^[a-f0-9]{32}$/.test(link.user_id) ||
      !/^[a-f0-9]{64}$/.test(link.ticket)
    )
      return failure(400, "invalid_link");
    return start(env, link);
  }
  if (path === "/auth/google" || path === "/auth/google/callback") {
    if (method !== "GET") return failure(405, "method");
    if (
      !(
        await env.LOGIN_LIMIT.limit({
          key: request.headers.get("CF-Connecting-IP") ?? "unknown",
        })
      ).success
    )
      return failure(429, "throttled");
    return path === "/auth/google" ? start(env) : callback(request, env);
  }
  if (
    !["GET", "HEAD"].includes(method) &&
    (request.headers.get("Origin") !== env.APP_URL ||
      request.headers.get("X-RMail-Request") !== "1")
  )
    return failure(403, "origin_denied");
  if (
    !(
      await env.API_LIMIT.limit({
        key: request.headers.get("CF-Connecting-IP") ?? "unknown",
      })
    ).success
  )
    return failure(429, "throttled");
  const session = await current(request, env);
  if (!session) return failure(401, "unauthenticated");
  if (
    (path === "/auth/logout" && method === "POST") ||
    (path === "/api/session" && method === "DELETE")
  ) {
    await env.DB.prepare("DELETE FROM saas_sessions WHERE token_hash=?")
      .bind(session.digest)
      .run();
    await origin(
      new Request(new URL("/api/session", request.url), { method: "DELETE" }),
      env,
      session,
    ).catch(() => {});
    return new Response(null, {
      status: 204,
      headers: { "Set-Cookie": cookie(sessionName, "", 0) },
    });
  }
  if (path === "/auth/me" || path.startsWith("/api/account/subscription")) {
    const check = await origin(request, env, session, "/api/session");
    if (!check.ok) return failure(check.status, "unauthenticated");
    const { id, email, name, avatar_url, plan, status, period_end } =
      session.user;
    if (path === "/auth/me" && method === "GET")
      return Response.json({
        id,
        email,
        name,
        avatar_url,
        subscription: { plan, status },
      });
    if (path === "/api/account/subscription/session" && method === "POST")
      return checkout(env, session.user);
    if (path === "/api/account/subscription" && method === "GET") {
      // Keep order history and the previous plan for linked accounts awaiting their first webhook.
      const saved = await origin(request, env, session);
      const history = saved.ok ? await saved.json() : null;
      if (!session.user.event_at && history?.paid) return Response.json(history);
      return Response.json({
        paid: plan === "paid",
        subscription:
          plan === "paid"
            ? {
                ...JSON.parse(session.user.details || "{}"),
                status,
                current_period_end: period_end,
              }
            : null,
        orders: history?.orders ?? null,
      });
    }
    return failure(404, "not_found");
  }
  // Only authenticated tenant API calls reach Rust. Never expose bridge, login or operator routes.
  if (
    !path.startsWith("/api/") ||
    /^\/api\/(?:system|auth|sso|signup|setup|backups)(?:\/|$)/.test(path) ||
    (path === "/api/session" && method !== "GET")
  )
    return failure(404, "not_found");
  return origin(request, env, session);
}
export default {
  async fetch(request, env) {
    const origin = request.headers.get("Origin");
    if (origin && origin !== env.APP_URL) return failure(403, "origin_denied");
    let response;
    try {
      response = await handle(request, env);
    } catch {
      response = failure(503, "service_unavailable");
    }
    const headers = new Headers(response.headers);
    headers.set("Cache-Control", "private, no-store");
    headers.set("Referrer-Policy", "no-referrer");
    headers.set("Vary", "Origin");
    if (origin === env.APP_URL) {
      headers.set("Access-Control-Allow-Origin", origin);
      headers.set("Access-Control-Allow-Credentials", "true");
      headers.set(
        "Access-Control-Allow-Methods",
        "GET,HEAD,POST,PUT,PATCH,DELETE,OPTIONS",
      );
      headers.set(
        "Access-Control-Allow-Headers",
        "Content-Type,X-RMail-Request",
      );
    }
    return new Response(response.body, { status: response.status, headers });
  },
  async scheduled(_, env) {
    await ensureSchema(env.DB);
    await env.DB.batch(
      [
        "DELETE FROM saas_sessions WHERE expires_at<=unixepoch()",
        "DELETE FROM saas_oauth_transactions WHERE expires_at<=unixepoch()",
        "DELETE FROM saas_polar_events WHERE received_at<unixepoch()-7776000",
      ].map((s) => env.DB.prepare(s)),
    );
  },
};
