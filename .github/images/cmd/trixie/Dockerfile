FROM rust:1.95.0-trixie@sha256:f49565f188ee00bc2a18dd418183f2c5f23ef7d6e691890517ed341a598f67c3

RUN apt-get update && apt-get install -y --no-install-recommends \
    bsdutils cmake curl && \
    rm -rf /var/lib/apt/lists/*

ADD --chmod=0755 --checksum=sha256:7c5bd8512c6e966455b1d198209358b2d191c77a83ab377c4073281065fb855f \
    https://github.com/minio/minio/releases/download/RELEASE.2025-09-07T16-13-09Z/minio.linux-amd64.RELEASE.2025-09-07T16-13-09Z \
    /usr/local/bin/minio

COPY --from=scripts run test /scripts/
WORKDIR /workspace
COPY . .
RUN cargo fetch --locked

ENV CARGO_NET_OFFLINE=true
ENV CARGO_BUILD_JOBS=2

ENTRYPOINT ["bash", "/scripts/run"]
CMD ["bash", "/scripts/test"]
