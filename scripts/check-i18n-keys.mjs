#!/usr/bin/env node
// req-0001 · RF-009 · RN-021 · CA-009 — Checks that every locale catalog carries the
// same key set.
//
// A catalog that drifts from the reference makes the English fallback
// invisible, so the check fails with the list of the missing and extra keys.

import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const CATALOG_DIR = join(ROOT, "src", "lib", "i18n");

/** The catalog used as reference for the comparison. */
const REFERENCE = "en";

/** The locales shipped with the application. */
const LOCALES = ["en", "pt", "es", "it"];

/**
 * Flattens a catalog into the list of its dotted keys.
 *
 * @param {unknown} value current node of the catalog.
 * @param {string} prefix dotted path of the parent node.
 * @returns {string[]} the dotted keys found under the node.
 */
function flatten(value, prefix = "") {
  if (value === null || typeof value !== "object" || Array.isArray(value)) {
    return prefix ? [prefix] : [];
  }

  return Object.entries(value).flatMap(([key, child]) =>
    flatten(child, prefix ? `${prefix}.${key}` : key),
  );
}

/**
 * Reads the sorted key set of a catalog.
 *
 * @param {string} locale the locale of the catalog.
 * @returns {Promise<string[]>} the sorted dotted keys of the catalog.
 */
async function readKeys(locale) {
  const path = join(CATALOG_DIR, `${locale}.json`);
  const raw = await readFile(path, "utf8");

  return flatten(JSON.parse(raw)).sort();
}

const referenceKeys = await readKeys(REFERENCE);
const divergences = [];

for (const locale of LOCALES) {
  const keys = await readKeys(locale);
  const missing = referenceKeys.filter((key) => !keys.includes(key));
  const extra = keys.filter((key) => !referenceKeys.includes(key));

  if (missing.length > 0 || extra.length > 0) {
    divergences.push({ locale, missing, extra });
  }
}

if (divergences.length > 0) {
  for (const divergence of divergences) {
    console.error(`i18n: the catalog "${divergence.locale}" diverges from "${REFERENCE}"`);

    for (const key of divergence.missing) {
      console.error(`  missing: ${key}`);
    }

    for (const key of divergence.extra) {
      console.error(`  extra:   ${key}`);
    }
  }

  console.error(
    `i18n: FAILED — ${divergences.length} of ${LOCALES.length} catalogs diverge from "${REFERENCE}"`,
  );
  process.exit(1);
}

console.log(
  `i18n: OK — ${LOCALES.length} catalogs carry the same ${referenceKeys.length} keys`,
);
