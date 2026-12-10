// Builds the bundled offline icon catalogs from pinned npm packages:
//
//     node scripts/build-icon-catalog.mjs
//
// Collections (all dev dependencies in package.json):
//   lucide        lucide-static                    ISC      line icons, tintable
//   devicon       devicon                          MIT      colored language and tool logos
//   simple-icons  simple-icons                     CC0-1.0  single-color brand logos with brand color
//   fluent-emoji  @iconify-json/fluent-emoji-flat  MIT      colored everyday objects and symbols
//
// Output per collection, committed so normal builds need neither this script
// nor the network:
//   assets/icons/<id>.tsv          name, tags, viewBox, default color, SVG body (tab separated)
//   assets/icons/<id>.LICENSE      upstream license text
//   assets/icons/<id>.SOURCE.json  provenance: package, version, counts, skipped icons, content hash
//
// Icons that the application's SVG checks would refuse (scripts, embedded
// images, filters, text, links, entities) or that are very large are skipped
// and listed in the provenance file. `cargo test` verifies every kept icon.

import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const OUTPUT_DIRECTORY = join("assets", "icons");
const MAX_BODY_BYTES = 96 * 1024;
const NAME_PATTERN = /^[a-z0-9][a-z0-9_-]{0,63}$/;
const REFUSED_CONTENT =
  /<(script|foreignObject|image|filter|feImage|animate\w*|set|text|switch|iframe|object|embed|audio|video|canvas)\b|<a[\s>]|<!ENTITY|<!DOCTYPE|\bon\w+\s*=|javascript:|@import|data:/i;
/** Attributes of the root <svg> that describe the document, not the drawing. */
const ROOT_ONLY_ATTRIBUTE = /^(xmlns(:\w+)?|viewBox|width|height|version|id|x|y|xml:space|enable-background|role|class|preserveAspectRatio|baseProfile|data-.*|aria-.*)$/;

// Brand filter for Lucide, which is a general-purpose set (DESIGN.md).
// Brand logos are bundled deliberately through devicon and simple-icons instead.
const LUCIDE_BRAND_ICONS = new Set([
  "apple", "chrome", "chromium", "codepen", "codesandbox", "dribbble", "facebook", "figma", "firefox",
  "framer", "github", "gitlab", "instagram", "linkedin", "pocket", "rail-symbol", "slack", "trello",
  "twitch", "twitter", "youtube",
]);

const EMOJI_CATEGORIES = ["Objects", "Activities", "Travel & Places", "Symbols", "Animals & Nature", "Food & Drink"];

const MIT_BODY = `Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.`;

function readJson(...segments) {
  return JSON.parse(readFileSync(join(...segments), "utf8"));
}

function packageDirectory(name) {
  return join("node_modules", ...name.split("/"));
}

/** Collapses whitespace so a body fits on one catalog line. */
function oneLine(text) {
  return text.replace(/<!--[\s\S]*?-->/g, "").replace(/\s+/g, " ").replace(/> </g, "><").trim();
}

function cleanTags(tags) {
  const unique = new Set();
  for (const tag of tags) {
    const cleaned = String(tag ?? "").toLowerCase().replace(/[\t\n\r,]+/g, " ").trim();
    if (cleaned.length > 0) {
      unique.add(cleaned);
    }
  }
  return [...unique].join(",");
}

/**
 * Splits a standalone SVG file into its viewBox and inner markup. Drawing
 * attributes on the root element (fill, stroke, ...) are moved onto a group
 * so the body renders the same inside FolderHue's own root element.
 */
function splitSvg(svg) {
  const match = /<svg\b([^>]*)>([\s\S]*)<\/svg>/i.exec(svg);
  if (match === null) {
    return null;
  }
  const attributes = [...match[1].matchAll(/([\w:.-]+)\s*=\s*("[^"]*"|'[^']*')/g)].map((found) => ({
    name: found[1],
    value: found[2].slice(1, -1),
  }));
  const attribute = (name) => attributes.find((entry) => entry.name === name)?.value;
  let viewBox = attribute("viewBox");
  if (viewBox === undefined) {
    const width = Number.parseFloat(attribute("width") ?? "");
    const height = Number.parseFloat(attribute("height") ?? "");
    if (!(width > 0 && height > 0)) {
      return null;
    }
    viewBox = `0 0 ${width} ${height}`;
  }
  viewBox = viewBox.trim().split(/[\s,]+/).join(" ");
  if (!/^-?[\d.]+ -?[\d.]+ [\d.]+ [\d.]+$/.test(viewBox)) {
    return null;
  }
  const drawing = attributes.filter((entry) => !ROOT_ONLY_ATTRIBUTE.test(entry.name));
  let body = oneLine(match[2]);
  if (drawing.length > 0) {
    const group = drawing.map((entry) => `${entry.name}="${entry.value.replace(/"/g, "&quot;")}"`).join(" ");
    body = `<g ${group}>${body}</g>`;
  }
  return { viewBox, body };
}

