#!/usr/bin/env bash
# releases the ISOs under the date of this commit.
# usage: release.sh <file>...
set -euo pipefail

version=$(brand/version)
name="OSyx $(<brand/CODENAME) $version"

# one release a day, the last one wins
# But this rarely happens 
if gh release view "$version" >/dev/null 2>&1; then
    gh release delete "$version" --cleanup-tag --yes
fi
repo=$GITHUB_SERVER_URL/$GH_REPO
notes="Built by GitHub Actions from [\`${GITHUB_SHA:0:7}\`]($repo/commit/$GITHUB_SHA) in [this run]($repo/actions/runs/$GITHUB_RUN_ID).

Check a download before booting it.

Intel or AMD:

\`\`\`bash
gh attestation verify osyx-amd64.iso --repo $GH_REPO \\
    --source-ref refs/heads/main --deny-self-hosted-runners
\`\`\`

ARM:

\`\`\`bash
gh attestation verify osyx-arm64.iso --repo $GH_REPO \\
    --source-ref refs/heads/main --deny-self-hosted-runners
\`\`\`"

gh release create "$version" "$@" --target "$GITHUB_SHA" --latest --title "$name" --notes "$notes"
