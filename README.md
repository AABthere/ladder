# Ladder

**A collection of useful tools for Linux, built to make everyday tasks easier.**

Ladder is a Rust-based command-line utility designed to simplify common Linux operations through a unified interface.

Instead of remembering multiple commands and their arguments, Ladder aims to provide simple shortcuts for everyday tasks — from package management to Git operations.

> Work in progress — Ladder is actively being developed.

## Features

- **Linux distribution detection** — identifies the current distribution using `/etc/os-release`.
- **Package management** — provides distribution-aware update operations.
- **Git shortcuts** — an interactive interface for common Git operations.
- **Rust-powered** — built with Rust for speed and reliability.

## Supported distributions

Ladder currently recognizes these distributions and families:

- Arch Linux
- Debian
- Fedora
- openSUSE
- Alpine Linux
- Void Linux
- Gentoo
- NixOS
- Slackware
- Omarchy

Unknown distributions can fall back to manual selection.

## Getting started

### Requirements

- Rust and Cargo
- Git (for Git features)
- A supported Linux distribution

### Build from source

Clone the repository:

```bash
git clone <repository-url>
cd ladder
```

Build the project:

```bash
cargo build --release
```

Run Ladder:

```bash
cargo run
```

## Commands

### General

| Command | Description |
|---|---|
| `help` | Display available commands |
| `update` | Update system packages |
| `update <package>` | Update a specified package |

### Git

Launch the interactive Git interface:

```bash
cargo run -- git
```

| Key | Action |
|---|---|
| `a` | Stage all changes |
| `c` | Commit |
| `p` | Pull |
| `P` | Push |
| `R` | Restore a file |
| `t` | Create a tag |
| `s` | Show status |
| `h` | Show commit history |
| `b` | List branches |
| `n` | Create a branch |
| `S` | Switch branches |
| `f` | Fetch |
| `r` | Show remotes |
| `d` | Show differences |
| `i` | Initialize repository |
| `x` | Clone repository |
| `q` | Quit |

## Built with

- [Rust](https://www.rust-lang.org/)
- [Crossterm](https://crates.io/crates/crossterm)
- Git

## Project status

Ladder is currently under development. Features, commands, and supported distributions may change as the project evolves.

## Philosophy

Tools should make complicated tasks easier, not add another layer of complexity.

Ladder is built around that idea: practical tools, a straightforward interface, and a focus on making Linux more convenient.

---

**Ladder** — Make your way easier.