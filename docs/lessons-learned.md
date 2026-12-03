# Lessons learned building this app on Laravel for Rust

As of 2026-12-03. Claude (Claude Code) wrote this for the repo owner; "I" below means Claude.

It covers:

- the spatie crates, units 0–2 (PR #10);
- the crate research (issue #13);
- the debugbar trial (branch `try/debugbar`, not pushed);
- the `/admin` redirect (PR #14).

## Summary

The framework itself held up well. Most of the trouble came from three places:

1. **Version pins.** Every spatie crate pins `laravel-rust =0.1.0`, so that pin decides which other crates can be installed.
2. **Unchecked claims.** Several wrong statements were made before anyone checked them.
3. **Disk space.** Builds from several checkouts share one build directory, and it filled the disk.

| Work | State | Where |
| --- | --- | --- |
| Spatie crates, units 0–2 | Merged | PR #10 (`8ddca53`) |
| Spatie crates, units 3–7 | Deferred | Issue #11 |
| Other useful crates | Researched | Issue #13 |
| `/admin` redirects to `/admin/posts` | Merged | PR #14 (`33dee8d`) |
| debugbar-for-laravel-rust 1.0.3 | Works, not merged | Branch `try/debugbar`, local only; results in a comment on #13 |
| laravel-telescope | Blocked | Every release needs `laravel-rust ^0.1.4` |

## What we learned

### Ecosystem and versions

- Every spatie crate pins `laravel-rust =0.1.0`, even in its latest release. The framework itself is at 0.1.5, and its install guide calls it a beta whose pre-1.0 releases may break things.
- Most community crates need `^0.1.4`, so they can't be installed here.
- A crate that declares `^0.1` may still call APIs newer than 0.1.0. Run `cargo check` with it before trusting its version range.
- Before choosing a crate, look at which crates depend on which `laravel-rust` version. That showed the split early.

### Where Laravel concepts live in Rust

| Laravel (PHP) | Laravel for Rust |
| --- | --- |
| `composer.json` / `composer.lock` | `Cargo.toml` / `Cargo.lock` |
| `app/` | `src/`, Cargo's convention for a crate |
| Blade views | Inertia pages in React and TypeScript, under `resources/js/pages/` |
| `php artisan queue:work` | `cargo run -- queue:work`, which `npm run dev` starts |
| `Route::redirect()` | `route.redirect(from, to)` gives a 302; `route.permanent_redirect` gives a 301 |
| Laravel Debugbar | debugbar-for-laravel-rust, a community crate |
| Telescope | laravel-telescope, a community crate that needs 0.1.4 |
| Tinker | prybox, a console built on the QuickJS JavaScript engine; one release so far |

### Framework docs and tooling

- The crate bundles its Markdown docs. For 0.1.0, though, `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` prints a folder that doesn't exist.
- The source in the cargo registry is the reliable reference. For example, `route.redirect` is defined in `~/.cargo/registry/src/*/laravel-rust-http-0.1.0/src/routing/router.rs`.
- On this machine `laravel` runs Laravel Herd's copy, Laravel Installer 5.33.0, not the Laravel CLI for Rust. The [installation guide](https://laravel.com/rust/docs/installation) warns about exactly this clash and explains how to fix the PATH order.

### Development tools

- Put a development tool behind an optional Cargo feature. It then stays out of release builds and out of the default test build, and `npm run dev` switches it on.
- `scripts/clippy.sh` lints with `--all-features`, so CI keeps compiling the wiring. `deny.toml` already checks with all features on.
- The debugbar registers nothing unless `DEBUGBAR_ENABLED` is set, or `APP_DEBUG` when it isn't. Its endpoints answer only to local hosts; a request with a foreign `Host` header gets 404.
- Read a young crate's source before building it. For the debugbar that meant checking for build scripts, proc macros, network clients and `unsafe`.

### Build directory and disk

- `.cargo/config.toml` sends every Laravel Rust app on the machine to one build directory, `~/.cargo/build/laravel-rust`. It held 11 GB, and cargo never deletes anything there.
- Each dependency change adds about 700 MB of this app's build units, according to AGENTS.md. Each checkout of the repo (main checkout or workspace) builds its own set.
- A build with `CI=1` compiles yet another copy, because cargo turns incremental compilation off. The agent's command runner set `CI=1` by default.
- The `release/` folder holds 2.0 GB. The release build I ran only as a check is the likely source.
- `scripts/prune-build.py` deletes this app's units that no build has written to recently. When two sessions share the directory, agree on who deletes before anyone does.

### Workspaces and the dev server

- A workspace (an APFS copy-on-write clone of the repo) took about 5 seconds to make and kept experiments off `main`.
- A workspace shares `.env`, so it uses the same Postgres, Redis and queue. Its queue worker takes real jobs.
- Ports 8000 and 5173 allow only one dev server at a time. "I don't see the debugbar" meant the server was running from the main checkout, not the workspace.
- `npm install` with `CI` set doesn't install the lefthook hooks. Run `npx lefthook install`.

### Tests and Git

- A single integration test binary keeps the suite fast: 103 tests in about 3 seconds.
- Run the suite once with the feature on and once with it off. The debugbar passed both ways.
- Squash merges keep `main` linear. After a merge the branch is deleted on GitHub, so switch to `main` and pull.

## What could have gone better

| What happened | Effect | Do instead |
| --- | --- | --- |
| I said the installed docs were 0.1.4, and that Laravel for Rust had no Debugbar, Telescope or Tinker | Both claims were wrong and had to be corrected | Check the path or search crates.io before stating it |
| I warned on #13 about Dependabot without reading `.github/dependabot.yml` | Cargo patch updates do auto-merge, but only after a 7-day `cooldown`, which the comment left out | Read the config before advising on it |
| I built with `CI=1`, ran a release build only as a check, and built in three checkouts without watching free space | The disk reached 100%. Clippy failed with "No space left on device", and command output was lost | Unset `CI`, skip release builds unless needed, check `df` first, prune after each workspace |
| I pruned with `--hours 0.2` without telling the other session first | That session saw 2.2 GB vanish and stopped to ask | Announce a deletion in a shared directory before running it |
| Two commit messages claimed things that weren't checked | One quoted allocation figures from an empty page in a debug build. Another said every role can reach `/admin/posts`, which a test contradicts | Base a commit message on what a test or measurement shows; both were amended before push |
| The manual check ran against an empty blog | The query and allocation numbers said nothing about real pages | Seed data in a separate database before measuring |
| I didn't run the new `/admin` test once before adding the route | It was never shown to fail without the change | Run a new test red, then green |
| I didn't say up front where to run `npm run dev` | The debugbar seemed missing | Name the checkout and the ports whenever there are several copies of the repo |
| After the merge the main checkout stayed on the deleted branch until another session pointed it out | The checkout was behind `main` | Switch to `main` and pull right after merging |
| I first wrote this document as a claude.ai doc instead of in the repo | Rework | Ask, or default to the repo, when someone says "docs" |
| I first wrote that no Laravel for Rust starter exists, based on two web searches | Same mistake as the first row | Check the framework's own install guide first |

## The ideal starter template

Start from the official skeleton:

```sh
laravel new example-app --rust
```

The `laravel` command here is the Laravel CLI for Rust, installed with `curl -fsSL https://laravel.com/install.sh | sh` into `~/.laravel/bin`.

According to the [installation guide](https://laravel.com/rust/docs/installation), a new app comes with:

- Inertia, React, TypeScript, Tailwind and Vite Plus;
- PostgreSQL, with migrations for users, sessions and queues;
- a `/up` health route;
- `laravel dev`, which starts the app, a queue worker and Vite.

The guide names no other starter kits and no template repo. It doesn't say which `laravel-rust` version the skeleton targets.

This repo's first commit, "Laravel for Rust application skeleton" (`1ee8259`), has that README, plus AGENTS.md, agent skills and a CI workflow. The ideal template is that skeleton plus what this repo added and what it was missing:

| Area | What the template ships | Why |
| --- | --- | --- |
| Installer | The Laravel CLI for Rust ahead of Herd's `laravel` in `PATH` | Herd's installer answered here instead |
| Versions | `laravel-rust` pinned to the version the planned crates agree on, plus a compatibility table in the README | The spatie crates force 0.1.0; telescope needs 0.1.4 |
| Tests | One integration binary (`tests/integration/main.rs`), `refresh_database()`, factories, seeders and subsystem fakes | Fast suite; macOS scans each new test binary |
| Quality gates | `scripts/clippy.sh` (all features, fails on unused dependencies), rustfmt, `cargo deny` (all features), `cargo audit`, gitleaks, `npm run types:check`, `npm run check` | Same checks in lefthook and CI |
| Supply chain | Dependabot with a 7-day cooldown, `laravel-rust` ignored, npm `min-release-age`, and auto-merge kept away from crates under a month old | Young crates, such as the debugbar with four yanked releases |
| Development tools | A `debugbar` Cargo feature, off by default and on in `npm run dev` | Keeps dev tools out of release builds and tests |
| Build directory | Shared build directory, `scripts/prune-build.py` run by hooks, `CI` unset, and a free-space check in the prune script | The disk filled up here |
| Isolation per checkout | `.env` values for database name, Redis prefix, queue name and ports that each workspace sets for itself | Workspaces here shared one database and one queue |
| Agent guidance | `AGENTS.md` and `.agents/skills/`, with a `docs-path.sh` that finds the docs for the pinned version | The script points to a missing folder for 0.1.0 |
| Reference features | Auth pages, roles and permissions, and one resource with media, tags and translations | Copyable patterns for the spatie crates |
| Local accounts | Test accounts in seed files, never in the README | The repo is public |

Recommendation: once units 3–7 (issue #11) land, mark this repo as a GitHub template. Before that, fix four gaps: isolation per checkout, configurable ports, `docs-path.sh`, and a free-space check.

## Next steps

- Issue #11: spatie units 3–7.
- Debugbar: merge no earlier than 2026-12-09 (the 7-day rule) and keep it out of auto-merge.
- Disk: check free space before building in more than one checkout.
