# Contributing

FastGTrack is a local-first Rust/Slint Android gym tracker. Contributions should preserve that scope: fast logging, local storage, no required account, and no cloud sync.

## Development setup

```bash
cargo check
```

For Android builds, use the scripts in `scripts/` or `cargo apk` with the Android SDK/NDK installed.

## Pull request expectations

- Keep changes focused and explain the user-facing behavior.
- Do not add network services, analytics, telemetry, or cloud sync without a clear issue and explicit review.
- Do not commit local databases, exports, keystores, `.env` files, build outputs, or IDE folders.
- For UI changes, test at narrow Android widths and check text clipping, button overlap, and keyboard behavior.
- For import/export changes, include validation limits and failure behavior.

## Training plan JSON

The plan import format is documented in `docs/PLAN_JSON_FORMAT.md` and on the static docs site under `docs-site/`. Import is additive by default: imported plans are added without deleting workout history.

## Exercise and asset data

Do not add exercise datasets, icons, images, or fonts unless their source and license allow redistribution in an MIT-licensed open-source repository. Add attribution to `NOTICE.md` when introducing or replacing bundled assets.
