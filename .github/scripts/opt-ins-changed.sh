#!/usr/bin/env bash
# prints the opt-in blocks that changed since a commit, or all of them without one
set -euo pipefail

base=${1:-}
opt_ins=home/.config/osyx/provisioning/blocks

picked=()
for script in "$opt_ins"/*/*/install; do
    folder=${script%/install}
    if [[ -z "$base" ]] || ! git diff --quiet "$base" HEAD -- "$folder" ":(exclude)$folder/*.md"; then
        picked+=("${folder#"$opt_ins"/}")
    fi
done
echo "${picked[*]}"
