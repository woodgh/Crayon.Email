import test from "node:test";
import worker from "../src/index.js";
import assert from "node:assert/strict";
import { getPlatformProxy } from "wrangler";
import { SignJWT, generateKeyPair } from "jose";
import { Webhook } from "standardwebhooks";
import { migrate } from "../src/migrations.js";
import { start, callback } from "../src/google.js";
import { current } from "../src/session.js";
import { webhook } from "../src/billing.js";

test("local D1 migration, Google registration, repeat login, logout and billing", async (t) => {
  const runtime = await getPlatformProxy({ persist: false });
  t.after(() => runtime.dispose());
  const env = {
    ...runtime.env,
    MAIL_ORIGIN: "https://mail.test",
    SESSION_SECRET: "s".repeat(40),
    GATEWAY_TOKEN: "g".repeat(40),
    GOOGLE_CLIENT_ID: "sample",
    GOOGLE_CLIENT_SECRET: "fixture",
    POLAR_WEBHOOK_SECRET: "testsecret",
    POLAR_PRODUCT_ID: "product",
  };
  const db = env.DB;
  await Promise.all([migrate(db), migrate(db)]);
  await assert.rejects(migrate(db, [["0001_auth", "SELECT 1;"]]));
  await assert.rejects(
    migrate(db, [
      [
        "0002_invalid",
        "CREATE TABLE should_roll_back(id INTEGER);\nINVALID SQL;",
      ],
    ]),
  );
  assert.equal(
    await db
      .prepare("SELECT name FROM sqlite_schema WHERE name='should_roll_back'")
      .first(),
    null,
  );
  assert.equal(
    await db
      .prepare(
        "SELECT version FROM saas_migrations WHERE version='0002_invalid'",
      )
      .first(),
    null,
  );
  const { publicKey, privateKey } = await generateKeyPair("RS256");
  let grants = [];
  async function login(subject, wrongNonce = false) {
    const started = await start(env);
    const google = new URL(started.headers.get("location"));
    const callbackURL = new URL(env.GOOGLE_REDIRECT_URI);
    callbackURL.search = new URLSearchParams({
      code: "example",
      state: google.searchParams.get("state"),
    });
    const request = new Request(callbackURL, {
      headers: { Cookie: started.headers.get("set-cookie").split(";")[0] },
    });
    async function fetcher(url, options) {
      if (url.startsWith("https://oauth2.googleapis.com/")) {
        const challenge = Buffer.from(
          await crypto.subtle.digest(
            "SHA-256",
            new TextEncoder().encode(options.body.get("code_verifier")),
          ),
        ).toString("base64url");
        assert.equal(challenge, google.searchParams.get("code_challenge"));
        const token = await new SignJWT({
          nonce: wrongNonce ? "other" : google.searchParams.get("nonce"),
          email: "member@example.test",
          email_verified: true,
        })
          .setProtectedHeader({ alg: "RS256" })
          .setIssuer("https://accounts.google.com")
          .setAudience("sample")
          .setSubject(subject)
          .setIssuedAt()
          .setExpirationTime("5m")
          .sign(privateKey);
        return Response.json({ id_token: token });
      }
      assert.equal(url, "https://mail.test/internal/cloud/session");
      grants.push(JSON.parse(options.body));
      return new Response(null, { status: 204 });
    }
    const result = await callback(request, env, { fetcher, jwks: publicKey });
    assert.match(
      (await callback(request, env, { fetcher, jwks: publicKey })).headers.get(
        "location",
      ),
      /sso_error/,
    );
    return result;
  }
  assert.match((await login("one", true)).headers.get("location"), /sso_error/);
  const first = await login("one");
  assert.match(first.headers.get("location"), /signed_in=1/);
  await login("one");
  assert.equal(grants[0].user_id, grants[1].user_id);
  assert.notEqual(grants[0].session, grants[1].session);
  const cookies = first.headers
    .getSetCookie()
    .find((v) => v.startsWith("__Host-crayon_session="))
    .split(";")[0];
  const request = new Request("https://api.crayon.email/auth/me", {
    headers: { Cookie: cookies },
  });
  const session = await current(request, env);
  assert.equal(session.user.plan, "free");
  const event = {
    type: "customer.state_changed",
    timestamp: new Date().toISOString(),
    data: {
      external_id: session.user.id,
      id: "customer",
      active_subscriptions: [
        { id: "sub", product_id: "product", status: "active" },
      ],
    },
  };
  const body = JSON.stringify(event),
    time = new Date(),
    signer = new Webhook(btoa(env.POLAR_WEBHOOK_SECRET));
  const signed = () =>
    new Request("https://api.crayon.email/webhooks/polar", {
      method: "POST",
      body,
      headers: {
        "webhook-id": "event",
        "webhook-timestamp": String(Math.floor(time.getTime() / 1000)),
        "webhook-signature": signer.sign("event", time, body),
      },
    });
  assert.equal((await webhook(signed(), env)).status, 204);
  assert.equal((await webhook(signed(), env)).status, 204);
  assert.equal((await current(request, env)).user.plan, "paid");
  const originalFetch = globalThis.fetch;
  t.after(() => {
    globalThis.fetch = originalFetch;
  });
  globalThis.fetch = async (url, options) => {
    if (String(url) !== "https://mail.test/api/session")
      return originalFetch(url, options);
    assert.equal(
      options.headers.get("Cookie"),
      "__Host-rmail=" + grants[0].session,
    );
    return options.method === "DELETE"
      ? new Response(null, { status: 204 })
      : Response.json({ tenant: true });
  };
  const testEnv = {
    ...env,
    API_LIMIT: { limit: async () => ({ success: true }) },
  };
  const me = await worker.fetch(request, testEnv);
  assert.equal(me.status, 200);
  assert.equal((await me.json()).subscription.plan, "paid");
  const logout = (origin) =>
    new Request("https://api.crayon.email/auth/logout", {
      method: "POST",
      headers: { Cookie: cookies, Origin: origin, "X-RMail-Request": "1" },
    });
  assert.equal(
    (await worker.fetch(logout("https://other.test"), testEnv)).status,
    403,
  );
  const signedOut = await worker.fetch(logout(env.APP_URL), testEnv);
  assert.equal(signedOut.status, 204);
  assert.match(signedOut.headers.get("Set-Cookie"), /Max-Age=0/);
  assert.equal(await current(request, env), null);
});
