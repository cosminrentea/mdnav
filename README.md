# mdnav

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Updated: 2026-12-05

`mdnav` is a read-only Rust CLI that navigates Markdown by structure: headings, sections and links. It helps coding agents and humans inspect document outlines, select sections, and search collections without reading every file in full. Formerly `mdd`.

## Read-only by design

Updated: 2026-12-05

`mdnav` only reads: it never writes to a tree, so it is safe to hand to a coding agent. Symlinks are followed, including ones that lead outside the tree.

- It never creates, modifies, renames or deletes files.
- `fm` only inspects frontmatter. Its write options (`--set`, `--apply`) existed up to 0.2.0 and were removed in 0.3.0.
- Output goes only to stdout and stderr, and it makes no network access.
- Symlinks are followed, so a link that points outside the scanned root is read.
- `links --check` only checks that local targets exist; it never fetches external URLs.

This was checked against the source for the 0.4.0 release: there are no file-write, process or network calls outside tests.

## Install

Updated: 2026-12-05

Install with Homebrew (macOS):

```bash
brew install cosminrentea/tap/mdnav
```

Or install from crates.io with a Rust toolchain:

```bash
cargo install mdnav
```

Or download the macOS arm64 tarball (`mdnav-0.4.0-aarch64-apple-darwin.tar.gz`) from the [latest release](https://github.com/cosminrentea/mdnav/releases/latest).

To build from the repository instead, run `cargo install --git https://github.com/cosminrentea/mdnav --locked`.

Building from source requires Rust 1.88 or newer.

## Quick start

Updated: 2026-12-05

```bash
# Inspect the outline, then read the sections you need.
mdnav toc README.md
mdnav sec README.md "Install" "Commands"

# Find a section containing a 1-based line number.
mdnav at README.md 10

# Explore a collection of Markdown files.
mdnav toc docs/
mdnav find docs/ --has-code bash
```

By default, output is human-readable on a terminal and uses an agent-oriented format when piped. Use `--format human`, `--format agent`, or `--format json` to select a format explicitly. `--format json` prints one `{command, items, summary}` line for every command; see the [JSON output](docs/commands.md#json-output) reference.

## Commands

Updated: 2026-12-05

| Command | Purpose |
| --- | --- |
| `toc` | Outline a file or index a directory. |
| `sec` | Extract sections from a file by heading. |
| `at` | Extract the section containing a line. |
| `find` | Find sections using structural and frontmatter filters. |
| `map` | Summarize a directory. |
| `agg` | Aggregate matching sections within a line budget. |
| `links` | List links and check local targets. |
| `parts` | List or filter entries in a multi-frontmatter file. |
| `fm` | Inspect frontmatter (read-only). |
| `stats` | Summarize directory statistics. |

## Use with coding agents

Updated: 2026-12-05

The rule for agents: for a Markdown file over 50 lines or over 3,000 bytes, run `mdnav toc -f agent` first, then read only the sections needed with `mdnav sec` or a ranged read.

- **Skill**: copy or symlink [`skills/mdnav/`](skills/mdnav/SKILL.md) into your agent's skills directory (for example `~/.claude/skills/`).
- **Claude Code hook**: merge [`hooks/claude/settings.snippet.json`](hooks/claude/settings.snippet.json) into your Claude Code settings. It runs [`hooks/mdnav-read-guard.sh`](hooks/mdnav-read-guard.sh) before each full read of a large Markdown file and points the agent at `mdnav` instead. Set the absolute path to `mdnav-read-guard.sh` in the snippet's `command`; it ships as a placeholder.
- **Copilot hook**: copy [`hooks/copilot/mdnav-read-guard.json`](hooks/copilot/mdnav-read-guard.json) into `.github/hooks/` of your repository, together with [`hooks/mdnav-read-guard.sh`](hooks/mdnav-read-guard.sh).

Caveats:

- The hook needs `jq` and `mdnav` on `PATH`; without either it allows the read. An IDE launched from the GUI may lack Homebrew's `PATH`.
- `cat file.md` through the shell is not intercepted.
- The hook script does not run on Windows.
- Copilot's cloud agent needs the hook on the default branch and `mdnav` installed.
- The hook steers agents and is not a security boundary.

## Documentation

Updated: 2026-10-31

- [Command reference](docs/commands.md)
- [Usage and agent workflows](docs/workflows.md)
- [Architecture and development](docs/architecture.md)

## License

Updated: 2026-10-31

[MIT](LICENSE)
