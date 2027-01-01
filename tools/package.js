// Makes a zip of a game, ready to be shared. Run it from anywhere: node tools/package.js snake

import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";

const ROOT = join(import.meta.dirname, "..");
const TARGET = "x86_64-pc-windows-msvc";

// These settings only concern the shared version: the usual builds keep their terminal.
const RUSTFLAGS = [
  // Include the Microsoft runtime, which some computers do not have.
  "-Ctarget-feature=+crt-static",
  // Do not open a terminal behind the game.
  "-Clink-arg=/SUBSYSTEM:WINDOWS",
  "-Clink-arg=/ENTRY:mainCRTStartup",
  // Do not mention where the debugging file is on this computer.
  "-Clink-arg=/PDBALTPATH:%_PDB%",
];

const game = process.argv[2];
try {
  if (!game || !existsSync(join(ROOT, "games", game, "Cargo.toml"))) {
    throw new Error(`usage: node tools/package.js <game>, among: ${readdirSync(join(ROOT, "games")).join(", ")}`);
  }
  console.log(`\nReady to share: ${makePackage(game)}`);
} catch (error) {
  console.error(`\nNo package was made: ${error.message}`);
  process.exitCode = 1;
}

function makePackage(game) {
  const program = build(game);
  checkNoPersonalPath(program);

  const output = join(ROOT, "target", "package");
  const folder = join(output, game);
  const licenses = join(folder, "licences");
  rmSync(folder, { recursive: true, force: true });
  mkdirSync(licenses, { recursive: true });

  cpSync(program, join(folder, `${game}.exe`));
  // The mark and the line endings let old versions of Notepad read the accents and the lines.
  const readme = readFileSync(join(ROOT, "games", game, "LISEZMOI.txt"), "utf8");
  writeFileSync(join(folder, "LISEZMOI.txt"), "\uFEFF" + readme.replace(/\r?\n/g, "\r\n"));
  writeFileSync(join(licenses, "LICENCES.txt"), "\uFEFF" + collectLicenses(game).replace(/\r?\n/g, "\r\n"));
  const sysroot = run("rustc", ["--print", "sysroot"]).trim();
  cpSync(join(sysroot, "share/doc/rust/COPYRIGHT-library.html"), join(licenses, "rust-standard-library.html"));

  const zip = join(output, `${game}.zip`);
  rmSync(zip, { force: true });
  // This tar comes with Windows, and can make zip files.
  // The files are not in a folder: Windows creates one, named after the zip, when extracting it.
  run(join(process.env.SystemRoot, "System32", "tar.exe"), ["-a", "-c", "-f", zip, "-C", folder, ...readdirSync(folder)]);
  return `${zip} (${(statSync(zip).size / 1e6).toFixed(1)} MB)`;
}

function build(game) {
  const env = {
    ...process.env,
    CARGO_ENCODED_RUSTFLAGS: RUSTFLAGS.join("\x1f"),
    // Do not keep the paths of the source files.
    CARGO_PROFILE_RELEASE_TRIM_PATHS: "all",
  };
  // With an explicit target, the settings do not apply to the programs used during the build.
  const options = ["build", "--release", "--locked", "--package", game, "--target", TARGET];
  execFileSync("cargo", options, { cwd: ROOT, env, stdio: "inherit" });
  return join(ROOT, "target", TARGET, "release", `${game}.exe`);
}

function checkNoPersonalPath(program) {
  const content = readFileSync(program);
  const home = homedir();
  for (const path of [home, home.replaceAll("\\", "/")]) {
    if (content.includes(path) || content.includes(Buffer.from(path, "utf16le"))) {
      throw new Error(`the program contains a personal path (${path})`);
    }
  }
}

/** Gathers the licenses of the project, its fonts and the libraries included in the program. */
function collectLicenses(game) {
  // Several libraries often share the same text: keep it once, with all their names.
  const namesByText = new Map();
  const add = (name, text) => {
    const key = text.replace(/\r\n/g, "\n").trim();
    namesByText.set(key, [...(namesByText.get(key) ?? []), name]);
  };

  add("Gleipnir", readFileSync(join(ROOT, "LICENSE"), "utf8"));
  const fonts = join(ROOT, "engine/assets/fonts");
  for (const font of readdirSync(fonts)) {
    add(`Font: ${font}`, readFileSync(join(fonts, font, "OFL.txt"), "utf8"));
  }

  const withoutText = [];
  let apache;
  for (const library of listLibraries(game)) {
    const name = `${library.name} ${library.version} (${library.license})`;
    const texts = readLicenses(dirname(library.manifest_path));
    texts.forEach((text) => add(name, text));
    apache ??= texts.find((text) => /Apache License\s+Version 2\.0/.test(text) && text.includes("END OF TERMS"));
    if (texts.length === 0) withoutText.push({ name, license: library.license ?? "" });
  }
  for (const { name, license } of withoutText) {
    if (!license.includes("Apache-2.0") || !apache) throw new Error(`the license of ${name} is missing`);
    add(name, apache);
  }

  const separator = "\n\n" + "=".repeat(80) + "\n\n";
  return [...namesByText].map(([text, names]) => `${names.join("\n")}\n\n${text}`).join(separator) + "\n";
}

function readLicenses(folder) {
  const files = readdirSync(folder, { withFileTypes: true });
  return files
    .filter((file) => file.isFile() && /^(licen[cs]e|copying|copyright|notice)/i.test(file.name))
    .map((file) => readFileSync(join(folder, file.name), "utf8"));
}

/** Lists the libraries a game depends on, directly or not, except those only used to build it. */
function listLibraries(game) {
  const options = ["metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET];
  const { packages, resolve } = JSON.parse(run("cargo", options));
  const packagesById = new Map(packages.map((found) => [found.id, found]));
  const nodesById = new Map(resolve.nodes.map((node) => [node.id, node]));

  const visited = new Set();
  const visit = (id) => {
    if (visited.has(id)) return;
    visited.add(id);
    for (const dependency of nodesById.get(id).deps) {
      if (dependency.dep_kinds.some(({ kind }) => kind === null)) visit(dependency.pkg);
    }
  };
  visit(packages.find(({ name, source }) => name === game && source === null).id);

  // The packages of the repository have no source.
  return [...visited].map((id) => packagesById.get(id)).filter(({ source }) => source !== null);
}

function run(command, options) {
  return execFileSync(command, options, { cwd: ROOT, encoding: "utf8", maxBuffer: 1e8 });
}
