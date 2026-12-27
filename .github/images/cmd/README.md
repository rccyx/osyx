# Integration image

`just ti` runs the bucket integration tests against a checksum-pinned open-source MinIO server inside an x86_64 Rust 1.95 / Debian trixie container.

MinIO runs on loopback inside the container. No ports, source directories, credentials or Docker socket are mounted from the host. The image fetches dependencies using `Cargo.lock`; the tests run with external networking disabled. Test data and build output disappear when the container exits.

The `integration` job in `on-workflow-call-cmd.yml` runs `just ti` in CI.
