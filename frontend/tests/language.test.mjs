import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { chooseLocale, translate } from "../src/services/language.ts";
const root = new URL("../src/locales/", import.meta.url);
const resources = Object.fromEntries(
  readdirSync(root).map((file) => [
    file.slice(0, -5),
    JSON.parse(readFileSync(new URL(file, root), "utf8")),
  ]),
);
const supported = Object.keys(resources);
test("user preference, browser scripts, server fallback and English", () => {
  for (const [personal, browser, server, result] of [
    ["ko", ["ja-JP"], "en", "ko"],
    [null, ["zh-HK"], "en", "zh-TW"],
    [null, ["zh-Hans-SG"], "en", "zh-CN"],
    [null, ["sv", "ja-JP"], "en", "ja"],
    [null, ["fr-CA"], "en", "fr"],
    ["ar-EG", [], "en", "ar"],
    ["it-IT", [], "en", "it"],
    ["pt-BR", ["de-DE"], "en", "pt"],
    [null, ["@invalid"], "ko", "ko"],
    [null, [], "xx", "en"],
  ])
    assert.equal(chooseLocale(supported, personal, browser, server), result);
});
test("all shipped resources contain translations for every English label", () => {
  assert.deepEqual(supported.sort(), ["ar", "de", "en", "es", "fr", "hi", "it", "ja", "ko", "pt", "ru", "th", "vi", "zh-CN", "zh-TW"]);
  for (const [locale, strings] of Object.entries(resources)) {
    assert.deepEqual(
      Object.keys(strings).sort(),
      Object.keys(resources.en).sort(),
      locale,
    );
    for (const [key, english] of Object.entries(resources.en)) {
      const placeholders = text => (text.match(/\{\w+\}/g) ?? []).sort();
      assert.deepEqual(placeholders(strings[key]), placeholders(english), locale + ": " + key);
    }
    assert.ok(
      Object.values(strings).every(
        (s) => typeof s === "string" && s.trim().length,
      ),
    );
  }
  assert.equal(
    translate({ en: { test: "fallback" }, ko: {} }, "ko", "test"),
    "fallback",
  );
});
