#!/usr/bin/env bash
set -euo pipefail

CRATES=(
  "animateicons-core"
  "animateicons-tiny-skia"
  "animateicons-egui"
  "animateicons-iced"
  "animateicons-slint"
  "animateicons-gtk4"
  "animateicons"
  "animateicons-mcp"
)

usage() {
  cat <<'EOF'
Usage: tools/publish_crates.sh [--check | --publish]

  --check    Verify packaging for all workspace crates in topological order
             via `cargo package --list --allow-dirty --offline`.
  --publish  Publish all workspace crates to crates.io in topological order
             via `cargo publish -p <crate>`.
EOF
}

if [[ $# -ne 1 ]]; then
  usage
  exit 1
fi

MODE="$1"

case "$MODE" in
  --check)
    for crate in "${CRATES[@]}"; do
      echo "==> Checking package contents for ${crate}"
      cargo package -p "${crate}" --list --allow-dirty --offline
    done
    echo "All ${#CRATES[@]} crates passed package check."
    ;;
  --publish)
    for idx in "${!CRATES[@]}"; do
      crate="${CRATES[$idx]}"
      echo "==> Publishing ${crate} ($((idx + 1))/${#CRATES[@]})"
      cargo publish -p "${crate}"
      if [[ $((idx + 1)) -lt ${#CRATES[@]} ]]; then
        echo "Waiting 20s for crates.io index propagation..."
        sleep 20
      fi
    done
    echo "All ${#CRATES[@]} crates published."
    ;;
  -h|--help)
    usage
    ;;
  *)
    echo "Unknown option: ${MODE}" >&2
    usage >&2
    exit 1
    ;;
esac