/** Returns a reason to skip an icon, or null when it can be bundled. */
function refusal(name, body) {
  if (!NAME_PATTERN.test(name)) {
    return "name";
  }
  if (body.length === 0 || body.length > MAX_BODY_BYTES) {
    return "size";
  }
  if (REFUSED_CONTENT.test(body) || /[\t\n\r]/.test(body)) {
    return "content";
  }
  return null;
}

function lucide() {
  const directory = packageDirectory("lucide-static");
  const tags = readJson(directory, "tags.json");
  const icons = [];
  for (const fileName of readdirSync(join(directory, "icons")).sort()) {
    if (!fileName.endsWith(".svg")) {
      continue;
    }
    const name = fileName.slice(0, -".svg".length);
    const match = /<svg\b[^>]*>([\s\S]*)<\/svg>/.exec(readFileSync(join(directory, "icons", fileName), "utf8"));
    icons.push({
      name,
      skip: LUCIDE_BRAND_ICONS.has(name) ? "brand" : null,
      tags: tags[name] ?? [],
      viewBox: "0 0 24 24",
      color: "",
      body: match === null ? "" : oneLine(match[1]),
    });
  }
  return {
    id: "lucide",
    title: "Lucide",
    packageName: "lucide-static",
    upstream: "https://github.com/lucide-icons/lucide",
    license: readFileSync(join(directory, "LICENSE"), "utf8"),
    modifications: "SVG wrapper removed and whitespace collapsed; artwork unchanged.",
    icons,
  };
}

function devicon() {
  const directory = packageDirectory("devicon");
  const icons = [];
  for (const entry of readJson(directory, "devicon.json")) {
    const versions = entry.versions?.svg ?? [];
    const version =
      ["original", "plain", "line"].find((candidate) => versions.includes(candidate)) ?? versions[0];
    const file = join(directory, "icons", entry.name, `${entry.name}-${version}.svg`);
    const parts = version !== undefined && existsSync(file) ? splitSvg(readFileSync(file, "utf8")) : null;
    const aliases = (entry.aliases ?? []).flatMap((alias) => [alias.base, alias.alias]);
    icons.push({
      name: entry.name,
      skip: parts === null ? "structure" : null,
      tags: [...(entry.tags ?? []), ...(entry.altnames ?? []), ...aliases, "logo"],
      viewBox: parts?.viewBox ?? "",
      color: /^#[0-9a-f]{6}$/i.test(entry.color ?? "") ? entry.color.toLowerCase() : "",
      body: parts?.body ?? "",
    });
  }
  return {
    id: "devicon",
    title: "Devicon",
    packageName: "devicon",
    upstream: "https://github.com/devicons/devicon",
    license: readFileSync(join(directory, "LICENSE"), "utf8"),
    modifications:
      "One colored variant per logo (original, else plain, else line); SVG wrapper removed, root drawing attributes moved to a group, whitespace collapsed; artwork unchanged.",
    icons,
  };
}

