// Each statement in these migrations ends at a line-ending semicolon.
// Register new immutable SQL files in order; never edit an applied migration.
import migrations from "../.generated/migrations.js";
const ready = new WeakMap();

export async function migrate(db, versions = migrations) {
  await db
    .prepare(
      "CREATE TABLE IF NOT EXISTS saas_migrations (version TEXT PRIMARY KEY, checksum TEXT NOT NULL, applied_at INTEGER NOT NULL DEFAULT (unixepoch()))",
    )
    .run();
  const ledger = await db
    .prepare("SELECT version,checksum FROM saas_migrations")
    .all();
  const applied = new Map(
    ledger.results.map((row) => [row.version, row.checksum]),
  );
  for (const [version, sql] of versions) {
    const checksum = Array.from(
      new Uint8Array(
        await crypto.subtle.digest("SHA-256", new TextEncoder().encode(sql)),
      ),
      (b) => b.toString(16).padStart(2, "0"),
    ).join("");
    const lookup = () =>
      db
        .prepare("SELECT checksum FROM saas_migrations WHERE version=?")
        .bind(version)
        .first("checksum");
    const previous = applied.get(version);
    if (previous === checksum) continue;
    if (previous !== undefined)
      throw new Error("Applied migration changed: " + version);
    const boundary = /^-- statement-break[ \t]*$/m;
    const statements = (
      boundary.test(sql)
        ? sql.split(boundary)
        : sql.trim().split(/;[ \t]*(?:\r?\n|$)/)
    ).filter((s) => s.trim());
    try {
      await db.batch([
        db
          .prepare("INSERT INTO saas_migrations(version,checksum) VALUES(?,?)")
          .bind(version, checksum),
        ...statements.map((s) => db.prepare(s)),
      ]);
    } catch (error) {
      if ((await lookup()) !== checksum) throw error;
    }
  }
}
export function ensureSchema(db) {
  if (!ready.has(db))
    ready.set(
      db,
      migrate(db).catch((error) => {
        ready.delete(db);
        throw error;
      }),
    );
  return ready.get(db);
}
