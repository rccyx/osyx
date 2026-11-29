FROM debian:trixie

RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends ca-certificates git python3 python3-pip python3-rich \
    && useradd --create-home --shell /bin/bash smoke \
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/*

COPY internals/tui/pyproject.toml /tmp/tui/
COPY internals/tui/src /tmp/tui/src
RUN python3 -m pip install --break-system-packages --no-deps --no-cache-dir /tmp/tui \
    && rm -rf /tmp/tui

WORKDIR /workspace
