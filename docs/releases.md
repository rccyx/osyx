# Releases

Every OSyx ISO is built by GitHub Actions from a public commit on `main`. I never build one on my machine and upload it, and there's a command below that proves it.

## Names

A release is called something like `OSyx Melville 2026.12.26`.

The date is the version. It's the day of the commit the ISO was built from, in UTC. There's no `0.17.1` here, because a number like that tells nobody anything, and I'd have to remember to bump it.

Melville is the codename. It marks an era, and a new era starts when the whole base underneath moves, about every two years. A new date means an update, a new name means a big move.

The names are film directors:

| Name | Films |
| --- | --- |
| Melville | Le Samourai, Un flic, Le Deuxieme Souffle |
| Curtiz | Casablanca, Mildred Pierce, Angels with Dirty Faces |
| Duvivier | Pepe le Moko, Panique, Voici le temps des assassins |
| Friedkin | The French Connection, Sorcerer, To Live and Die in L.A. |

Melville is the current one. The name lives in `brand/CODENAME` and I change it by hand. `brand/version` prints the date.

## Philosophy

The base stays stable. Everything on top moves fast, and it can break.

There's no release calendar. I release when there's something worth releasing, one a day at most. If I get one wrong and fix it the same day, the fix replaces it under the same date.

## How one gets made

1. A change lands on `main`.
2. CI runs every check and builds both ISOs, `amd64` for x86_64 and `arm64` for aarch64. A change to the docs alone builds nothing.
3. Once everything is green, the release waits for me. Only I can approve it, and only from `main`.
4. I approve it. CI signs the two ISOs it already built and pushes them to the release page with their checksums. Nothing gets built a second time.

A newer merge replaces a release that's still waiting. One that waits more than 30 days expires, and CI has to run again.

The ISO also carries the commit it was built from, and that's what it installs.

## Verifying an ISO

This needs a recent [GitHub CLI](https://cli.github.com):

```bash
gh attestation verify osyx-amd64.iso --repo rccyx/osyx \
    --source-ref refs/heads/main --deny-self-hosted-runners
```

On ARM the file is `osyx-arm64.iso`.

It passes only if all of this is true:

- The file is byte for byte the one CI signed.
- It was signed by a workflow in `rccyx/osyx`.
- It came from `main`. An ISO from any other branch fails.
- It was signed on a runner GitHub hosts. A runner on somebody's own computer, mine included, fails.

If I built an ISO at home and uploaded it, it fails. If somebody swapped the file on the release page, it fails.

This is the same idea as npm provenance. GitHub vouches for the job that signs, the signature goes through [Sigstore](https://www.sigstore.dev), and it lands in a public log. There's no signing key on my laptop to steal.

The signature proves where the file came from. What the code does is in the commit, and every release links to its commit and its CI run, so anybody can read both.

The `.sha256` file next to each ISO is only good for catching a broken download:

```bash
sha256sum -c osyx-amd64.iso.sha256
```
