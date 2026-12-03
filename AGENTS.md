# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/integration/` — Feature and direct component tests (`#[laravel::test]`), all built into one test binary: add a test file as `tests/integration/<name>.rs` plus `mod <name>;` in `tests/integration/main.rs`, and put shared helpers in `tests/integration/support/` (`use crate::support::...`). Don't add files directly under `tests/`: each one becomes its own test binary, and macOS scans every new binary on its first run (about 3 s each). This overrides the `tests/<name>.rs` examples in the `testing-laravel-rust-apps` skill.

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `scripts/clippy.sh` (clippy with `-D warnings`, failing on unused dependencies too; CI runs the same script)
- Format Rust: `cargo fmt`
- Build output: `.cargo/config.toml` puts cargo's build directory in `~/.cargo/build/laravel-rust`, which every Laravel Rust app on the machine shares, and cargo never deletes anything there. Each dependency change, such as `cargo add`, `cargo remove` or merging main, leaves a new set of this app's build units (about 700 MB). `python3 scripts/prune-build.py` (`--dry-run` to preview) deletes only this app's units that no build has written to for 2 hours. Run it at the start of a session and after adding or removing crates; the hooks also run it after every commit, merge and checkout. Don't run `cargo clean`; it deletes the whole shared directory, including every app's compiled dependencies.
- Build with `CI` unset. Cargo turns incremental compilation off when `CI` is set, so a `CI=1` build compiles a separate copy of the app's units instead of reusing the existing ones.
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)
- Add or update npm packages with npm 11.10 or newer (`npm install -g npm@11`); npm 10 refuses to install here. `.npmrc` holds back every release younger than 7 days (`min-release-age`), so a version published this week fails with `ETARGET` until it is a week old. Do not lower it to get a fresh release in.
- Git hooks (lefthook, installed by `npm install`): a commit applies `cargo clippy --fix`, `vp lint --fix`, rustfmt and `vp fmt` to the staged files and restages them; a push runs `scripts/clippy.sh`, `cargo fmt --check`, `npm run types:check` and `npm run check`; a commit, merge, pull or checkout runs `scripts/prune-build.py`. Never bypass them with `--no-verify` to get a failing check through; fix what they report.

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
