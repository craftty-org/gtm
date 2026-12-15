#!/usr/bin/env bash
# gtmd has moved to its own repository. This script remains as a lightweight
# sanity check that the workspace version is present.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

VERSION="$(grep -m1 '^version = ' Cargo.toml | sed 's/^version = "\(.*\)"/\1/')"
if [ -z "$VERSION" ]; then
  echo "Error: could not read workspace version from Cargo.toml" >&2
  exit 1
fi

echo "crate version: gtm ${VERSION}"
