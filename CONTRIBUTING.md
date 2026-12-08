# Contributing

Help from people and AI agents is welcome. Read [TECHNICAL.md](TECHNICAL.md) first: it holds
the current state of knowledge, and its [open questions](TECHNICAL.md#open-questions) are the
to-do list.

## Most useful right now

- **Windows test reports.** For each one, please include:
  - your GPU;
  - your refresh rate;
  - the output of `SegaRallyRevo-StutterFix-vX.Y.Z.exe --hash`;
  - whether races look smooth;
  - whether the first race after loading behaves differently from a restarted one.
- **Unknown executables.** Open an issue with the hash and the output of
  `python3 tools/srpatch.py --analyze "SEGA Rally.exe"`.
- **100 % speed / high refresh rate** ideas (see TECHNICAL.md §open questions).

## Ground rules

- **Never commit game files** (`*.exe`, `*.dll`, game data). Hashes are fine.
- **Label claims:**
  - **[measured]** needs a log in `data/` or a reproducible command;
  - **[read]** means it comes from the disassembly only;
  - **[hypothesis]** is anything else.
- **Keep the Rust patcher and `tools/srpatch.py` in sync.** They must produce byte-identical
  output. `cargo test` (in `patcher/`) checks the cave template against a build tested in game.
- **Everything in English.** License: GPL-3.0-or-later.

## Building the patcher

```bash
cd patcher
cargo test
cargo build --release      # target/release/srr-stutter-fix(.exe)
```

Releases are built by GitHub Actions when a `v*` tag is pushed
([`.github/workflows/release.yml`](.github/workflows/release.yml)).

## Making a release (maintainers)

1. Bump `version` in `patcher/Cargo.toml`.
2. Update the versioned download links in `README.md` (every file name carries its version,
   e.g. `SegaRallyRevo-StutterFix-v1.2.0.exe`).
3. Commit, then tag `vX.Y.Z` (must equal the Cargo version) and push the tag. GitHub Actions
   builds, tests and publishes the release with `SHA256SUMS-vX.Y.Z.txt`.
