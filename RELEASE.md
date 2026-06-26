# Release checklist

FastGTrack is local-first. Release work should protect user data, avoid cloud dependencies, and keep update paths stable.

## Before tagging

1. Run `cargo fmt --all -- --check`.
2. Run `cargo check`.
3. Run `npm run build`.
4. Build and install the Android APK on an emulator or device.
5. Smoke-test Home, Exercise Library, Stats, Settings, Planner edit, active Workout, JSON plan import, and JSON plan export.
6. Confirm the APK manifest has `android:debuggable=false`.
7. Confirm no signing keys, local backups, imports, exports, screenshots, or private workout data are staged.

## GitHub release signing

The Android release workflow expects these repository secrets:

- `ANDROID_KEYSTORE_BASE64`
- `ANDROID_KEYSTORE_PASSWORD`
- `ANDROID_KEY_ALIAS`
- `ANDROID_KEY_PASSWORD`

Use one persistent release keystore for all public APK releases. Replacing the keystore breaks normal Android update installs for users.

## JSON docs site

The static docs site lives in `docs-site/`. Deploy it from the repository root with Vercel after authentication:

```bash
npx vercel deploy --yes
```

The root `vercel.json` points Vercel at `docs-site/` as the output directory.
