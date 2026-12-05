#!/usr/bin/env node
// req-0001 · RF-009 · RN-022 · CA-013 — Checks that no source file carries a raw colour
// literal.
//
// Only `src/lib/theme/tokens.css` may declare colours: every other file must
// consume the semantic tokens, so light and dark stay a single source of
// truth. The entry document is audited as well.

import { readdir, readFile } from "node:fs/promises";
import { dirname, extname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const SOURCE_DIR = join(ROOT, "src");
const ENTRY_DOCUMENT = join(ROOT, "index.html");

/** The only file allowed to declare raw colour literals. */
const TOKEN_FILE = join("lib", "theme", "tokens.css");

/** The file extensions scanned for colour literals. */
const EXTENSIONS = [".ts", ".js", ".svelte", ".css"];

/** CSS named colours; `transparent`, `currentColor` and `inherit` are allowed. */
const NAMED_COLOURS = [
  "aliceblue", "antiquewhite", "aqua", "aquamarine", "azure", "beige", "bisque",
  "black", "blanchedalmond", "blue", "blueviolet", "brown", "burlywood",
  "cadetblue", "chartreuse", "chocolate", "coral", "cornflowerblue", "cornsilk",
  "crimson", "cyan", "darkblue", "darkcyan", "darkgoldenrod", "darkgray",
  "darkgreen", "darkgrey", "darkkhaki", "darkmagenta", "darkolivegreen",
  "darkorange", "darkorchid", "darkred", "darksalmon", "darkseagreen",
  "darkslateblue", "darkslategray", "darkslategrey", "darkturquoise",
  "darkviolet", "deeppink", "deepskyblue", "dimgray", "dimgrey", "dodgerblue",
  "firebrick", "floralwhite", "forestgreen", "fuchsia", "gainsboro",
  "ghostwhite", "gold", "goldenrod", "gray", "green", "greenyellow", "grey",
  "honeydew", "hotpink", "indianred", "indigo", "ivory", "khaki", "lavender",
  "lavenderblush", "lawngreen", "lemonchiffon", "lightblue", "lightcoral",
  "lightcyan", "lightgoldenrodyellow", "lightgray", "lightgreen", "lightgrey",
  "lightpink", "lightsalmon", "lightseagreen", "lightskyblue", "lightslategray",
  "lightslategrey", "lightsteelblue", "lightyellow", "lime", "limegreen",
  "linen", "magenta", "maroon", "mediumaquamarine", "mediumblue",
  "mediumorchid", "mediumpurple", "mediumseagreen", "mediumslateblue",
  "mediumspringgreen", "mediumturquoise", "mediumvioletred", "midnightblue",
  "mintcream", "mistyrose", "moccasin", "navajowhite", "navy", "oldlace",
  "olive", "olivedrab", "orange", "orangered", "orchid", "palegoldenrod",
  "palegreen", "paleturquoise", "palevioletred", "papayawhip", "peachpuff",
  "peru", "pink", "plum", "powderblue", "purple", "rebeccapurple", "red",
  "rosybrown", "royalblue", "saddlebrown", "salmon", "sandybrown", "seagreen",
  "seashell", "sienna", "silver", "skyblue", "slateblue", "slategray",
  "slategrey", "snow", "springgreen", "steelblue", "tan", "teal", "thistle",
  "tomato", "turquoise", "violet", "wheat", "white", "whitesmoke", "yellow",
  "yellowgreen",
];

/** The colour notations rejected outside the token file. */
const PATTERNS = [
  {
    name: "hexadecimal colour",
    source:
      "(?<![A-Za-z0-9{_-])#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{7}|[0-9a-fA-F]{6}|[0-9a-fA-F]{5}|[0-9a-fA-F]{4}|[0-9a-fA-F]{3})(?![0-9a-zA-Z_])",
  },
  {
    name: "functional colour",
    source: "\\b(?:color-mix|rgba?|hsla?|hwb|oklab|oklch|lab|lch|color)\\s*\\(",
  },
  {
    name: "named colour",
    source: `\\b(?:${NAMED_COLOURS.join("|")})\\b(?![\\w-])`,
  },
];

/**
 * Lists the files of a directory, recursively.
 *
 * @param {string} directory the directory to walk.
 * @returns {Promise<string[]>} the absolute path of every candidate file.
 */
async function collectFiles(directory) {
  const entries = await readdir(directory, { withFileTypes: true });
  const files = [];

  for (const entry of entries) {
    const path = join(directory, entry.name);

    if (entry.isDirectory()) {
      files.push(...(await collectFiles(path)));
    } else if (EXTENSIONS.includes(extname(entry.name))) {
      files.push(path);
    }
  }

  return files;
}

const files = [...(await collectFiles(SOURCE_DIR)), ENTRY_DOCUMENT];
const findings = [];

for (const file of files) {
  if (relative(SOURCE_DIR, file) === TOKEN_FILE) {
    continue;
  }

  const content = await readFile(file, "utf8");
  const lines = content.split(/\r?\n/);

  lines.forEach((line, index) => {
    for (const pattern of PATTERNS) {
      const match = new RegExp(pattern.source, "gi").exec(line);

      if (match) {
        findings.push({
          file: relative(ROOT, file),
          line: index + 1,
          pattern: pattern.name,
          literal: match[0].trim(),
        });
      }
    }
  });
}

if (findings.length > 0) {
  for (const finding of findings) {
    console.error(
      `tokens: ${finding.file}:${finding.line} — ${finding.pattern} outside the token file (${finding.literal})`,
    );
  }

  console.error(
    `tokens: FAILED — ${findings.length} raw colour literal(s) outside src/lib/theme/tokens.css`,
  );
  process.exit(1);
}

console.log(
  `tokens: OK — ${files.length} source files scanned, no raw colour literal outside src/lib/theme/tokens.css`,
);
