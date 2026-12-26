ARG BASE
FROM ${BASE}
ARG DEBIAN_FRONTEND=noninteractive

COPY packages.deb /tmp/packages.deb
RUN apt-get update \
    && grep -v -e '^#' -e '^$' /tmp/packages.deb \
    | xargs apt-get install -y --no-install-recommends \
        live-build squashfs-tools xorriso \
    && rm -rf /var/lib/apt/lists/* /tmp/packages.deb
