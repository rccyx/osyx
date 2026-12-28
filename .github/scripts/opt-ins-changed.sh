#!/usr/bin/env bash
# prints the opt-in blocks that changed since a commit, or all of them without one
set -euo pipefail

base=${1:-}
opt_ins=home/.config/osyx/provisioning/blocks

picked=()
# blocks installs some of them itself, so a change there tests them all
if [[ -n "$base" ]] && ! git diff --quiet "$base" HEAD -- packages/blocks/blocks; then
    base=
fi

for folder in "$opt_ins"/*/*/; do
    folder=${folder%/}
    if [[ -z "$base" ]] || ! git diff --quiet "$base" HEAD -- "$folder" ":(exclude)$folder/*.md"; then
        picked+=("${folder#"$opt_ins"/}")
    fi
done
echo "${picked[*]}"
