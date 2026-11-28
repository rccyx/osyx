FROM debian:trixie

RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        ca-certificates curl git python3 sudo \
    && useradd --create-home --shell /bin/bash builder \
    && printf 'builder ALL=(ALL) NOPASSWD: ALL\n' > /etc/sudoers.d/builder \
    && chmod 0440 /etc/sudoers.d/builder \
    && rm -rf /var/lib/apt/lists/*

COPY . /workspace/builders
WORKDIR /workspace
USER builder
ENV BUILDER_JOBS=2 PYTHONDONTWRITEBYTECODE=1
CMD ["python3", "-u", "-m", "builders.images.trixie.integration"]
