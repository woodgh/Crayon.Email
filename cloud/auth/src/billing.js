import { Webhook } from "standardwebhooks";
import { failure } from "./session.js";
export async function checkout(env, user) {
  if (!env.POLAR_ACCESS_TOKEN || !env.POLAR_PRODUCT_ID)
    return failure(503, "billingUnavailable");
  const auth = { Authorization: "Bearer " + env.POLAR_ACCESS_TOKEN };
  const state = await fetch(
    "https://api.polar.sh/v1/customers/external/" +
      encodeURIComponent(user.id) +
      "/state",
    { headers: auth, redirect: "error", signal: AbortSignal.timeout(10000) },
  );
  if (!state.ok && state.status !== 404)
    return failure(502, "billingUnavailable");
  const portal =
    state.ok &&
    (await state.json()).active_subscriptions.some(
      (s) => s.product_id === env.POLAR_PRODUCT_ID,
    );
  const body = portal
    ? { external_customer_id: user.id, return_url: env.APP_URL + "/return" }
    : {
        external_customer_id: user.id,
        products: [env.POLAR_PRODUCT_ID],
        customer_email: user.email,
        success_url: env.APP_URL + "/success?checkout_id={CHECKOUT_ID}",
        return_url: env.APP_URL + "/return",
      };
  const res = await fetch(
    "https://api.polar.sh/v1/" + (portal ? "customer-sessions/" : "checkouts/"),
    {
      method: "POST",
      redirect: "error",
      headers: {
        Authorization: "Bearer " + env.POLAR_ACCESS_TOKEN,
        "Content-Type": "application/json",
      },
      body: JSON.stringify(body),
    },
  );
  if (!res.ok) return failure(502, "billingUnavailable");
  const data = await res.json(),
    url = new URL(portal ? data.customer_portal_url : data.url);
  if (url.protocol !== "https:") return failure(502, "billingUnavailable");
  return Response.json({ url: url.href });
}
// Subscribe to customer.state_changed to receive the complete active subscription set.
export async function webhook(request, env) {
  if (!env.POLAR_WEBHOOK_SECRET || !env.POLAR_PRODUCT_ID)
    return failure(503, "billingUnavailable");
  let event;
  try {
    const signed = await request.text();
    event = new Webhook(btoa(env.POLAR_WEBHOOK_SECRET)).verify(
      signed,
      Object.fromEntries(request.headers),
    );
  } catch {
    return failure(403, "invalid_signature");
  }
  if (event.type !== "customer.state_changed")
    return new Response(null, { status: 204 });
  const customer = event.data;
  if (
    !Array.isArray(customer?.active_subscriptions) ||
    !Number.isFinite(Date.parse(event.timestamp))
  )
    return failure(400, "invalid_event");
  const subscription = customer.active_subscriptions.find(
    (s) => s.product_id === env.POLAR_PRODUCT_ID,
  );
  const eventId = request.headers.get("webhook-id"),
    at = new Date(event.timestamp).toISOString();
  await env.DB.batch([
    env.DB.prepare(
      "UPDATE saas_subscriptions SET customer_id=?,subscription_id=?,plan=?,status=?,period_end=?,details=?,event_at=? WHERE user_id=? AND event_at<=? AND NOT EXISTS (SELECT 1 FROM saas_polar_events WHERE id=?)",
    ).bind(
      customer.id,
      subscription?.id ?? null,
      subscription ? "paid" : "free",
      subscription?.status ?? "active",
      subscription?.current_period_end ?? null,
      JSON.stringify(
        subscription
          ? {
              amount: subscription.amount,
              currency: subscription.currency,
              interval: subscription.recurring_interval,
              started_at: subscription.started_at,
              cancel_at_period_end: subscription.cancel_at_period_end,
            }
          : {},
      ),
      at,
      customer.external_id ?? "",
      at,
      eventId,
    ),
    env.DB.prepare(
      "INSERT OR IGNORE INTO saas_polar_events(id) VALUES(?)",
    ).bind(eventId),
  ]);
  return new Response(null, { status: 204 });
}
