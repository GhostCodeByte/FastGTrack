# Security Policy

## Supported versions

Security fixes are handled on the `main` branch until the project starts publishing versioned support windows.

## Reporting vulnerabilities

Please do not open a public issue for vulnerabilities involving data loss, malicious imports, signing keys, or local file exposure. Open a private GitHub security advisory if the repository is hosted on GitHub, or contact the maintainer through the repository owner profile.

Include:

- affected version or commit,
- reproduction steps,
- expected impact,
- whether the issue requires physical device access.

## Local-first privacy model

FastGTrack does not require an account and does not intentionally send workout data to a server. Workout data is stored locally in SQLite. JSON exports are plain files and should be treated as private user data.

Training plan imports are validated before insertion and are additive by default. Full backup restore is destructive and should only be used with trusted exports from the app.

## Secrets

Do not commit Android signing keys, `.env` files, private databases, exported user data, or Vercel/GitHub tokens. Release signing should use GitHub Actions secrets or another secret store.
