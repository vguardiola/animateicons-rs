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
Usage: tools/publish_crates.sh [--check | --publish [--from <crate>]]

  --check              Verify packaging for all workspace crates in topological order
                       via `cargo package --list --allow-dirty --offline`.
  --publish            Publish all workspace crates to crates.io in topological order.
                       Automatically skips crates whose current version already exists
                       on crates.io.
  --from <crate>       (With --publish) Start publishing from the specified crate.
EOF
}

if [[ $# -lt 1 ]]; then
  usage
  exit 1
fi

MODE="$1"
shift

FROM_CRATE=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --from)
      if [[ $# -lt 2 ]]; then
        echo "Missing crate name after --from" >&2
        exit 1
      fi
      FROM_CRATE="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

case "$MODE" in
  --check)
    for crate in "${CRATES[@]}"; do
      echo "==> Checking package contents for ${crate}"
      cargo package -p "${crate}" --list --allow-dirty --offline
    done
    echo "All ${#CRATES[@]} crates passed package check."
    ;;
  --publish)
    started=true
    if [[ -n "${FROM_CRATE}" ]]; then
      started=false
    fi

    for idx in "${!CRATES[@]}"; do
      crate="${CRATES[$idx]}"
      if [[ "${started}" == false ]]; then
        if [[ "${crate}" == "${FROM_CRATE}" ]]; then
          started=true
        else
          echo "==> Skipping ${crate} (before --from ${FROM_CRATE})"
          continue
        fi
      fi

      echo "==> Publishing ${crate} ($((idx + 1))/${#CRATES[@]})"
      set +e
      output="$(cargo publish -p "${crate}" 2>&1)"
      status=$?
      set -e

      if [[ ${status} -eq 0 ]]; then
        printf '%s\n' "${output}"
        if [[ $((idx + 1)) -lt ${#CRATES[@]} ]]; then
          echo "Waiting 20s for crates.io index propagation..."
          sleep 20
        fi
      elif grep -qiE "already exists on crates\.io|already uploaded" <<< "${output}"; then
        echo "Skipping ${crate} (this version is already published on crates.io)."
      else
        printf '%s\n' "${output}" >&2
        echo "" >&2
        echo "Failed on ${crate}. After resolving the issue (e.g. crates.io rate limit), resume with:" >&2
        echo "  ./tools/publish_crates.sh --publish --from ${crate}" >&2
        exit "${status}"
      fi
    done

    if [[ "${started}" == false ]]; then
      echo "Unknown crate for --from: ${FROM_CRATE}" >&2
      exit 1
    fi

    echo "All ${#CRATES[@]} crates published (or already up to date)."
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
