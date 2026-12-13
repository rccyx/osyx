FROM debian:trixie

RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        ca-certificates curl git python3 python3-pip python3-rich sudo \
    && useradd --create-home --shell /bin/bash builder \
    && printf 'builder ALL=(ALL) NOPASSWD: ALL\n' > /etc/sudoers.d/builder \
    && chmod 0440 /etc/sudoers.d/builder \
    && rm -rf /var/lib/apt/lists/*

COPY internals/tui/pyproject.toml /tmp/tui/
COPY internals/tui/src /tmp/tui/src
RUN python3 -m pip install --break-system-packages --no-deps --no-cache-dir /tmp/tui \
    && rm -rf /tmp/tui

COPY builders /workspace/builders
WORKDIR /workspace
USER builder
ENV BUILDER_JOBS=2 PYTHONDONTWRITEBYTECODE=1
# CI keeps one container alive per job and runs each integration stage in it
# with docker exec, see builders/images/trixie/integration.py
CMD ["sleep", "infinity"]
