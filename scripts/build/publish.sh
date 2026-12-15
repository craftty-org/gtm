#!/usr/bin/env bash
# Publish gtm to crates.io.
#
# gtmd has been moved to its own repository and is published from there.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

VERSION="$(grep -m1 '^version = ' Cargo.toml | sed 's/^version = "\(.*\)"/\1/')"
CRATES=(gtm)

DRY_RUN=""
for arg in "$@"; do
  case "$arg" in
    --dry-run) DRY_RUN="--dry-run" ;;
    *)
      echo "Error: unknown argument '$arg'. Usage: $0 [--dry-run]" >&2
      exit 1
      ;;
  esac
done

# (gtmd moved to its own repository)

echo "Publishing ${CRATES[*]} v${VERSION}..."

if [ -n "${DRY_RUN}" ]; then
  echo "Dry run — verifying packaging, no uploads."
  for c in "${CRATES[@]}"; do
    echo "  registry: $(cargo search "${c}" --limit 1 2>/dev/null | head -1)"
  done
fi

for crate in "${CRATES[@]}"; do
  published=0
  for attempt in 1 2 3 4 5 6; do
    set +e
    # No `--locked`: the lockfile in git is only a record for builds; getting
    # it byte-exact by hand is what publish needs to not be blocked on, and
    # cargo regenerates it from the manifests on the runner.
    out="$(cargo publish ${DRY_RUN} -p "${crate}" 2>&1)"
    status=$?
    set -e
    if [ "${status}" -eq 0 ]; then
      echo "   ✓ ${crate} published (v${VERSION})"
      published=1
      break
    fi
    if grep -q "already exists" <<<"${out}"; then
      if [ -n "${DRY_RUN}" ]; then
        # A dry run asks the registry whether the version is free and reports
        # "already exists" for one that is taken — which is the normal state
        # between a release and the next bump, and not a packaging failure.
        echo "   ✓ ${crate} v${VERSION} packages (version already on crates.io)"
      else
        echo "   ✓ ${crate} v${VERSION} already published, skipping"
      fi
      published=1
      break
    fi
    if grep -q "failed to select a version for the requirement" <<<"${out}"; then
      echo "   · ${crate}: index propagation pending; retrying in 30 s (${attempt}/6)..."
      sleep 30
      continue
    fi
    echo "${out}" >&2
    exit 1
  done
  if [ "${published}" -ne 1 ]; then
    echo "${crate} v${VERSION}: not published after 6 attempts" >&2
    exit 1
  fi
done