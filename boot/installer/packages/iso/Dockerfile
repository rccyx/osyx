ARG BASE
FROM ${BASE}
ARG DEBIAN_FRONTEND=noninteractive

COPY deps-debian.txt /tmp/deps-debian.txt
RUN apt-get update \
    && grep -v -e '^#' -e '^$' /tmp/deps-debian.txt \
    | xargs apt-get install -y --no-install-recommends \
        live-build squashfs-tools xorriso \
    && rm -rf /var/lib/apt/lists/* /tmp/deps-debian.txt
