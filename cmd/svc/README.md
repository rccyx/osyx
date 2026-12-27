# svc

Systemd/journal unit browse and controls.

```sh
just i svc
```

## Commands

```sh
svc
svc --user
svc list
svc list --type timer
svc list --state failed
svc failed
svc timers
svc status docker
svc stats docker
svc deps docker
svc cat docker
svc start docker
svc stop docker
svc restart docker
svc reload docker
svc enable docker --now
svc disable docker --now
svc mask docker
svc unmask docker
svc reset-failed docker
svc daemon-reload
svc logs docker --follow
svc logs --boot=-1
svc logs --priority warning --since "1 hour ago"
svc logs --kernel
svc --user restart reminders
```

## TUI

| Key | Action |
|---|---|
| Tab / ← / → | System, User, Journal |
| ↑ / ↓ / j / k | Select a row |
| Enter | Actions or inspect journal entry |
| a | Start |
| s | Stop |
| r | Restart |
| e / d | Enable / disable |
| l | Journal for selected unit |
| t | Cycle services, timers and sockets |
| f / o | Cycle filter / sort |
| / | Search |
| 1 / 2 / 3 / 4 | Overview, processes, dependencies, unit file |
| PgUp / PgDn | Scroll details |
| p | Pause journal scrolling |
| f (Journal) | Boot, priority, scope and kernel filters |
| e (Journal) | Export buffered journal records as JSON lines |
| Esc | Close popup or clear search |
| q | Quit |
