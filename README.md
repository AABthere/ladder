# Ladder

**Your Linux tasks, made easier.**

Ladder is a Rust-powered command-line utility designed to make common Linux tasks easier through a unified interface.

Instead of remembering different commands for different package managers, Ladder provides a simple way to install packages, update your system, and perform Git operations.

## Features

- **Automatic Linux distribution detection** using `/etc/os-release`.
- **Package management** across multiple Linux distribution families.
- **System updates** through the appropriate package manager.
- **Interactive Git interface** with keyboard shortcuts.
- **Colored terminal output** for a clearer experience.

## Supported Linux Distributions

Ladder currently recognizes the following distributions:

| Distribution | Package Manager |
|---|---|
| Arch Linux | pacman |
| Omarchy | pacman / Omarchy updater |
| Debian | APT |
| Fedora | DNF |
| openSUSE / SUSE | Zypper |
| Alpine Linux | APK |
| Void Linux | XBPS |
| Gentoo | Portage |
| NixOS | Nix |
| Slackware | Slackpkg |

Some distributions have limited functionality. Nix and Slackware package installation currently display guidance instead of executing an installation.

Ladder can also recognize certain distributions based on their distribution family through `ID_LIKE`.

## Getting Started

Clone the repository:

```bash
git clone https://github.com/dadmehrnaseri/ladder.git
cd ladder
```

Build the project:

```bash
cargo build --release
```

Run the compiled application:

```bash
./target/release/ladder
```

## Commands

### Help

Display available commands and usage information.

```bash
ladder help
```

### Install

Install one or more packages.

```bash
ladder install firefox
```

You can install multiple packages in one command:

```bash
ladder install firefox vlc git
```

### Update

Update your entire system using its corresponding package manager.

```bash
ladder update
```

### Git

Open Ladder's interactive Git interface.

```bash
ladder git
```

## Interactive Git Interface

Ladder includes a keyboard-driven interface for common Git operations.

| Key | Action |
|---|---|
| `a` | Add |
| `c` | Commit |
| `p` | Pull |
| `P` | Push |
| `R` | Restore |
| `t` | Tag |
| `s` | Status |
| `h` | History |
| `b` | Branches |
| `n` | New branch |
| `S` | Switch branch |
| `f` | Fetch |
| `r` | Remotes |
| `d` | Differences |
| `i` | Initialize repository |
| `x` | Clone repository |
| `q` | Quit |

Some operations, such as committing, restoring, creating branches, and cloning, ask for additional input.

**Note:** Restore can discard uncommitted changes to the selected path. Use it carefully.

## Requirements

- Linux
- Rust and Cargo (for building from source)
- Git (for Git operations)
- Appropriate package manager for your distribution
- `sudo` access where required

## Built With

- [Rust](https://www.rust-lang.org/)
- [Crossterm](https://crates.io/crates/crossterm)

## Project Structure

```text
Ladder/
├── src/
│   ├── main.rs
│   ├── distro.rs
│   ├── help.rs
│   ├── pack.rs
│   └── git.rs
└── Cargo.toml
```

## License

Add your project's chosen license here.

---

**Ladder — Make your way easier.**