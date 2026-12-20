# Contributing

Thanks for considering contributing to `gtm`, this is a friendly, hobby
project: feedback, bug reports are welcome. Currently the project is still new so PRs are restricted for now, these will be unlocked after the first major (`v1`).

## Build from source

Prerequisites:

- **Rust 1.81+**: install via [rustup](https://rustup.rs)
- **ALSA development headers**: `libasound2-dev` on Debian/Ubuntu
  (`brew install alsa-lib` on macOS, optional for Linux-only backends)
- D-Bus development library (for the optional MPRIS feature:)

```bash
cargo build --release -p gtm --features mpris
```

`gtmd` (the daemon) lives in its own repository:
https://github.com/craftty-org/gtmd

### Termux (native build on-device)

```bash
pkg install rust clang pkg-config pulseaudio make
# optional: termux-setup-storage for /sdcard/Music access

cargo build --release -p gtm --features pulseaudio
```

Cross-compiling from Linux uses `cargo-ndk` (see `make termux`):

```bash
cargo install cargo-ndk
# NDK r27b via nttld/setup-ndk@v1 or $ANDROID_NDK_HOME
make termux
make termux-elf
```

### Release Profile

```toml
[profile.release]
lto = "thin"
strip = "symbols"
```

## Testing

```bash
# Run all tests
cargo test

# Run tests for a specific module's integration tests (single crate)
cargo test -p gtm

# Run inline tests only (no integration tests)
cargo test --lib -p gtm
```

## Linting & Formatting

```bash
# Clippy lints
cargo clippy

# Format check
cargo fmt --check

# Auto-format
cargo fmt
```

## Project Structure

This repo is the `gtm` client (TUI/CLI). The daemon lives in
[gtmd](https://github.com/craftty-org/gtmd); shared types come from
[gtm-core](https://github.com/craftty-org/gtm-core).

```
gtm/
├── gtm/                    Client crate (gtm binary)
│   ├── Cargo.toml
│   ├── build.rs
│   ├── src/
│   │   ├── lib.rs          Module declarations, gtm-core re-exports
│   │   ├── main.rs         CLI/TUI entry point
│   │   ├── cli.rs          CLI command definitions (clap)
│   │   ├── app/            App state, key handling, IPC event loop
│   │   ├── ui/             TUI rendering (chrome, pickers, widgets)
│   │   ├── providers/      Provider TUI/app glue (re-exports gtm-core types)
│   │   ├── keymap.rs       Context-aware keybinding dispatch
│   │   ├── theme.rs        Themes
│   │   ├── footer.rs       Footer bar
│   │   ├── picker.rs       Picker overlay manager
│   │   ├── progress.rs     Progress bar
│   │   ├── visualizer.rs   Audio visualizer
│   │   ├── glyphs.rs       Icon font selection
│   │   ├── reactive.rs     Reactive theming
│   │   ├── resume.rs       Resume snapshot
│   │   └── oauth.rs        OAuth flow helpers
│   └── tests/              Integration tests
├── docs/man/               Manpage source (gtm.1)
├── scripts/build/          Build scripts
├── dist/                   Packaging files
├── assets/                 Fonts and artwork
├── Makefile                Build targets
└── Cargo.toml              Workspace root (member: gtm)
```

## Key Source Files

| File | Purpose |
| --- | --- |
| `gtm/src/app/mod.rs` | App state, IPC dispatch, preferences |
| `gtm/src/app/keys.rs` | Key handler |
| `gtm/src/app/run.rs` | Event loop, IPC drain |
| `gtm/src/ui/chrome.rs` | TUI layout and rendering |
| `gtm/src/cli.rs` | CLI subcommands |
| `gtm/src/keymap.rs` | Keybinding dispatch |
| `gtm/src/theme.rs` | Themes |
| `gtm/src/footer.rs` | Footer bar |
| `gtm/src/providers/` | Provider TUI/app glue |

## Manpage generation

```bash
make man
```

## Release artifacts

Each gtm release ships a `.tar.gz` per platform with the `gtm` binary, manpage,
completions, desktop entry, icon, and install scripts. The install script also
fetches the matching `gtmd` daemon from the gtmd release.

## Crate layout

`gtm` is the client crate. Shared types/audio/MPRIS/IPC live in
[`gtm-core`](https://github.com/craftty-org/gtm-core); the daemon lives in
[`gtmd`](https://github.com/craftty-org/gtmd).

| Module | Description |
| --- | --- |
| `gtm::app` | TUI/CLI app state and event loop |
| `gtm::ui` | TUI rendering |
| `gtm::providers` | Provider TUI/app glue (re-exports `gtm_core::providers`) |
| `gtm::cli` | CLI subcommands |
| `gtm_core::shared` | IPC, state, client, paths (via `gtm-core`) |

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

> [!note]
>
> Use [conventional commits](https://www.conventionalcommits.org/) with an emoji per type:
>
> | Type | Emoji | Example |
> |------|-------|---------|
> | feat | ✨ | `feat: ✨ add titles-only track rows in the library` |
> | fix | 🐛 | `fix: 🐛 don't cut the track tail during crossfade` |
> | docs | 📝 | `docs: 📝 document install-from-source in the README` |
> | chore | 🔧 | `chore: 🔧 update dependencies` |
> | refactor | ♻️ | `refactor: ♻️ simplify queue handling` |
> | perf | ⚡ | `perf: ⚡ reduce cover cache lookups` |
> | test | ✅ | `test: ✅ add radio tracklist coverage` |
> | ci | 👷 | `ci: 👷 update release workflow` |
> | build | 📦 | `build: 📦 update packaging metadata` |
> | style | 🎨 | `style: 🎨 format ui modules` |
