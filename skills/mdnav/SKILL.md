---
name: mdnav
description: >-
  Read Markdown files by structure with the mdnav CLI instead of loading them whole.
  Use before reading any .md file over 50 lines or 3,000 bytes, after grep or ripgrep
  returns line numbers in a .md file, and when exploring, searching, reviewing or
  summarizing a directory of Markdown notes, docs, READMEs or specs. Gives a heading
  outline with line ranges, prints single sections, and queries files by frontmatter,
  tables, code blocks and links. Read-only.
---

# mdnav: read Markdown by structure

`mdnav` prints a heading outline of a Markdown file with line ranges, so you load only the sections you need. It reads about 40-75% fewer bytes than reading whole files. It is read-only: it never creates, modifies or deletes files, and it makes no network calls.

## The rule

For a `.md` file over 50 lines OR over 3,000 bytes (check with `wc -l -c < FILE`):

1. Run `mdnav toc -f agent FILE`.
2. Pick the sections you need, then read them with either:
   - `mdnav sec FILE "heading"` (substring, case-insensitive; several patterns allowed), or
   - a ranged read of the printed `[file:offset,limit]`: `offset` is the 1-based first line and `limit` the line count, so read lines `offset` to `offset+limit-1` (for a read tool, pass `offset` and `limit` unchanged; `[f:16,8]` is lines 16-23). `sec` prints the same lines, minus the section's trailing blank line.

If `mdnav toc` exits 1 (no headings), the file has no structure: just read the file. If `mdnav` is not installed, read normally.
Files at or below both thresholds: just read them.
Do not re-run `toc` on a file you already outlined; its output does not change. Run `toc` again only after editing the file.

## Outline format

```
$ mdnav toc -f agent docs/guide.md
[docs/guide.md:8,117] ## Setup {lists:4, words:890}
  [docs/guide.md:20,35] ### Install {code:sh, words:240}
  [docs/guide.md:55,50] ### Configure {tables:1, words:380}
[docs/guide.md:125,60] ## Usage {words:600}
```

`[file:offset,limit]` is the 1-based start line and the line count of the section; a parent section includes its descendants. With a single file, the path is printed as you gave it. `{...}` is a content signature (`tables`, `code:<lang>`, `lists`, `words`, `links`). `toc FILE "pattern"` keeps only matching headings.

```
$ mdnav sec docs/guide.md "Configure"      # prints the whole "### Configure" section
```

`sec` exits 1 when no heading matches. Do not paste a whole `toc` line as the pattern; use the heading text.

## After grep: `mdnav at`

When `grep -n` (or `rg -n`) gives a line number in a large `.md` file, get its section instead of guessing a range:

```
$ grep -n 'timeout' docs/guide.md
62:  retry timeout in seconds
$ mdnav at docs/guide.md 62        # innermost section containing line 62
$ mdnav at docs/guide.md 62 1      # one heading level up (wider context)
```

The breadcrumb (`[Setup > Configure]`) goes to stderr in human format. A level past the top caps at the outermost heading. A line before the first heading exits 1; a line past the end of the file is an error (exit 2).

## Directories

Use these instead of reading many files:

| Command | Purpose |
|---|---|
| `mdnav toc DIR [pattern]` | One entry per file with size and top headings; the pattern filters paths and the headings shown |
| `mdnav map DIR` | Overview: recently changed files, structure, frontmatter and link statistics |
| `mdnav find DIR [filters]` | Matching sections across files (locations only) |
| `mdnav agg DIR [filters]` | Matching sections with their content, within `--budget N` lines (default 500) |
| `mdnav fm DIR --list-values FIELD` | Unique values of a frontmatter field |
| `mdnav links PATH [--check\|--broken]` | List links; `--check` and `--broken` verify that local targets exist |

In directory output (`toc`, `map`, `find`, `agg`, `links`) the file path is relative to DIR: join it with DIR before a ranged read (JSON `path` values are already usable as given).

`find` and `agg` filters combine with AND: `-t/--type VALUE` and `--topic VALUE` (frontmatter), `-H/--heading PATTERN`. `find` also takes `--has-table`, `--has-code LANG` and `--newer-than YYYY-MM-DD`.

```
mdnav find notes/ --type reference --has-table
mdnav agg notes/ --heading "Retry" --budget 100
mdnav fm notes/ --list-values type
```

Directory scans skip `README.md`, `AGENTS.md`, `CLAUDE.md` and `CLAUDE.local.md`; add `--all-files` to include them. Naming such a file directly always reads it. `mdnav parts FILE` lists the entries of a file with several frontmatter blocks.

## Formats and exit codes

- `-f human|agent|json` (global flag). Default: `human` on a terminal, `agent` when piped, which is what you see from a tool call.
- `-f json` prints one line per call, `{"command":...,"items":[...],"summary":{...}}`, for every command. Nothing on stdout means exit 1 or 2.
- Exit `0`: found. Exit `1`: nothing found, with one stderr line `mdnav: no match: ...` (`links --check`/`--broken` also exit 1 when a local target is broken). Exit `2`: error, printed as `mdnav: error[<code>]: ...`.
- `mdnav: warning: ...` lines report malformed frontmatter or unreadable files without changing the exit code; `--strict` turns them into exit 2.
