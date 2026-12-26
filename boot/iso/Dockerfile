ARG BASE
FROM ${BASE}
ARG PACKAGES
ARG DEBIAN_FRONTEND=noninteractive

RUN apt-get update \
    && apt-get install -y --no-install-recommends $PACKAGES \
        live-build squashfs-tools xorriso \
    && rm -rf /var/lib/apt/lists/*
