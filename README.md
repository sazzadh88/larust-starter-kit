# Larust Starter Kit

[![CI](https://github.com/sazzadh88/larust-starter-kit/actions/workflows/ci.yml/badge.svg)](https://github.com/sazzadh88/larust-starter-kit/actions/workflows/ci.yml)

Authentication scaffolding for [Laravel for Rust](https://laravel.com/rust/docs), the missing equivalent of Laravel's PHP starter kits.

Laravel for Rust leaves login, registration, and account pages up to your application. This kit adds them in one command: Rust handlers, routes, a migration, Inertia pages for **React, Vue, or Svelte** styled with Tailwind, and feature tests. Like the PHP starter kits, the code is copied into your application, so it's yours to read and change. There's no runtime dependency on this package.

## Features

- **Registration and login**, with "remember me" and failed-attempt rate limiting
- **Password reset** by email
- **Dashboard** behind authentication
- **Profile settings**: update name and email, delete account
- **Password settings**: change password (logs out other devices)
- **Devices**: see active browser sessions and log out other devices
- **Two-factor authentication**: TOTP authenticator apps (Google Authenticator, 1Password, Authy, …) with QR code setup, single-use recovery codes, and a login challenge
- **Password confirmation** before sensitive settings, remembered for three hours
- **React, Vue, and Svelte** pages, chosen automatically from your application's Inertia adapter
- **Feature tests** for every flow, which run with `cargo test`

## Requirements

- A Laravel for Rust **0.2** application, ideally fresh from `laravel new --rust`
- An Inertia v3 frontend: React (the Laravel for Rust default), Vue 3, or Svelte 5
- Rust 1.85 or newer and Node.js (both already required by Laravel for Rust)
- PostgreSQL or SQLite (both tested in CI). MySQL and MariaDB use the same portable SQL but aren't tested yet.

## Installation

Install the CLI:

```sh
cargo install --git https://github.com/sazzadh88/larust-starter-kit
```

Create an application and install the kit into it:

```sh
laravel new --rust example-app
cd example-app

larust-starter-kit install
cargo run -- migrate
npm run dev
```

Open http://localhost:8000 and click **Register**.

You can also pass the application's path instead of changing into it: `larust-starter-kit install path/to/app`.

## React, Vue, and Svelte

The installer reads your `package.json` and installs the pages for the Inertia adapter it finds:

| Adapter in `package.json` | Pages installed |
| --- | --- |
| `@inertiajs/react` | React + TypeScript (`.tsx`) |
| `@inertiajs/vue3` | Vue 3 single-file components (`<script setup lang="ts">`) |
| `@inertiajs/svelte` | Svelte 5 components (runes, TypeScript) |

The Rust backend, routes, and tests are the same for all three. If `package.json` lists more than one adapter, or none, pass `--frontend react`, `--frontend vue`, or `--frontend svelte`.

### Starting a Vue or Svelte application

`laravel new --rust` always creates a React application. To start with Vue or Svelte instead, convert the fresh application with the script from this repository before installing the kit:

```sh
laravel new --rust example-app
git clone https://github.com/sazzadh88/larust-starter-kit
bash larust-starter-kit/scripts/convert-to-vue.sh example-app      # or convert-to-svelte.sh

cd example-app
larust-starter-kit install
```

The script swaps React for Vue or Svelte in `package.json`, `vite.config.ts`, `tsconfig.json`, `resources/views/app.html`, and the entry point, and replaces the welcome and error pages. CI runs it on a fresh application every week, then installs the kit and runs the checks.

## Fresh and existing applications

The installer compares your application to the `laravel new --rust` skeleton before it changes anything:

| What it finds | What happens |
| --- | --- |
| A fresh application | Installs straight away. |
| An existing application: skeleton files you've changed, or migrations of your own | Lists the files it would overwrite and asks before continuing. Your changed files are backed up to `.starter-kit-backup/<timestamp>/` first. |
| The kit already installed | Stops. Pass `--force` to reinstall. |
| A directory that isn't a Laravel for Rust application | Stops without changing anything. |

It also warns when the git working tree has uncommitted changes, and when the application uses a `laravel-rust` version other than 0.2.

In a non-interactive shell (such as CI), the installer won't continue into an existing application unless you pass `--force`.

```text
Usage: larust-starter-kit install [APP_DIR] [--frontend <react|vue|svelte>] [--force]

Options:
      --frontend <NAME>    The pages to install: react, vue, or svelte
                           [default: detected from package.json]
  -f, --force              Install without asking, even into an existing or already
                           installed application (changed files are backed up first)
  -h, --help               Print this help
  -V, --version            Print the version
```

## What it changes

**Replaces** these skeleton files:

- `src/routes/web.rs`
- `src/models/user.rs`: adds two-factor columns and mail recipient support
- `src/http/handlers/mod.rs`
- `src/http/middleware/mod.rs` and `handle_inertia_requests.rs`: shares the signed-in user with every page
- `resources/js/pages/Welcome.tsx` (or `.vue` / `.svelte`): adds Log in / Register links

**Adds**:

- `src/actions/two_factor.rs`: TOTP secrets, codes, QR codes, and recovery codes
- `src/http/handlers/auth/`: login, registration, password reset, password confirmation, and the two-factor challenge
- `src/http/handlers/settings/`: profile, password, devices, and two-factor settings
- `src/http/handlers/dashboard.rs`
- `src/http/middleware/password_confirmation.rs`
- `database/migrations/2026_12_04_000000_add_two_factor_columns_to_users_table.rs`
- `resources/js/pages/auth/`, `resources/js/pages/settings/`, and `Dashboard`, plus layouts, form components, and shared types, in your frontend's format
- `tests/auth.rs`, `tests/settings.rs`, `tests/two_factor.rs`, `tests/devices.rs`

**Edits**:

- `src/lib.rs`: adds `pub mod actions;`
- `Cargo.toml`: adds [`totp-rs`](https://crates.io/crates/totp-rs) and [`qrcode`](https://crates.io/crates/qrcode)

## Routes

| Method | URI | Purpose |
| --- | --- | --- |
| GET, POST | `/register` | Sign up |
| GET, POST | `/login` | Log in |
| POST | `/logout` | Log out |
| GET, POST | `/two-factor-challenge` | Second login step for users with two-factor authentication |
| GET, POST | `/forgot-password` | Email a reset link |
| GET | `/reset-password/{token}` | Reset form |
| POST | `/reset-password` | Save the new password |
| GET, POST | `/confirm-password` | Re-enter the password before sensitive settings |
| GET | `/dashboard` | Dashboard |
| GET, PATCH, DELETE | `/settings/profile` | Edit the profile, delete the account |
| GET, PUT | `/settings/password` | Change the password |
| GET, DELETE | `/settings/devices` | List sessions, log out other devices |
| GET, POST, DELETE | `/settings/two-factor` | Show, start, and disable two-factor setup |
| POST | `/settings/two-factor/confirmation` | Finish setup with a code from the app |
| POST | `/settings/two-factor/recovery-codes` | Regenerate recovery codes |

Run `cargo run -- route:list` in your application to see them with their handlers.

## After installing

- **Mail.** Password reset emails are queued. `npm run dev` starts a queue worker, and the default `MAIL_MAILER=log` writes emails to the log, which is where to find reset links in development. Configure a real mailer before going to production.
- **Sessions.** Keep `SESSION_DRIVER=database` (the default) so the Devices page can list sessions. Other drivers still work, but the page shows no sessions.
- **Security.** Two-factor secrets and recovery codes are encrypted with `APP_KEY`. Each authenticator code is accepted only once. Login, password reset, two-factor, and password confirmation routes are rate limited.
- **Email verification** isn't included. To require it, follow `verification.md` in the framework's documentation.

## Merging your changes back

- Installing overwrites `src/models/user.rs`. If your application added columns to `users`, merge them back from the backup.
- Remove `.starter-kit-backup/` (or add it to `.gitignore`) once you've merged anything you need from it.

## Developing the kit

```text
stubs/shared/    Backend, tests, and shared TypeScript types, written for every frontend
stubs/react/     React pages, layouts, and components
stubs/vue/       Vue pages, layouts, and components
stubs/svelte/    Svelte pages, layouts, and components
skeleton/        Untouched versions of the files the kit replaces (shared, plus each frontend's welcome page)
scripts/         Vue and Svelte conversion scripts, and sync-stubs.sh
src/             The installer
tests/           Installer tests, run against tests/fixtures/app plus skeleton/
```

The stubs come from working reference applications, one per frontend. Change and test the code there (`cargo test`, `cargo clippy --all-targets -- -D warnings`, `npm run types:check`, `npm run check`), then copy it back and run the installer tests:

```sh
scripts/sync-stubs.sh path/to/reference-app vue   # react, vue, or svelte
cargo test
```

Keep the three frontends in step: a unit test fails if one has a page the others don't.

CI runs the installer tests, then creates real applications with `laravel new --rust` (converted to Vue and Svelte with the scripts), installs the kit, and runs formatting, Clippy, migrations, the application's tests, and the frontend typecheck, lint, and build, on PostgreSQL and SQLite. It also runs weekly, to catch changes in the Laravel for Rust skeleton. When the skeleton changes, update `skeleton/`, the conversion scripts, and the matching stubs.

## License

The Larust Starter Kit is open-sourced software licensed under the [MIT license](LICENSE.md).
