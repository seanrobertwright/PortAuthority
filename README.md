# PortManager (PortAuthority)

A developer tool that **allocates, tracks, and reserves host ports** for local development—especially for **Docker/Compose repos**—using **category-to-range policies**.

## Quick Start

```bash
# Initialize port management for your project
portmgr init

# Allocate conflict-free ports
portmgr alloc

# Generate Docker Compose override
portmgr apply compose

# View your service URLs
portmgr summary

# Start your services
docker-compose up
```

## Features

- **Policy-based allocation**: Assigns ports by category (DB: 3000-3999, Frontend: 4000-4999, API: 5000-5999, Tools: 6000-6999)
- **Conflict detection**: Scans system and Docker ports to avoid collisions
- **Docker Compose integration**: Generates override files automatically
- **Service detection**: Automatically categorizes services from compose files
- **Persistent registry**: Tracks allocations across sessions

## Commands

- `portmgr init` - Initialize port management for current repository
- `portmgr scan` - Scan for ports currently in use
- `portmgr alloc` - Allocate ports based on policy
- `portmgr apply compose` - Apply port configuration to Docker Compose
- `portmgr summary` - Show summary with clickable URLs
- `portmgr try <repo-url>` - Try a GitHub repository (coming soon)

## How It Works

1. **Detection**: Scans your docker-compose files and detects services
2. **Categorization**: Assigns categories based on service names and ports
3. **Allocation**: Finds available ports in category ranges, avoiding conflicts
4. **Integration**: Generates `docker-compose.override.yml` and `.env.portmgr`

## Configuration

PortManager creates a config file at `~/.portmgr/config.yml` with default port ranges:

```yaml
categories:
  db:
    range_start: 3000
    range_end: 3999
    preferred_ports: [3306, 3432, 3379]
  frontend:
    range_start: 4000
    range_end: 4999
    preferred_ports: [4000, 4173, 4200]
  api:
    range_start: 5000
    range_end: 5999
    preferred_ports: [5000, 5001, 5173]
  tools:
    range_start: 6000
    range_end: 6999
    preferred_ports: [6379, 6380]
```

## Example Output

After running the commands, you'll get:

**docker-compose.override.yml**:
```yaml
services:
  web:
    ports:
    - 4173:80
  api:
    ports:
    - 5000:8000
  db:
    ports:
    - 3432:5432
```

**Service URLs**:
- web -> http://localhost:4173
- api -> http://localhost:5000
- db -> http://localhost:3432

## Building

```bash
cargo build --release
```

The binary will be available at `target/release/portmgr.exe` (Windows) or `target/release/portmgr` (Unix).
