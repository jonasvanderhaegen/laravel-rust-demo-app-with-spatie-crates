#!/usr/bin/env python3
"""Delete this app's stale build units from the shared Laravel Rust build directory.

`.cargo/config.toml` points cargo's `build-dir` at `~/.cargo/build/laravel-rust`, which every
Laravel Rust app on the machine shares so compiled dependencies are reused. Cargo never deletes
anything there. Each change to the dependency set, and each build with incremental compilation
off (cargo turns it off when `CI` is set), adds a new set of this app's units, about 700 MB that
is mostly test binaries, and the old sets stay behind.

This removes this package's units that no build has written to for `--hours` (default 2).
Dependencies are left alone because other apps share them, so this never does what `cargo clean`
does. So are incremental caches: their names can't be traced to an app, and every Laravel Rust app
names its library `app`. A deleted unit is rebuilt the next time it's needed, in seconds while the
incremental cache is warm.

It never compiles, skips instead of waiting when a cargo build holds the build directory's lock,
and always exits 0, so a git hook can run it.

    python3 scripts/prune-build.py             # delete units unused for 2 hours
    python3 scripts/prune-build.py --dry-run   # list what it would delete
    python3 scripts/prune-build.py --hours 0   # every unit not in use right now
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def last_written(path):
    """Newest mtime of a unit folder and the entries one level down. Cargo rewrites the unit's
    fingerprint and out folders on every build, while the unit folder itself keeps the time it
    was created."""
    newest = os.lstat(path).st_mtime
    for child in ("fingerprint", "."):
        folder = os.path.join(path, child)
        try:
            with os.scandir(folder) as entries:
                for entry in entries:
                    newest = max(newest, entry.stat(follow_symlinks=False).st_mtime)
        except OSError:
            continue
        newest = max(newest, os.lstat(folder).st_mtime)
    return newest


def size(path):
    total = 0
    for folder, _, files in os.walk(path):
        for name in files:
            try:
                total += os.lstat(os.path.join(folder, name)).st_size
            except OSError:
                pass
    return total


def subfolders(path):
    try:
        with os.scandir(path) as entries:
            return [entry.path for entry in entries if entry.is_dir(follow_symlinks=False)]
    except OSError:
        return []


def metadata():
    result = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        return None
    return json.loads(result.stdout)


def stale(profile, packages, cutoff):
    """This app's units in one profile folder (debug, release, ...) that no build has written to
    since `cutoff`."""
    found = []
    for package in packages:
        for unit in subfolders(os.path.join(profile, "build", package)):
            if last_written(unit) < cutoff:
                found.append(unit)
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--hours", type=float, default=2, help="keep units written to in the last HOURS (default 2)")
    parser.add_argument("--dry-run", action="store_true", help="list what would be deleted, delete nothing")
    parser.add_argument("--quiet", action="store_true", help="print only when something was deleted")
    parser.add_argument("--build-dir", help="build directory to prune (default: the one cargo uses for this app)")
    args = parser.parse_args()

    def say(message, always=False):
        if always or not args.quiet:
            print(f"prune-build: {message}")

    try:
        import fcntl
    except ImportError:
        say("needs fcntl, which this platform lacks; skipped")
        return

    meta = metadata()
    if meta is None:
        say("`cargo metadata` failed; skipped")
        return
    build_dir = args.build_dir or meta.get("build_directory")
    if not build_dir or not os.path.isdir(build_dir):
        say("no build directory; skipped")
        return
    packages = {p["name"] for p in meta["packages"] if p["id"] in meta["workspace_members"]}
    cutoff = time.time() - args.hours * 3600

    deleted, freed = 0, 0
    for profile in subfolders(build_dir):
        candidates = stale(profile, packages, cutoff)
        if not candidates:
            continue
        if args.dry_run:
            for path in candidates:
                say(f"would delete {os.path.relpath(path, build_dir)} ({size(path) / 1e6:.0f} MB)")
            deleted += len(candidates)
            freed += sum(size(path) for path in candidates)
            continue
        # Cargo holds this lock while it builds. Take it so no build reads a unit mid-delete, and
        # skip rather than wait, so a git hook never hangs behind a long build.
        with open(os.path.join(profile, ".cargo-build-lock"), "a") as lock:
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except OSError:
                say(f"a cargo build is using {os.path.relpath(profile, build_dir)}; skipped it")
                continue
            # Re-check under the lock: a build may have finished between the scan and the lock.
            for path in stale(profile, packages, cutoff):
                freed += size(path)
                shutil.rmtree(path, ignore_errors=True)
                deleted += 1

    if deleted:
        verb = "would free" if args.dry_run else "freed"
        say(f"{deleted} stale build units in {build_dir}, {verb} {freed / 1e9:.1f} GB", always=True)
    else:
        say("nothing to delete")


if __name__ == "__main__":
    try:
        main()
    except Exception as error:  # a cleanup helper must never fail the git command that ran it
        print(f"prune-build: skipped after an error: {error}", file=sys.stderr)
