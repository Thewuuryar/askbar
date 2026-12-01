#!/bin/sh
# Run visual regression tests (admin pages and popup) inside the pinned Playwright Docker image.
# Usage: scripts/visual.sh [--update]
#   --update  Update baselines instead of comparing against them.
set -e

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
IMAGE="mcr.microsoft.com/playwright@sha256:9beb546099e11f52d62e505537914870e01a67e0e6b00ae41da4775324e73dbe"

case "$1" in
  --update) CMD="npx playwright test --config tests/visual/playwright.config.js --update-snapshots" ;;
  ""|*)     CMD="npx playwright test --config tests/visual/playwright.config.js" ;;
esac

docker run --rm \
  --user "$(id -u):$(id -g)" \
  -e HOME=/tmp \
  -v "$ROOT:/workspace" \
  -w /workspace \
  "$IMAGE" \
  $CMD
