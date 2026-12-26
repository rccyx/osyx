<div align="center">

# **_osyx_**

</div>


> [!IMPORTANT]
> Coming soon...

## Releases

Every ISO is built and signed by GitHub Actions from a public commit on `main`, never on my machine. This proves it:

```bash
gh attestation verify osyx-amd64.iso --repo rccyx/osyx \
    --source-ref refs/heads/main --deny-self-hosted-runners
```

How releases work, what the names mean and what that command checks is in [docs/releases.md](docs/releases.md).

## License

Apache-2.0 © @rccyx
