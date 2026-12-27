# dkr

Docker console for Linux. Inventory, logs, and shells use the Docker Engine API through Bollard. Compose update uses the Docker Compose plugin and connects it to the same Unix socket.

```sh
blocks install ~/.config/osyx/provisioning/blocks/containers
dkr --host unix:///run/user/1000/docker.sock
```