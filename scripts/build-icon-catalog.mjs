// Builds the bundled offline icon catalog from the official `lucide-static`
// npm package (pinned in package.json):
//
//     node scripts/build-icon-catalog.mjs
//
// Output (committed, so normal builds need neither this script nor the network):
//   assets/icons/lucide.tsv          one icon per line: name <TAB> tags <TAB> SVG body
//   assets/icons/lucide.LICENSE      upstream license text, unmodified
//   assets/icons/lucide.SOURCE.json  provenance: package, version, counts, content hash
//
// Brand and trademark icons are excluded (DESIGN.md, "SVG and library").

import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const PACKAGE_DIRECTORY = join("node_modules", "lucide-static");
const OUTPUT_DIRECTORY = join("assets", "icons");
const MAX_BODY_BYTES = 8 * 1024;

const BRAND_ICONS = new Set([
  "apple", "chrome", "chromium", "codepen", "codesandbox", "dribbble", "facebook", "figma", "firefox",
  "framer", "github", "gitlab", "instagram", "linkedin", "pocket", "rail-symbol", "slack", "trello",
  "twitch", "twitter", "youtube",
]);

const manifest = JSON.parse(readFileSync(join(PACKAGE_DIRECTORY, "package.json"), "utf8"));
const tags = JSON.parse(readFileSync(join(PACKAGE_DIRECTORY, "tags.json"), "utf8"));
const iconDirectory = join(PACKAGE_DIRECTORY, "icons");

const lines = [];
const skipped = [];
for (const fileName of readdirSync(iconDirectory).sort()) {
  if (!fileName.endsWith(".svg")) {
    continue;
  }
  const name = fileName.slice(0, -".svg".length);
  if (!/^[a-z][a-z0-9-]{0,63}$/.test(name) || BRAND_ICONS.has(name)) {
    skipped.push(name);
    continue;
  }
  const svg = readFileSync(join(iconDirectory, fileName), "utf8");
  const match = /<svg\b[^>]*>([\s\S]*)<\/svg>/.exec(svg);
  if (match === null) {
    throw new Error(`Unexpected SVG structure in ${fileName}`);
  }
  // One line per icon: collapse whitespace so the body has no tabs or newlines.
  const body = match[1].replace(/\s+/g, " ").replace(/> </g, "><").trim();
  if (body.length === 0 || body.length > MAX_BODY_BYTES) {
    throw new Error(`Unexpected body size in ${fileName}`);
  }
  const iconTags = (tags[name] ?? [])
    .map((tag) => String(tag).toLowerCase().replace(/[\t\n\r,]+/g, " ").trim())
    .filter((tag) => tag.length > 0);
  lines.push(`${name}\t${iconTags.join(",")}\t${body}`);
}

const catalog = `${lines.join("\n")}\n`;
mkdirSync(OUTPUT_DIRECTORY, { recursive: true });
writeFileSync(join(OUTPUT_DIRECTORY, "lucide.tsv"), catalog, "utf8");
writeFileSync(join(OUTPUT_DIRECTORY, "lucide.LICENSE"), readFileSync(join(PACKAGE_DIRECTORY, "LICENSE")));
writeFileSync(
  join(OUTPUT_DIRECTORY, "lucide.SOURCE.json"),
  `${JSON.stringify(
    {
      collection: "lucide",
      title: "Lucide",
      package: "lucide-static",
      version: manifest.version,
      registry: "https://registry.npmjs.org/",
      upstream: "https://github.com/lucide-icons/lucide",
      license: manifest.license,
      icons: lines.length,
      excluded: skipped,
      catalogSha256: createHash("sha256").update(catalog).digest("hex"),
      modifications: "SVG wrapper removed and whitespace collapsed; artwork unchanged.",
    },
    null,
    2,
  )}\n`,
  "utf8",
);

console.log(`lucide ${manifest.version} (${manifest.license}): ${lines.length} icons, ${skipped.length} excluded, ${catalog.length} bytes`);
