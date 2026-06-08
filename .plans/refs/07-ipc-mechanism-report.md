# IPC Mechanism Analysis: Daemon + Hook Communication

**Date:** 2026-06-08 | **For:** git-graph-view plan §6, §7

---

## Use Cases

| Direction | Pattern | v1 Required? |
|-----------|---------|-------------|
| **Hook → Daemon** | One-way notification: "refresh repo X" | Yes |
| **CLI → Daemon** | Request-response: query cached data | No (v1 CLI runs `git` directly) |

---

## Candidates for Hook → Daemon

### A. Signal File Polling (Recommended for v1)

Hook writes to a well-known file; daemon polls periodically.

```
Hook:  echo "/path/to/repo" > ~/.git-graph/refresh
Daemon: every 1s → check if ~/.git-graph/refresh has new content → read repo path → refresh → truncate
```

| Pro | Con |
|-----|-----|
| ✅ Works on ALL platforms (Windows, Linux, macOS) | ❌ Polling delay (up to 1s latency) |
| ✅ Zero dependencies (just file I/O) | ❌ File contention on rapid repeated signals |
| ✅ Trivial to implement and debug | |
| ✅ No process management (hook just writes a file, doesn't need to find daemon PID) | |
| ✅ Hook script is a simple one-liner: `echo "$PWD" >> ~/.git-graph/queue` | |

### B. Named Pipe (FIFO)

Hook writes to a named pipe; daemon reads from it (blocking).

```
Unix: mkfifo ~/.git-graph/daemon.fifo
      Hook: echo "/repo/path" > ~/.git-graph/daemon.fifo
      Daemon: cat ~/.git-graph/daemon.fifo (blocks until data arrives)

Windows: \\.\pipe\git-graph
      Hook: WriteFile to pipe
      Daemon: ReadFile from pipe
```

| Pro | Con |
|-----|-----|
| ✅ Event-driven, zero polling latency | ❌ Platform differences (Unix FIFO ≠ Windows named pipe) |
| ✅ Efficient (daemon blocks on read) | ❌ Hook blocks if daemon is not running (pipe full) |
| | ❌ Daemon must create and manage pipe lifecycle |
| | ❌ Deadlock risk if both ends hold locks |

### C. Unix Signal (SIGUSR1/2)

Hook sends a signal to the daemon process.

```
Hook: kill -SIGUSR1 $(cat ~/.git-graph/daemon.pid)
Daemon: signal handler → refresh all repos
```

| Pro | Con |
|-----|-----|
| ✅ Instant notification | ❌ **Windows does not support POSIX signals** ❌ |
| ✅ Simple on Unix | ❌ Signal handlers are limited (cannot write to channels, can only set atomic flag) |
| | ❌ Daemon must write PID file; hook must find and read it |
| | ❌ No way to pass which repo to refresh (signal is just a number) |

### D. TCP Localhost Socket

Hook connects to daemon via TCP localhost.

```
Hook: echo "/repo/path" | nc localhost 9876
Daemon: accept connection, read data, refresh
```

| Pro | Con |
|-----|-----|
| ✅ Cross-platform (TCP works everywhere) | ❌ Port conflicts with other apps |
| ✅ Event-driven | ❌ Daemon needs to find an available port |
| ✅ Can pass structured data | ❌ Overengineered for a one-way notification |
| | ❌ Security: any process on localhost can connect |

---

## Decision: Signal File Polling (Option A)

### Rationale

1. **Cross-platform**: File I/O works identically on Windows, Linux, macOS
2. **Simple hook script**: A one-line shell/PowerShell script — no binary needed
3. **No daemon dependency**: Hook doesn't crash if daemon isn't running (file just accumulates)
4. **Debounce naturally**: If multiple commits happen in rapid succession, daemon processes them in one batch
5. **v1 pragmatic**: Low latency requirement (1s polling = good enough for graph refresh)

### Architecture

```
~/.git-graph/
├── config.toml          # Per-user config
├── daemon.pid           # Daemon PID (for status checks)
├── refresh.queue        # Hook→Daemon signal file (newline-separated repo paths)
└── logs/
    └── daemon.log       # Daemon activity log
```

### Hook Script (Linux/macOS)

```sh
#!/bin/sh
# Installed by: git-graph hook install
mkdir -p ~/.git-graph
echo "$(pwd)" >> ~/.git-graph/refresh.queue
```

### Hook Script (Windows PowerShell)

```powershell
# Installed by: git-graph hook install
$dir = (Get-Location).Path
Add-Content "$env:USERPROFILE\.git-graph\refresh.queue" $dir
```

### Daemon Polling Logic (Rust)

```rust
use std::path::PathBuf;
use tokio::time::{interval, Duration};

async fn watch_refresh_queue(config_dir: PathBuf) {
    let queue_path = config_dir.join("refresh.queue");
    let mut timer = interval(Duration::from_secs(1));

    loop {
        timer.tick().await;
        if !queue_path.exists() { continue; }

        let content = tokio::fs::read_to_string(&queue_path).await.unwrap_or_default();
        if content.is_empty() { continue; }

        // Truncate file first (safe: if we crash, we lose the queue, but repos re-refresh on next interval)
        tokio::fs::write(&queue_path, "").await.ok();

        for line in content.lines() {
            let repo_path = line.trim();
            if !repo_path.is_empty() {
                refresh_repo(repo_path).await;
            }
        }
    }
}
```

### Why not Named Pipes / TCP for v1?

Named pipes and TCP add complexity that isn't justified for a v1 notification mechanism:
- Different APIs per platform (named pipe on Windows vs FIFO on Unix)
- Daemon lifecycle management (what if daemon restarts?)
- Hook failure modes (what if pipe is full? what if daemon is down?)

Signal files are boring, reliable, and trivially debuggable. Upgrade to named pipes in v2 if latency becomes an issue.

---

## CLI ↔ Daemon (Deferred to v2)

For v1, CLI commands (`branch status`, `report graph`, etc.) always run `git` directly — no daemon interaction. The daemon only caches graph data for the GUI.

If v2 needs CLI → daemon queries, use **TCP localhost** with a simple JSON protocol:

```json
// Request: {"cmd": "branch_status", "repo": "/path", "args": {"all": true}}
// Response: {"status": "ok", "data": {"branches": [...], "unmerged": [...]}}
```

This is the simplest request-response pattern and works across all platforms.