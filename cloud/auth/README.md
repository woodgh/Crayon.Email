# Crayon Email SaaS authentication

The hosted dashboard uses the Worker at `https://api.crayon.email`. A self-hosted server with no `CRAYON_GATEWAY_TOKEN` uses only its local authentication. SMTP and IMAP keep their existing credentials. Existing local tenant accounts must sign in and explicitly choose **Settings → Account → Link Google account**. Administrator accounts use the existing local sign-in.

## Initial production configuration

1. In Google Auth Platform configure the existing web OAuth client for origin `https://crayon.email` and the exact redirect URI `https://api.crayon.email/auth/google/callback`. Configure External audience, authorized test users, branding, support contact, privacy and terms before publishing.
2. From this directory run `npm ci`, then use `npx wrangler secret put NAME` for each required secret below. Secret values belong in the deployment environment.
3. On the hosted dashboard, sign in as the local administrator and open Settings → Applications → Google sign-in connection. Enter the Worker gateway token and select Verify and connect. The server verifies the Worker schema before saving the credential in a private file on the data volume. Alternatively, on the VPS, pass the same gateway credential through the mailserver environment as `CRAYON_GATEWAY_TOKEN`. Install the matching container revision and recreate the service. The startup log reports **Cloud authentication schema ready** when its required migration checksum matches the Worker's ledger.
4. At Polar, subscribe the endpoint `https://api.crayon.email/webhooks/polar` to `customer.state_changed` as a Standard Webhooks JSON delivery. Use the same product, organization and environment for checkout and webhook delivery.
5. Test one new Google user, sign out and back in, and test one existing tenant through the explicit account-link flow. Test Polar in its own isolated environment before accepting payments. Configure the Worker login client before enabling hosted Google on the VPS.

| Worker secret | Purpose |
|---|---|
| GOOGLE_CLIENT_ID, GOOGLE_CLIENT_SECRET | Web OAuth client |
| SESSION_SECRET | Independent random secret of at least 32 bytes used to derive the scoped Rust session credential |
| GATEWAY_TOKEN | Independent random credential shared only with the Rust HTTPS bridge |
| POLAR_ACCESS_TOKEN, POLAR_PRODUCT_ID, POLAR_WEBHOOK_SECRET | Checkout, customer state and signature verification |
| ACCESS_CLIENT_ID, ACCESS_CLIENT_SECRET | Optional Cloudflare Access credentials for an origin protected by Access |

`MAIL_ORIGIN` is an HTTPS origin with no trailing slash. The current public VPS origin is `https://crayon.email`. The gateway uses the user's Rust tenant session for domain and mailbox operations. Existing self-hosted routes authorize access as before. Sessions revoked or disabled on the VPS cease to grant access. D1 stores only the hash of a browser session token. Rotating SESSION_SECRET invalidates the mail credentials derived for existing SaaS sessions.

## D1 migrations on startup

The Worker binds to the existing **crayon** database. The SaaS tables and ledger use the `saas_` prefix. The Worker prepares the schema on cold authenticated API access, on its scheduled job, or when the VPS calls `POST /internal/schema` at startup. The VPS checks the checksum of its newest bundled migration and retries a failed preparation with backoff while mail protocols continue serving.

Add an immutable file such as `migrations/0003_example.sql`. Numbers must be contiguous. The build discovers these files automatically. Each SQL statement ends in a semicolon at the end of a line. For compound SQL such as triggers, separate complete statements using a standalone `-- statement-break` line instead. A D1 batch applies each version and its ledger entry atomically. Concurrent starters check the winning transaction's checksum. To correct an applied change, add another migration. Use additive changes when old and new versions can run together.

Run `npm test` with Node 24+ and `npx wrangler deploy --dry-run` before publishing. Deploy the matching Worker first, then roll out the VPS image. Normally no manual D1 SQL command is needed. To inspect the ledger, run:

```sh
npx wrangler d1 execute crayon --remote --command 'SELECT version, applied_at FROM saas_migrations ORDER BY version'
```

## Pages

The existing Svelte frontend can also run on Pages. Build `frontend/dist` with `npm ci && npm run build` in `frontend/`. Its Pages Functions middleware forwards legacy API requests to a configured `MAIL_ORIGIN`. Before routing the apex to Pages, set a **separate TLS origin hostname for the VPS** in both Pages and Worker settings, permit both to reach it, and verify the legacy callback/redirect settings for any other enabled providers. Do not use the Pages hostname as its own upstream. The Worker publishes independently from GHCR.

## Verification

The Worker test uses a local D1 instance, signed test ID tokens, a simulated token endpoint and mail bridge, and signed Polar fixtures. Rust storage tests exercise tenant creation, explicit linking, local session revocation and account deletion. Live Google consent, production TLS routing and a real Polar checkout require the operator's credentials and provider configuration.
