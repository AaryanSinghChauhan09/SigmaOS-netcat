# SigmaOS-netcat

SigmaOS network diagnostics tool inspired by netcat.

## Overview
Provides TCP/UDP socket connections, port listening, and data transfer capabilities for network troubleshooting and testing.

## Features
- TCP client and server modes
- Configurable host and port
- Async/await with tokio
- Data transfer support
- Verbose logging

## Usage

```bash
sigmaos-netcat listen <port>           # Listen on port
sigmaos-netcat connect <host> <port>  # Connect to host:port
sigmaos-netcat status                # Show scanner status
```

## Build & Test

```sh
cargo build
cargo test
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-nmap](https://github.com/AaryanSinghChauhan09/SigmaOS-nmap) — Network scanning
- [SigmaOS-pf-firewall](https://github.com/AaryanSinghChauhan09/SigmaOS-pf-firewall) — Firewall management
- [SigmaOS-network-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-network-manager) — Network management