async function simpleIcons() {
  const directory = packageDirectory("simple-icons");
  const { titleToSlug } = await import("simple-icons/sdk");
  const data = readJson(directory, "data", "simple-icons.json");
  const icons = [];
  for (const entry of Array.isArray(data) ? data : data.icons) {
    const name = entry.slug ?? titleToSlug(entry.title);
    const file = join(directory, "icons", `${name}.svg`);
    const path = existsSync(file) ? /<path\b[^>]*\/>/.exec(readFileSync(file, "utf8")) : null;
    const aliases = [
      ...(entry.aliases?.aka ?? []),
      ...(entry.aliases?.old ?? []),
      ...(entry.aliases?.dup ?? []).map((duplicate) => duplicate.title),
    ];
    icons.push({
      name,
      skip: path === null ? "structure" : null,
      tags: [entry.title, ...aliases, "brand", "logo"],
      viewBox: "0 0 24 24",
      color: `#${String(entry.hex).toLowerCase()}`,
      body: path === null ? "" : oneLine(path[0]),
    });
  }
  return {
    id: "simple-icons",
    title: "Simple Icons",
    packageName: "simple-icons",
    upstream: "https://github.com/simple-icons/simple-icons",
    license: `${readFileSync(join(directory, "LICENSE.md"), "utf8")}\n\n${readFileSync(join(directory, "DISCLAIMER.md"), "utf8")}`,
    modifications: "Path element extracted from each SVG; artwork unchanged. Brand colors taken from the package data.",
    icons,
  };
}

function fluentEmoji() {
  const directory = packageDirectory("@iconify-json/fluent-emoji-flat");
  const data = readJson(directory, "icons.json");
  const info = readJson(directory, "info.json");
  const categories = readJson(directory, "metadata.json").categories ?? {};
  const icons = [];
  for (const category of EMOJI_CATEGORIES) {
    for (const name of categories[category] ?? []) {
      const icon = data.icons[name];
      if (icon === undefined) {
        continue;
      }
      icons.push({
        name,
        skip: null,
        tags: [...name.split("-"), category, "emoji"],
        viewBox: `0 0 ${icon.width ?? data.width ?? 32} ${icon.height ?? data.height ?? 32}`,
        color: "",
        body: oneLine(icon.body),
      });
    }
  }
  return {
    id: "fluent-emoji",
    title: "Fluent Emoji",
    packageName: "@iconify-json/fluent-emoji-flat",
    upstream: info.author.url,
    // The Iconify package carries the license identifier but not the text.
    // Upstream's LICENSE is the standard MIT text with this copyright line.
    license: `MIT License\n\nCopyright (c) Microsoft Corporation.\n\n${MIT_BODY}\n\nSource: ${info.license.url}\n`,
    modifications: `Flat style only; categories ${EMOJI_CATEGORIES.join(", ")}; taken from the Iconify packaging of the upstream artwork; artwork unchanged.`,
    icons,
  };
}

mkdirSync(OUTPUT_DIRECTORY, { recursive: true });
let totalBytes = 0;
for (const collection of [lucide(), devicon(), await simpleIcons(), fluentEmoji()]) {
  const manifest = readJson(packageDirectory(collection.packageName), "package.json");
  const lines = [];
  const skipped = {};
  const seen = new Set();
  for (const icon of collection.icons.sort((left, right) => (left.name < right.name ? -1 : left.name > right.name ? 1 : 0))) {
    const reason = icon.skip ?? (seen.has(icon.name) ? "duplicate" : refusal(icon.name, icon.body));
    if (reason !== null) {
      (skipped[reason] ??= []).push(icon.name);
      continue;
    }
    seen.add(icon.name);
    lines.push([icon.name, cleanTags(icon.tags), icon.viewBox, icon.color, icon.body].join("\t"));
  }
  const catalog = `${lines.join("\n")}\n`;
  totalBytes += catalog.length;
  writeFileSync(join(OUTPUT_DIRECTORY, `${collection.id}.tsv`), catalog, "utf8");
  writeFileSync(join(OUTPUT_DIRECTORY, `${collection.id}.LICENSE`), collection.license, "utf8");
  writeFileSync(
    join(OUTPUT_DIRECTORY, `${collection.id}.SOURCE.json`),
    `${JSON.stringify(
      {
        collection: collection.id,
        title: collection.title,
        package: collection.packageName,
        version: manifest.version,
        registry: "https://registry.npmjs.org/",
        upstream: collection.upstream,
        license: manifest.license,
        icons: lines.length,
        skipped,
        catalogSha256: createHash("sha256").update(catalog).digest("hex"),
        modifications: collection.modifications,
      },
      null,
      2,
    )}\n`,
    "utf8",
  );
  const skippedCount = Object.values(skipped).reduce((sum, names) => sum + names.length, 0);
  console.log(
    `${collection.id} ${manifest.version} (${manifest.license}): ${lines.length} icons, ${skippedCount} skipped, ${catalog.length} bytes`,
  );
}
console.log(`total ${totalBytes} bytes`);
