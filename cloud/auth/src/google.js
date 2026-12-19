import { createRemoteJWKSet, jwtVerify, base64url } from "jose";
import {
  random,
  hash,
  now,
  cookie,
  readCookie,
  sessionName,
  transactionName,
  mailToken,
  originHeaders,
  originUrl,
  failure,
} from "./session.js";

const keys = createRemoteJWKSet(
  new URL("https://www.googleapis.com/oauth2/v3/certs"),
);
export function configured(env) {
  return Boolean(
    env.GOOGLE_CLIENT_ID &&
    env.GOOGLE_CLIENT_SECRET &&
    env.SESSION_SECRET?.length >= 32 &&
    env.GATEWAY_TOKEN?.length >= 32 &&
    env.MAIL_ORIGIN,
  );
}
export async function start(env, link = null) {
  if (!configured(env)) return failure(503, "provider_unavailable");
  const state = random(),
    browser = random(),
    nonce = random(),
    verifier = random();
  await env.DB.prepare(
    "INSERT INTO saas_oauth_transactions(state_hash,browser_hash,nonce,verifier,expires_at,link_id,link_ticket) VALUES(?,?,?,?,?,?,?)",
  )
    .bind(
      await hash(state),
      await hash(browser),
      nonce,
      verifier,
      now() + 600,
      link?.user_id ?? null,
      link?.ticket ?? null,
    )
    .run();
  const url = new URL("https://accounts.google.com/o/oauth2/v2/auth");
  const challenge = base64url.encode(
    new Uint8Array(
      await crypto.subtle.digest("SHA-256", new TextEncoder().encode(verifier)),
    ),
  );
  url.search = new URLSearchParams({
    client_id: env.GOOGLE_CLIENT_ID,
    redirect_uri: env.GOOGLE_REDIRECT_URI,
    response_type: "code",
    scope: "openid email profile",
    state,
    nonce,
    code_challenge: challenge,
    code_challenge_method: "S256",
  });
  return link
    ? Response.json(
        { url: url.href },
        { headers: { "Set-Cookie": cookie(transactionName, browser, 600) } },
      )
    : new Response(null, {
        status: 303,
        headers: {
          Location: url.href,
          "Set-Cookie": cookie(transactionName, browser, 600),
        },
      });
}
export async function identity(db, claims, preferred) {
  const candidate = preferred ?? crypto.randomUUID().replaceAll("-", "");
  const bySubject =
    "SELECT user_id FROM saas_auth_accounts WHERE provider='google' AND subject=?";
  await db.batch([
    db
      .prepare(
        "INSERT INTO saas_users(id,email,name,avatar_url) SELECT ?,?,?,? WHERE NOT EXISTS (" +
          bySubject +
          ") ON CONFLICT(id) DO NOTHING",
      )
      .bind(
        candidate,
        claims.email,
        claims.name ?? null,
        claims.picture ?? null,
        claims.sub,
      ),
    db
      .prepare(
        "INSERT INTO saas_auth_accounts SELECT 'google',?,id FROM saas_users WHERE id=? ON CONFLICT(provider,subject) DO NOTHING",
      )
      .bind(claims.sub, candidate),
    db
      .prepare(
        "INSERT INTO saas_subscriptions(user_id) SELECT id FROM saas_users WHERE id=? ON CONFLICT(user_id) DO NOTHING",
      )
      .bind(candidate),
    db
      .prepare(
        "UPDATE saas_users SET name=?,avatar_url=?,email=? WHERE id=(" +
          bySubject +
          ")",
      )
      .bind(
        claims.name ?? null,
        claims.picture ?? null,
        claims.email,
        claims.sub,
      ),
  ]);
  return db.prepare(bySubject).bind(claims.sub).first("user_id");
}
export async function callback(
  request,
  env,
  { fetcher = fetch, jwks = keys } = {},
) {
  const params = new URL(request.url).searchParams;
  const headers = new Headers({
    Location: env.APP_URL + "/?sso_error=sso_failed",
    "Set-Cookie": cookie(transactionName, "", 0),
  });
  const finish = () => new Response(null, { status: 303, headers });
  try {
    const state = params.get("state"),
      browser = readCookie(request, transactionName);
    if (!browser || !/^[a-f0-9]{64}$/.test(state ?? "")) return finish();
    const tx = await env.DB.prepare(
      "DELETE FROM saas_oauth_transactions WHERE state_hash=? AND browser_hash=? AND expires_at>? RETURNING nonce,verifier,link_id,link_ticket",
    )
      .bind(await hash(state), await hash(browser), now())
      .first();
    if (!tx || params.has("error") || !params.get("code")) return finish();
    const response = await fetcher("https://oauth2.googleapis.com/token", {
      method: "POST",
      redirect: "error",
      signal: AbortSignal.timeout(10000),
      body: new URLSearchParams({
        grant_type: "authorization_code",
        client_id: env.GOOGLE_CLIENT_ID,
        client_secret: env.GOOGLE_CLIENT_SECRET,
        code: params.get("code"),
        redirect_uri: env.GOOGLE_REDIRECT_URI,
        code_verifier: tx.verifier,
      }),
    });
    if (!response.ok) return finish();
    const { id_token } = await response.json();
    const { payload } = await jwtVerify(id_token, jwks, {
      issuer: ["https://accounts.google.com", "accounts.google.com"],
      audience: env.GOOGLE_CLIENT_ID,
      algorithms: ["RS256"],
      requiredClaims: ["sub", "email", "exp", "iat", "nonce"],
    });
    if (
      !payload.sub ||
      payload.nonce !== tx.nonce ||
      payload.email_verified !== true ||
      typeof payload.email !== "string" ||
      ((payload.azp ||
        (Array.isArray(payload.aud) && payload.aud.length > 1)) &&
        payload.azp !== env.GOOGLE_CLIENT_ID)
    )
      return finish();
    const previous = await env.DB.prepare(
      "SELECT user_id FROM saas_auth_accounts WHERE provider='google' AND subject=?",
    )
      .bind(payload.sub)
      .first("user_id");
    if (tx.link_id && previous && previous !== tx.link_id) return finish();
    const user = tx.link_id ?? (await identity(env.DB, payload)),
      raw = random();
    const bridge = originHeaders(env);
    bridge.set("Authorization", "Bearer " + env.GATEWAY_TOKEN);
    bridge.set("Content-Type", "application/json");
    const grant = await fetcher(originUrl(env, "/internal/cloud/session"), {
      method: "POST",
      headers: bridge,
      redirect: "error",
      signal: AbortSignal.timeout(15000),
      body: JSON.stringify({
        user_id: user,
        email: payload.email,
        session: await mailToken(env, raw),
        link: tx.link_ticket,
      }),
    });
    if (!grant.ok) {
      if (grant.status === 409 && !previous && !tx.link_id) {
        await env.DB.prepare(
          "DELETE FROM saas_users WHERE id=? AND NOT EXISTS (SELECT 1 FROM saas_sessions WHERE user_id=?)",
        )
          .bind(user, user)
          .run();
        headers.set("Location", env.APP_URL + "/?sso_error=cloudLinkRequired");
      }
      return finish();
    }
    if (
      tx.link_id &&
      (await identity(env.DB, payload, tx.link_id)) !== tx.link_id
    )
      return finish();
    await env.DB.prepare(
      "INSERT INTO saas_sessions(token_hash,user_id,expires_at) VALUES(?,?,?)",
    )
      .bind(await hash(raw), user, now() + 2592000)
      .run();
    headers.append("Set-Cookie", cookie(sessionName, raw, 2592000));
    headers.set("Location", env.APP_URL + "/?signed_in=1");
  } catch {
    /* Only a generic error is returned to the browser. */
  }
  return finish();
}
