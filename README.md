# FastGTrack

**FastGTrack is a private, local-first gym tracker for people who want fast workout logging without accounts, feeds, subscriptions, or cloud sync.**

[![CI](https://github.com/GhostCodeByte/FastGTrack/actions/workflows/ci.yml/badge.svg)](https://github.com/GhostCodeByte/FastGTrack/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Privacy: local-first](https://img.shields.io/badge/privacy-local--first-16a34a.svg)](#privacy-first)

FastGTrack is built around a simple rule: **your training data should stay yours**. The app stores workouts locally, avoids required accounts, and focuses on the core flow that matters in the gym: create a plan, start a session, log sets quickly, and review progress later.

## Screenshots

These preview slots are intentionally kept in `docs/screenshots/` so releases can replace them with fresh Android screenshots without changing the README layout.

| Home | Workout | Planner | Stats |
| --- | --- | --- | --- |
| ![FastGTrack home preview](docs/screenshots/home.svg) | ![FastGTrack workout preview](docs/screenshots/workout.svg) | ![FastGTrack planner preview](docs/screenshots/planner.svg) | ![FastGTrack stats preview](docs/screenshots/stats.svg) |

## Privacy First

FastGTrack is intentionally designed like a private training notebook, not a social fitness platform.

- **No required account**: open the app and train.
- **No intentional telemetry**: no analytics service is part of the app flow.
- **No cloud sync requirement**: training data is stored locally in SQLite.
- **No network-backed AI**: AI-assisted plan creation happens outside the app; FastGTrack imports local JSON files.
- **Plain local exports**: exported JSON files are useful for backup and testing, but they contain private workout data and should be handled like personal records.

See [SECURITY.md](SECURITY.md) for vulnerability reporting and private-data handling notes.

## Features

- **Workout templates**: build reusable routines with exercises, sets, reps, weight targets, rest times, timed sets, and assigned training days.
- **Fast active sessions**: start a template from Home, complete sets, adjust actual reps/weight/duration, and finish the workout without leaving the training flow.
- **Exercise library**: browse built-in exercises with muscle group, equipment, descriptions, and bundled exercise images where available.
- **Progress tracking**: view recent workouts, monthly activity, volume, personal records, top exercises, PR progression, and plan usage.
- **Local import/export**: export full backups, restore trusted backups, export training plans, and import additive training-plan JSON.
- **Agent-friendly plan format**: create or refine a plan with ChatGPT or another tool, save valid JSON, and import it locally.
- **Customizable defaults**: configure default set count, rep target, rest time, weight unit, and UI colors.

## What FastGTrack Is Not

FastGTrack is not trying to become a coaching marketplace, content feed, habit app, or subscription funnel. It is for lifters who already have an idea of how they want to train and want software that stays out of the way.

Future features should preserve that scope: fast logging, local ownership, private data, and a focused gym workflow.

## Installation

The Android APK is published through GitHub Releases when releases are available:

- [FastGTrack releases](https://github.com/GhostCodeByte/FastGTrack/releases)

The project is still early. If no release is attached yet, build from source with the Android instructions below.

## Build From Source

FastGTrack is built with:

- **Rust** for app logic
- **Slint** for the UI
- **SQLite** via `rusqlite` for local storage
- **Vercel/static HTML** for the training-plan JSON docs site

### Desktop Development

```bash
cargo run
```

### Checks

```bash
cargo fmt --all -- --check
cargo check
npm run build
```

The CI workflow runs formatting, Rust checks, and docs-site validation on Windows.

### Android APK

Android packaging uses `cargo-apk` metadata from `Cargo.toml` and helper scripts in `scripts/`.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-android-apk.ps1 -Target aarch64-linux-android
```

For emulator builds:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-android-apk.ps1 -Target x86_64-linux-android
```

You need a working Rust toolchain, Android SDK, Android NDK, Java, and the required Rust Android target installed.

## Local Data And Files

FastGTrack stores the app database in app-private storage. JSON exchange files use the app-specific external folder so they can be pushed and pulled during Android testing.

```text
/sdcard/Android/data/com.fastgtrack.app/files/FastGTrack/
```

Common subfolders:

- `imports/`: training-plan JSON files to import
- `exports/`: full backups and training-plan exports

Important distinction:

- **Training-plan exports** contain reusable plans and are better suited for sharing after review.
- **Full app exports** contain settings, exercises, templates, workout sessions, session sets, and personal records. Treat them as private backups, not public examples.

## Training Plan JSON

FastGTrack can import training plans from local JSON files. The app does not call ChatGPT or any cloud service itself.

Typical workflow:

1. Create or refine a plan manually or with an assistant.
2. Export it as FastGTrack training-plan JSON.
3. Place the `.json` file in the Android import folder.
4. Import it from FastGTrack settings.

Docs:

- [Training plan JSON format](docs/PLAN_JSON_FORMAT.md)
- [Static docs site source](docs-site/)
- [JSON Schema](docs-site/fastgtrack-plan.schema.json)

Import behavior:

- Uses `schema_version: 1`.
- Imports are additive; existing workout history is not deleted.
- Existing exercises are matched by name, case-insensitively.
- Unknown exercises are created as local custom exercises.
- Training-plan JSON files larger than 1 MB are rejected.

## Project Layout

```text
src/                 Rust app logic, SQLite access, import/export, stats
ui/                  Slint UI components and screens
exercises/           Bundled exercise metadata and image assets
icons/               Plan icons
docs/                Markdown documentation
docs-site/           Static training-plan JSON docs site and schema
scripts/             Android build helpers
.github/             CI, release workflow, issue and PR templates
```

## Contributing

Contributions are welcome, especially small focused improvements that make the app faster, clearer, more reliable, or easier to build.

Good first contribution areas:

- polish narrow Android UI issues such as clipping, spacing, and keyboard behavior
- improve workout logging speed or active-session ergonomics
- add tests around import/export validation and restore behavior
- improve the training-plan JSON docs and examples
- refine stats, PR detection, or plan usage summaries
- improve build/release documentation and screenshots

Before opening a pull request:

1. Read [CONTRIBUTING.md](CONTRIBUTING.md).
2. Keep the change focused and explain the user-facing behavior.
3. Avoid adding network sync, analytics, telemetry, accounts, or cloud dependencies without an explicit design discussion.
4. Do not commit local databases, exports, keystores, `.env` files, build outputs, or private workout data.
5. For UI changes, test narrow Android widths and check text clipping, button overlap, and keyboard behavior.

Recommended verification:

```bash
cargo fmt --all -- --check
cargo check
npm run build
```

For Android/UI behavior, also install the APK on an emulator or device and smoke-test Home, Exercises, Planner, active Workout, Stats, Settings, JSON plan import, and JSON plan export.

## Security

Please do not open public issues for vulnerabilities involving data loss, malicious imports, signing keys, or local file exposure. Use a private GitHub security advisory when available, or contact the maintainer through the repository owner profile.

Details are in [SECURITY.md](SECURITY.md).

## Releases

Release preparation and signing requirements are documented in [RELEASE.md](RELEASE.md).

Release hygiene matters for this project because the app handles private training data. Before publishing, verify that no signing keys, local databases, exports, imports, screenshots containing private data, or generated backups are staged.

## Roadmap Direction

The exact roadmap will evolve through real use, but the direction is stable:

- make workout logging faster
- keep data local and private
- improve plan creation, import, and export
- make progress review useful without becoming noisy
- keep the app focused instead of turning it into an all-in-one fitness platform

## License

FastGTrack is licensed under the [MIT License](LICENSE).

Bundled asset and dataset notices are tracked in [NOTICE.md](NOTICE.md).
