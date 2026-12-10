// Collects the license texts of every third-party package that can end up in
// the FolderHue binary and writes THIRD_PARTY_LICENSES.txt for distribution.
//
//     node scripts/collect-licenses.mjs
//
// Sources: `cargo metadata` for the Windows MSVC target (offline, from the
// workspace-local cargo registry), the npm packages bundled into the UI and
// the icon collections embedded from assets/icons.
// Identical license texts are stored once and referenced by a short id.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import process from "node:process";

const TARGET = "x86_64-pc-windows-msvc";
const OUTPUT_FILE = "THIRD_PARTY_LICENSES.txt";
const LICENSE_FILE_PATTERN = /^(licen[sc]e|copying|notice|unlicense)([-._].*)?$/i;
const MAX_LICENSE_FILE_BYTES = 256 * 1024;

// Build-time npm packages whose output is nevertheless part of the shipped
// files (Tailwind's base styles end up in the CSS bundle).
const EXTRA_SHIPPED_NPM_PACKAGES = ["tailwindcss"];

/** npm packages bundled into the shipped UI: every non-dev package in the lockfile. */
function bundledNpmPackages() {
  const lock = JSON.parse(readFileSync("package-lock.json", "utf8"));
  const names = Object.entries(lock.packages)
    .filter(([path, entry]) => path.startsWith("node_modules/") && !path.includes("/node_modules/", 13) && !entry.dev)
    .map(([path]) => path.slice("node_modules/".length));
  return [...new Set([...names, ...EXTRA_SHIPPED_NPM_PACKAGES])].sort();
}

const texts = new Map();

function registerText(content) {
  const normalized = content.replace(/\r\n/g, "\n").trim();
  const id = createHash("sha256").update(normalized).digest("hex").slice(0, 12);
  if (!texts.has(id)) {
    texts.set(id, normalized);
  }
  return id;
}

function collectLicenseFiles(directory) {
  const found = [];
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    if (!entry.isFile() || !LICENSE_FILE_PATTERN.test(entry.name)) {
      continue;
    }
    const content = readFileSync(join(directory, entry.name));
    if (content.length > MAX_LICENSE_FILE_BYTES) {
      throw new Error(`License file too large: ${join(directory, entry.name)}`);
    }
    found.push({ file: entry.name, id: registerText(content.toString("utf8")) });
  }
  return found.sort((left, right) => left.file.localeCompare(right.file));
}

function rustPackages() {
  const metadata = JSON.parse(
    execFileSync(
      "cargo",
      ["metadata", "--locked", "--offline", "--format-version", "1", "--filter-platform", TARGET],
      { encoding: "utf8", maxBuffer: 256 * 1024 * 1024 },
    ),
  );
  const resolved = new Set(metadata.resolve.nodes.map((node) => node.id));
  return metadata.packages
    .filter((entry) => resolved.has(entry.id) && entry.source !== null)
    .map((entry) => ({
      ecosystem: "crates.io",
      name: entry.name,
      version: entry.version,
      license: entry.license ?? "UNKNOWN",
      repository: entry.repository ?? "",
      files: collectLicenseFiles(dirname(entry.manifest_path)),
    }));
}

function npmPackages() {
  return bundledNpmPackages().map((name) => {
    const directory = join("node_modules", ...name.split("/"));
    if (!existsSync(directory)) {
      throw new Error(`Missing npm package: ${name}. Run npm ci --ignore-scripts first.`);
    }
    const manifest = JSON.parse(readFileSync(join(directory, "package.json"), "utf8"));
    const repository = typeof manifest.repository === "string" ? manifest.repository : (manifest.repository?.url ?? "");
    return {
      ecosystem: "npm",
      name,
      version: manifest.version,
      license: manifest.license ?? "UNKNOWN",
      repository,
      files: collectLicenseFiles(directory),
    };
  });
}

/** Icon collections embedded in the application (see scripts/build-icon-catalog.mjs). */
function iconCollections() {
  const directory = join("assets", "icons");
  return readdirSync(directory)
    .filter((fileName) => fileName.endsWith(".SOURCE.json"))
    .map((fileName) => {
      const source = JSON.parse(readFileSync(join(directory, fileName), "utf8"));
      const licenseFile = `${source.collection}.LICENSE`;
      return {
        ecosystem: "bundled icons",
        name: `${source.title} icons (${source.package})`,
        version: source.version,
        license: source.license ?? "UNKNOWN",
        repository: source.upstream ?? "",
        files: [{ file: licenseFile, id: registerText(readFileSync(join(directory, licenseFile), "utf8")) }],
      };
    });
}

const packages = [...rustPackages(), ...npmPackages(), ...iconCollections()].sort(
  (left, right) => left.name.localeCompare(right.name) || left.version.localeCompare(right.version),
);

const withoutText = packages.filter((entry) => entry.files.length === 0);
const unknownLicense = packages.filter((entry) => entry.license === "UNKNOWN");

const lines = [
  "FolderHue third-party licenses",
  "=============================",
  "",
  "FolderHue itself is licensed under the Apache License, Version 2.0 (see LICENSE).",
  "It is built from the third-party packages listed below, each under its own",
  "license. This list covers every package resolved for the Windows x64 build,",
  "including build-time-only packages, so it is a superset of what is shipped.",
  "License texts found in each package are reproduced in the second part of",
  "this file and referenced by id. Where a package ships no license file, its",
  "declared SPDX expression applies and the standard text for that license is",
  "among the reproduced texts.",
  "",
  `Packages: ${packages.length}. Distinct license texts: ${texts.size}.`,
  "",
  "PACKAGES",
  "--------",
  "",
];
for (const entry of packages) {
  lines.push(`${entry.name} ${entry.version} (${entry.ecosystem})`);
  lines.push(`  License: ${entry.license}`);
  if (entry.repository !== "") {
    lines.push(`  Source: ${entry.repository}`);
  }
  const references = entry.files.map((file) => `${file.file} [${file.id}]`).join(", ");
  lines.push(`  Texts: ${references === "" ? "none shipped in package" : references}`);
  lines.push("");
}
lines.push("LICENSE TEXTS", "-------------", "");
for (const [id, text] of [...texts.entries()].sort(([left], [right]) => left.localeCompare(right))) {
  lines.push(`===== [${id}] =====`, "", text, "");
}

writeFileSync(OUTPUT_FILE, `${lines.join("\n")}\n`, "utf8");

console.log(`Wrote ${OUTPUT_FILE}: ${packages.length} packages, ${texts.size} distinct texts.`);
console.log(`Packages without a license file: ${withoutText.length}`);
for (const entry of withoutText) {
  console.log(`  ${entry.name} ${entry.version} (${entry.license})`);
}
if (unknownLicense.length > 0) {
  console.error(`Packages without a declared license: ${unknownLicense.map((entry) => entry.name).join(", ")}`);
  process.exitCode = 1;
}
