# gtmd repository split migration

Status: **executed (brute-force split, no history preserved).**

- New repo created and pushed: https://github.com/craftty-org/gtmd (from local `gtmd/` contents)
- `gtmd/` removed from this `gtm` repo.
- This repo was decoupled to be gtm-only (workspace/build/install/packaging/docs).

## What was done in this repo (gtm side)

- Removed `gtmd` from the Cargo workspace (`Cargo.toml`).
- Made build/install tooling gtm-only: `Makefile`, `scripts/build/completions.sh`,
  `scripts/build/manpages.sh`, `scripts/build/publish.sh`,
  `scripts/build/check-versions.sh`, `install.sh`.
- Removed gtmd assets from gtm packaging metadata:
  - `gtm/Cargo.toml` `[package.metadata.deb]` (no gtmd binary/service/man/completions)
  - `dist/rpm/gtm.spec` (no gtmd files / gtmd.service systemd hooks)
  - root `gtm.spec` (COPR) builds/ships only `gtm`
  - `dist/arch/PKGBUILD` builds/installs only `gtm`
- Removed gtmd-owned files from gtm locations (copies placed under `gtmd/`):
  - `docs/man/gtmd.1.md`, `docs/man/gtmd-ipc.1.md` -> `gtmd/docs/man/`
  - `dist/gtmd.service` -> `gtmd/dist/gtmd.service`
  - `dist/rpm/gtmd.spec` -> `gtmd/dist/rpm/gtmd.spec`
- Prepared `gtmd/` to be standalone:
  - `gtmd/Cargo.toml` converted from workspace-inherited/path dep to a standalone
    package depending on `gtm = "0.3.0"` (crates.io). Local co-dev via
    `[patch.crates-io]`.
  - Added `gtmd/.gitignore`, `gtmd/Makefile`, `gtmd/scripts/build/{manpages,completions}.sh`.
- Updated README manpage section to point to the future gtmd repo.

## What you still need to do

### 1) Create the gtmd repository (DONE)

- Created: https://github.com/craftty-org/gtmd
- Pushed initial standalone contents (no history preserved, brute-force copy).
- `gtmd/` removed from this gtm repo.

### 2) Lock the split decisions

- **Distribution model**: separate releases/artifacts per repo (recommended) vs a
  coordinated "bundle both" release. This decision drives install/packaging/CI.
- **Ownership** (recommended):
  - `gtm` repo: `gtm` binary, gtm manpage/completions, desktop/icon, gtm package.
  - `gtmd` repo: `gtmd` binary, gtmd/gtmd-ipc manpages/completions, `gtmd.service`,
    gtmd package.
- **Versioning**: independent semver for `gtmd`, with an explicit supported
  `gtm` library version range. Bump gtmd's `gtm` dependency whenever
  `gtm::shared` / audio / mpris API changes.
- **Protocol compatibility**: document the supported gtm<->gtmd version pair
  (IPC wire types live in `gtm::shared::ipc`).

### 3) gtmd repo: finish standalone setup

