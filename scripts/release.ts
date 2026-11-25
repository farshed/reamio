import { $ } from "bun";
import { join, resolve } from "node:path";

const usage = "usage: bun run release <version> [--no-push]";
const [version, flag] = process.argv.slice(2);
if (!version) fail(usage);
if (flag && flag !== "--no-push") fail(`unknown argument: ${flag}\n${usage}`);
const push = flag !== "--no-push";

const root = resolve(import.meta.dir, "..");
const tauriConfig = join(root, "src-tauri", "tauri.conf.json");
const cargoManifest = join(root, "src-tauri", "Cargo.toml");
const tag = `v${version}`;
$.cwd(root);

function fail(message: string): never {
  console.error(`error: ${message}`);
  process.exit(1);
}

function compareVersions(a: string, b: string) {
  const [x, y] = [a, b].map((v) => v.split(".").map(Number));
  for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] - y[i];
  return 0;
}

if (!/^\d+\.\d+\.\d+$/.test(version)) fail(`version must look like 1.2.3, got '${version}'`);

const branch = (await $`git branch --show-current`.text()).trim();
if (branch !== "main") fail(`releases are cut from main, current branch is ${branch}`);
if ((await $`git status --porcelain`.text()).trim()) fail("working tree is not clean; commit or stash your changes first");

await $`git fetch --quiet --tags origin`;
if ((await $`git rev-parse HEAD`.text()) !== (await $`git rev-parse origin/main`.text())) {
  fail("main is not in sync with origin/main; pull or push first");
}

const tags = (await $`git tag --list ${"v*"}`.text()).split("\n").filter((t) => /^v\d+\.\d+\.\d+$/.test(t));
if (tags.includes(tag)) fail(`tag ${tag} already exists`);
const latest = tags.map((t) => t.slice(1)).sort(compareVersions).at(-1);
if (latest && compareVersions(version, latest) <= 0) fail(`version ${version} is not newer than the last release ${latest}`);

const config = await Bun.file(tauriConfig).text();
await Bun.write(tauriConfig, config.replace(/("version":\s*")[^"]*"/, `$1${version}"`));
const manifest = await Bun.file(cargoManifest).text();
await Bun.write(cargoManifest, manifest.replace(/^version = "[^"]*"/m, `version = "${version}"`));
await $`cargo update --quiet --offline --workspace`.cwd(join(root, "src-tauri"));

await $`git add ${tauriConfig} ${cargoManifest} src-tauri/Cargo.lock`;
await $`git commit --quiet -m ${`Bump to ${version}`}`;
await $`git tag ${tag}`;
console.log(`Committed ${(await $`git rev-parse --short HEAD`.text()).trim()} and tagged ${tag}.`);

if (!push) {
  console.log(`Not pushing. When ready: git push origin main && git push origin ${tag}`);
  process.exit(0);
}

await $`git push --quiet origin main`;
await $`git push --quiet origin ${tag}`;
const repo = (await $`git remote get-url origin`.text()).trim().replace(/^git@github\.com:|^https:\/\/github\.com\//, "").replace(/\.git$/, "");
console.log(`Pushed. Watch the release at https://github.com/${repo}/actions/workflows/release.yml`);
