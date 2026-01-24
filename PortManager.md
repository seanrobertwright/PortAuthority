# PortManager — Proposal

## What you’re building
A developer tool that **allocates, tracks, and (optionally) reserves host ports** for local development—especially for **Docker/Compose repos**—using **category-to-range policies** (e.g., DB 3000–3999, Frontend 4000–4999, APIs 5000–5999, Tools 6000–6999).

The product goal: **clone a repo, run one command, and get conflict-free URLs** without manually editing random ports.

## Can this be done?
Yes.
- Detecting what ports are in use is straightforward.
- Making allocations predictable is straightforward.
- True “reservation” is only guaranteed if something **binds** to the port (so an optional daemon that holds sockets is the robust path).
- Docker/Compose integration is practical via **.env substitution** or generated **docker-compose.override.yml**.

## Why it matters (problem)
- Port collisions across repos and stacks waste time.
- Defaults (3000/5173/8080/5432/6379) collide constantly.
- Hardcoded ports leak into scripts and configs.

## Core concept
PortManager = **Policy + Registry + Integrations**

1) **Policy**: map categories → port ranges + preferences
2) **Registry**: store (project, service) → (host ports) + metadata
3) **Integrations**: Compose override/env generation + “try GitHub repo” bootstrap

## MVP features
### 1) Policy-based allocation
- Config file: `~/.portmgr/config.yml`
- Example:
  - db: 3000–3999
  - frontend: 4000–4999
  - api: 5000–5999
  - tools: 6000–6999
- Allocator picks the first free port in the category range.

### 2) Local registry
SQLite DB storing:
- projects (name, path, git remote)
- services (category, container port, protocol, tags)
- allocations (host port, status, timestamp)

### 3) Docker Compose integration
Two strong options:
- **Generate `.env.portmgr`** (Compose variable substitution)
- **Generate `docker-compose.override.yml`** (kept out of git)

Example override:
```yaml
services:
  web:
    ports:
      - "${PORTMGR_WEB:-4123}:3000"
  api:
    ports:
      - "${PORTMGR_API:-5388}:8000"
  db:
    ports:
      - "${PORTMGR_DB:-3122}:5432"
```

### 4) Repo bootstrap
`portmgr init` scans the repo for:
- Compose files
- common dev servers (Next/Vite/React)
- common APIs (uvicorn/flask/fastapi)
- common DBs (postgres/redis/mongo)
Then it assigns categories automatically and saves them.

### 5) Nice CLI ergonomics
- `portmgr scan` → show ports in use (host + docker)
- `portmgr alloc` → allocate ports by policy
- `portmgr apply compose` → write override/env
- `portmgr summary` → print clickable localhost URLs

## v1 features (where it gets spicy)
### 1) Leases + hard reservations (optional daemon)
- Soft reservation: registry-only
- Hard reservation: background daemon binds sockets to allocated ports (with TTL)

### 2) “Try GitHub” mode
```bash
portmgr try https://github.com/user/repo
```
- clone to temp dir
- init + alloc + apply
- run compose / print URLs

### 3) Team sharing
- export/import mappings (commit a `ports.json`)
- teammates get consistent ports or conflict-resolved equivalents

### 4) Profiles
- `work`, `home`, `microservices`, etc.

## Differentiators (how you beat “basic port tools”)
Plenty of tools can “check ports” and “kill processes.” The edge is:
1) **Compose-first**: automatically generate the right override/env
2) **Repo-aware**: detect services + categorize by stack
3) **GitHub tryout**: one command to run random repos conflict-free
4) **Policy ranges**: predictable, human-friendly port neighborhoods

## Risks & mitigations
- **Cross-platform process detection**: start best-effort; improve per OS.
- **Reservations interfering with apps**: default to soft reservations; hard reservations opt-in.
- **Weird repos**: override generation + fallbacks.

## Suggested implementation stack
- Rust CLI (clap) + SQLite + optional Rust daemon (single-binary feel)
  - GUI later via Tauri (optional)

## Recommended build order
1) policy config + allocator
2) registry
3) compose env/override generation
4) repo init heuristics
5) summary output
Then add daemon + GitHub mode.
