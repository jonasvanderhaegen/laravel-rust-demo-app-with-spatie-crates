# Laravel for Rust demo app with Spatie crates

A small blog and CMS built on [Laravel for Rust](https://laravel.com/rust/docs) 0.1.0 with an Inertia, React, TypeScript and Tailwind frontend. It shows the Rust ports of Spatie's Laravel packages working together in one application, each wired the Laravel way and covered by feature tests.

## What's inside

| Feature | Crate | Where to look |
| --- | --- | --- |
| Roles and permissions (admin, editor, author) | `spatie-laravel-permission` | `src/support/access.rs`, `/admin/users` |
| Audit trail of logins, role changes and posts | `spatie-laravel-activitylog` | `/admin/activity`, cleaned daily |
| Suspicious login detection and warning mail | `spatie-laravel-suspicious-login` | `src/listeners/`, pruned daily |
| Posts in English and Dutch | `spatie-laravel-translatable` | `src/models/post.rs` |
| Post tags | `spatie-laravel-tags` | admin form, `/blog?tag=` |
| Filtering and sorting for the admin list and the JSON API | `spatie-laravel-query-builder` | `/admin/posts`, `/api/posts` |
| Post cover images with thumbnail and WebP conversions | `spatie-laravel-medialibrary` | `src/http/handlers/admin/post_covers.rs` |
| Markdown post bodies with heading anchors and code highlighting | `spatie-laravel-markdown` | `/blog/{slug}` |
| Profile avatars, cropped to 256px and optionally optimized | `spatie-image`, `spatie-image-optimizer` | `src/actions/avatars.rs` |

`Cargo.toml` lists only the Spatie crates the code uses. Add another one with `cargo add` in the change that wires it in: CI fails on unused dependencies.

## Pages and endpoints

| Path | Who | What |
| --- | --- | --- |
| `/blog` | anyone | Published posts, newest first. `?locale=nl` reads Dutch and falls back to English; `?tag=` filters by tag. |
| `/blog/{slug}` | anyone | One published post. Drafts and scheduled posts return 404. |
| `/api/posts` | anyone | Published posts as JSON, 15 per page. See [the API](#json-api). |
| `/login`, `/register` | guests | Sign in (rate-limited) and register. |
| `/dashboard`, `/settings/profile`, `/settings/password` | signed in | Profile, avatar and password settings. |
| `/admin/posts` | authors and up | Write, tag, schedule, publish and add covers to posts. |
| `/admin/users` | `manage users` | Assign roles. |
| `/admin/activity` | `view activity` | The audit trail. |

### Roles

| Role | Can |
| --- | --- |
| author | Create posts and edit or delete their own. Publishing is left to editors. |
| editor | Everything an author can, plus edit, publish and delete any post, and view the activity log. |
| admin | Everything, including managing users and their roles. |

### JSON API

`GET /api/posts` returns a paginated list of published posts:

| Parameter | Example | Notes |
| --- | --- | --- |
| `filter[title]` | `filter[title]=rust` | Case-insensitive match against the title in any locale. |
| `filter[tag]` | `filter[tag]=rust,testing` | Posts with any of the tags. |
| `sort` | `sort=published_at` | `published_at` or `-published_at` (the default). |
| `locale` | `locale=nl` | Language of the title and excerpt, falling back to English. |
| `page` | `page=2` | |

An unknown filter or sort answers `400 Bad Request`.

## Requirements

- Rust 1.100.1, pinned in `rust-toolchain.toml` (rustup installs it on first build)
- Node.js with npm 11.10 or newer (`npm install -g npm@11`)
- PostgreSQL
- Optional: `jpegoptim`, `pngquant`, `optipng`, `gifsicle`, `svgo`, `cwebp` and `avifenc` if you turn on image optimization

## Getting started

```sh
npm install                  # frontend dependencies and the lefthook git hooks
cargo run -- key:generate    # creates .env from .env.example with a fresh APP_KEY
cargo run -- migrate         # offers to create the `laravel` database if it is missing
cargo run -- db:seed         # roles, permissions and an admin user
npm run dev                  # app server, queue worker and Vite, restarted on change
```

Open <http://localhost:8000> and sign in as `test@example.com`, the admin user the seeder creates in `database/seeders/mod.rs`, with the password `UserFactory` sets in `src/models/user.rs`.

With the Laravel CLI installed, `laravel migrate` and friends work as well. Use `cargo run -- <command>` when the `laravel` on your `PATH` is another tool, such as the PHP installer.

## Configuration

Settings live in `.env`. Beyond the framework defaults, the app reads:

| Variable | Default | Purpose |
| --- | --- | --- |
| `ACTIVITYLOG_ENABLED` | `true` | Record the audit trail. |
| `SUSPICIOUS_LOGIN_ENABLED` | `true` | Score logins and mail a warning on risky ones. |
| `SUSPICIOUS_LOGIN_MEDIUM_THRESHOLD`, `SUSPICIOUS_LOGIN_HIGH_THRESHOLD` | `40`, `70` | Risk score cut-offs. |
| `SUSPICIOUS_LOGIN_RETENTION_DAYS` | `365` | Login attempts older than this are pruned daily. |
| `SUSPICIOUS_LOGIN_GEOLOCATION` | empty | Empty keeps login IPs on your server. `ipinfo`, `cloudflare` or `maxmind` look them up. |
| `SUSPICIOUS_LOGIN_IP_REPUTATION` | `null` | `abuseipdb` checks IPs against AbuseIPDB (`ABUSEIPDB_KEY`). |
| `MEDIA_DISK` | `public` | Disk for covers. Files on `public` are served from `/storage`. |
| `MEDIA_MAX_FILE_SIZE` | `10485760` | Largest cover upload in bytes. |
| `MEDIA_OPTIMIZE_IMAGES` | `false` | Run the optimizer binaries on covers and avatars. Leave off unless they are installed. |

Every external service is optional and off until its variables are set. Behind a reverse proxy, configure trusted proxies so login throttling and suspicious-login checks see the client's IP rather than the proxy's.

## Development

| Task | Command |
| --- | --- |
| Run the tests | `cargo test` (filter by name: `cargo test avatars`) |
| Lint Rust | `scripts/clippy.sh` (clippy with `-D warnings`, also failing on unused dependencies) |
| Format Rust | `cargo fmt` |
| Typecheck the frontend | `npm run types:check` |
| Lint and format the frontend | `npm run check` / `npm run check:fix` |
| Build assets | `npm run build` |

Tests run against PostgreSQL in rolled-back transactions and fake storage and mail, so they never touch real services or binaries.

The lefthook hooks that `npm install` sets up format and fix staged files on commit, and run clippy, rustfmt, the typecheck and `vp check` on push. Fix what they report rather than skipping them with `--no-verify`.

`.npmrc` holds back npm releases younger than 7 days, so a package published this week fails with `ETARGET` until it is a week old.

CI runs the same Rust and frontend checks, plus `cargo-deny`, `cargo-audit`, a gitleaks scan of the history, and npm signature and advisory checks. Dependabot proposes updates after a 7-day cooldown and auto-merges the safe ones.

## Project layout

The app follows the Laravel for Rust skeleton: routes in `src/routes/`, handlers in `src/http/handlers/`, models with their policies and factories in `src/models/`, migrations in `database/migrations/` and Inertia pages in `resources/js/pages/`. [`AGENTS.md`](AGENTS.md) describes the layout and conventions in full.

Coding agents get version-matched framework guidance from the skills in `.agents/skills/`, which Claude Code picks up through `.claude/skills`.

### Why `laravel-rust` is pinned

Every `spatie-laravel-*` crate pins `laravel-rust = "=0.1.0"`, and Cargo allows only one 0.1.x version in a build, so the app stays on 0.1.0 until the Spatie crates move.

## License

MIT. See [LICENSE.md](LICENSE.md).