- Confirm package metadata (`repository`, homepage, authors/maintainers).
- Add/confirm `LICENSE`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md` (copy/adapt
  from gtm as appropriate).
- Add CI/release workflows (see below).
- Add packaging files as needed (deb/rpm/arch/copr/termux) owned by gtmd:
  - `dist/gtmd.service` (already copied)
  - `dist/rpm/gtmd.spec` (already copied; adapt to standalone repo layout)
  - Arch PKGBUILD / COPR spec / termux packaging (split out from gtm)
- Add a publish script (single-crate) with crates.io index-propagation retry
  (same pattern as the old `scripts/build/publish.sh`).
- Add a version/check script that verifies `gtmd`'s `gtm` dependency is released
  and compatible before tagging/publishing.
- Decide whether gtmd should ship its own install script.

### 4) gtm repo: remaining cleanup

- Update `README.md` product copy/branding to reflect the split (currently still
  describes the combined gtm+gtmd product). Keep a clear "requires gtmd" section.
- Update `docs/dependencies.md` if it should be gtm-only.
- Revisit `install.sh`: currently gtm-only. Decide whether it should also
  install/point to gtmd, or remain gtm-only with a clear handoff.
- Revisit `dist/rpm/gtm.spec` description/metadata (now gtm-only).
- Consider whether `gtm` package should `Recommend`/`Suggest` `gtmd` (distro-specific).
- Clean up any stale comments mentioning gtmd-in-workspace.

### 5) Workflows (local dispatch files)

Current workflows only dispatch to `craftty-org/automata`:

- `.github/workflows/dispatch-ci.yml`      -> sends `gtm-ci`
- `.github/workflows/dispatch-release.yml` -> sends `gtm-release`
- `.github/workflows/dispatch-clippy-fix.yml`, `dispatch-contributors.yml`,
  `dispatch-what-changed.yml` -> review/keep as-is.

For gtmd repo, add equivalent dispatch workflows with distinct event types, e.g.:

- `gtmd-ci`
- `gtmd-release`

(Or use native GitHub Actions in gtmd repo; be consistent.)

### 6) automata (external, main work)

The real CI/release logic lives in `craftty-org/automata` (not this repo).
Create/split pipelines:

- **gtm pipeline** (existing, adjust): build/test/package/publish only `gtm`.
  Remove gtmd build/test, gtmd assets from archives, gtmd systemd/man/completions.
- **gtmd pipeline** (new): checkout `craftty-org/gtmd`, build/test with features
  `mpris,youtube,pulseaudio` (and the no-default-features/termux matrix as
  needed), generate man/completions, package, publish to crates.io, create GitHub
  releases.
- Update artifact naming/layout to match each repo's installer expectations.
- Ensure secrets/tokens allow automata to dispatch/build both repos.
- Keep nightly/stable tag rules clear per repo (`v*` is fine if repos differ).

### 7) Packaging / distribution to split

| Artifact | gtm repo | gtmd repo | Notes |
|---|---:|---:|---|
| crates.io | `gtm` | `gtmd` | gtmd depends on gtm version; publish gtm first on protocol bumps |
| GitHub releases | gtm archives | gtmd archives | define asset names per installer |
| install script | gtm-only (done) | gtmd own or combined UX | `gtmd.dev` hosting must be updated |
| Debian (`cargo-deb`) | gtm-only (done) | gtmd package | gtm may Recommend/Suggest gtmd |
| RPM | gtm-only spec (done) | `gtmd.spec` copied | split systemd ownership (gtmd) |
| Arch/AUR (`gtm-player*`) | gtm-only (done) | new `gtmd`/`gtmd-bin` pkgs | decide naming/depends |
| COPR (`.copr/Makefile`, root spec) | gtm-only (done) | gtmd COPR project/spec | separate SRPM/source |
| Termux | gtm-only build target (done) | gtmd termux build/pkg | separate deb/arch as needed |
| systemd user unit | none | `dist/gtmd.service` | owned by gtmd |
| manpages | `gtm.1` | `gtmd.1`, `gtmd-ipc.1` | split done |
| shell completions | `gtm` | `gtmd` | split done |

### 8) gtmd.dev / docs / web

- Update the site/install endpoint (`https://gtmd.dev/install.sh`) to serve the
  correct installer(s) for the new release layout.
- Update docs links that assume one repo / one release artifact set.
- Update README badges/links (AUR/COPR instructions currently install combined gtm).

### 9) Verification checklist

- [ ] `gtm` repo: `cargo test -p gtm --features gtm/mpris` passes.
- [ ] `gtm` repo: `cargo publish --dry-run -p gtm` passes.
- [ ] `gtmd` repo: `cargo test --features mpris,youtube` passes (with released `gtm`).
- [ ] `gtmd` repo: `cargo publish --dry-run -p gtmd` passes.
- [ ] `gtm --completions bash` / manpage generation works.
- [ ] `gtmd --completions bash` / manpage generation works.
- [ ] Fresh install: gtm installs/runs; gtmd installs/runs; gtm connects to gtmd over IPC.
- [ ] systemd user service starts gtmd (`gtmd` package owns the unit).
- [ ] Packaging smoke tests (deb/rpm/arch/copr/termux) per repo.
- [ ] Nightly + stable release flows work in automata for both repos.

## Estimated time

| Phase | Estimate | Notes |
|---|---:|---|
| Repo extraction + bootstrap (history-preserving) | 2-4 h | filter-repo, new repo scaffolding, licenses/metadata |
| Finish code/build decoupling in both repos | 2-4 h | gtm side mostly done; gtmd standalone build/publish scripts remain |
| Packaging/install split (deb/rpm/arch/copr/termux/install.sh) | 5-9 h | highest variance; multiple formats and hosting |
| automata CI/release pipeline split + validation | 4-8 h | external repo; main unknown/risk |
| Docs/site (gtmd.dev) + release UX | 2-4 h | install endpoints, README, package instructions |
| Verification / dry-run publish / end-to-end smoke | 3-5 h | feature matrix + package + IPC compat |
| **Total** | **18-34 h (~2.5-4.5 working days)** | **+0.5-1.5 days** if automata is complex or all distro packages must be green on first release |

**Main risks:** automata pipeline changes (opaque here), coordinated version bumps
when `gtm::shared`/audio/mpris API changes, and keeping install/package UX coherent
across two release streams.
