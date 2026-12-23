#!/usr/bin/env bash
# `cargo update` for the nightly "fresh dependencies" job. A crate for which
# no version is allowed (the locked one is yanked, its successor younger than
# global-min-publish-age) is held at its locked version; the rest is updated.
set -euo pipefail

if cargo update; then
  exit 0
fi

mapfile -t locked < <(
  cargo metadata --format-version 1 --locked |
    jq -r '.packages[] | select(.source != null) | "\(.name)@\(.version)"' |
    tr -d '\r' | sort -u
)
held=' '
for _ in {1..20}; do
  specs=()
  for spec in "${locked[@]}"; do
    [[ "${held}" == *" ${spec%@*} "* ]] || specs+=("${spec}")
  done
  if out="$(cargo update --color never "${specs[@]}" 2>&1)"; then
    echo "${out}"
    echo "::warning title=fresh dependencies::held at the locked version:${held}"
    exit 0
  fi
  crate="$(sed -nE 's/^error: failed to select a version for the requirement `([A-Za-z0-9_-]+) = .*/\1/p' <<<"${out}" | head -n 1)"
  # Any other error, and a crate that did not help to hold, is a failure.
  if [[ -z "${crate}" || "${held}" == *" ${crate} "* ]]; then
    echo "${out}"
    exit 1
  fi
  held+="${crate} "
done
exit 1
