// Wrangler and the test runner use the same ordered manifest.
import { mkdir, readdir, writeFile } from "node:fs/promises";
const root = new URL("../", import.meta.url);
const files = (await readdir(new URL("migrations/", root)))
  .filter((name) => name.endsWith(".sql"))
  .sort();
const lines = files.map((name, i) => {
  if (
    !/^\d{4}_[a-z0-9_]+\.sql$/.test(name) ||
    Number(name.slice(0, 4)) !== i + 1
  )
    throw new Error("Invalid migration sequence: " + name);
  return "import m" + i + ' from "../migrations/' + name + '";';
});
lines.push(
  "export default [" +
    files
      .map((file, i) => '["' + file.slice(0, -4) + '",m' + i + "]")
      .join(",") +
    "];",
);
await mkdir(new URL(".generated/", root), { recursive: true });
await writeFile(
  new URL(".generated/migrations.js", root),
  lines.join("\n") + "\n",
);
