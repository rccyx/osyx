FROM debian:trixie

RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        dbus git libpam-systemd sudo systemd-sysv \
    && useradd --create-home --uid 1000 --shell /bin/bash smoke \
    && echo 'smoke ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/smoke \
    && chmod 0440 /etc/sudoers.d/smoke \
    && echo 'Defaults:smoke env_keep += "DEBIAN_FRONTEND"' >> /etc/sudoers.d/smoke \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspace
RUN chown smoke:smoke /workspace

ENV container=docker
STOPSIGNAL SIGRTMIN+3
CMD ["/sbin/init"]
