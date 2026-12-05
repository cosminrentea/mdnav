# Command reference

Updated: 2026-12-05

Run `mdnav --help` or `mdnav <command> --help` for the installed version's options. This reference describes the repository's 0.4.0 source.

## Global options and output

Updated: 2026-12-05

- `-f, --format human|agent|json` selects an output format. Without it, `mdnav` selects `human` for a terminal and `agent` otherwise.
- `-h, --help` and `-V, --version` print help and version information.
- `--all-files` includes `AGENTS.md`, `CLAUDE.md`, `CLAUDE.local.md`, and `README.md` in directory scans; without it they are skipped (see below).
- `--strict` makes problems with a single file or frontmatter block errors. Without it, a frontmatter block that is not a YAML mapping prints `mdnav: warning: <path>:<line>: invalid frontmatter ignored: <reason>` (its fields are dropped), and a file or directory entry that a directory scan cannot read prints `mdnav: warning: skipping <path>: <reason>`; processing and the exit code are unaffected. An empty frontmatter block is not a problem. With `--strict` the first such problem, in file order, is an error (`invalid_frontmatter` or `io`, exit 2) and nothing is printed to stdout.

### Exit codes and errors

Updated: 2026-12-05

Exit codes follow `grep`: `0` means something was found or the report succeeded, `1` means nothing was found, and `2` means an error (usage errors from the argument parser also exit 2). When nothing is found, stderr holds exactly one line, `mdnav: no match: <detail>`, and stdout is empty (except `map`, `fm <dir>` and `toc <dir>` on a directory without Markdown files, which still print their empty report in the human and agent formats; with `-f json` stdout is empty there too). `links --check` and `links --broken` also exit 1 when at least one local target is broken; their totals line is unchanged and no extra line is printed. Errors print `mdnav: error[<code>]: <message>` plus one `  caused by: <source>` line per underlying error, without colors or blank lines. Codes: `file_not_found`, `io`, `line_out_of_range`, `not_a_directory`, `invalid_frontmatter` (only with `--strict`). A missing path is `file_not_found`; a path that cannot be read, such as a directory given to `sec`, is `io`; `map` and `stats` given a file are `not_a_directory`.

For supported commands, agent output can contain `[file:offset,limit]`: `offset` is a 1-based line number and `limit` is a line count. Signatures can include table, code, list, word, and link counts. `--format json` prints one envelope for every command (see [JSON output](#json-output)).

## Outline and extract

Updated: 2026-12-05

- `mdnav toc <path> [pattern]` outlines a file or indexes a directory. The optional pattern matches headings case-insensitively; for directories it also matches relative paths. A file with no headings, or no matching headings, exits 1 (nothing found).
- `mdnav sec <file> <pattern>...` prints all sections whose headings contain each pattern, case-insensitively. A parent section includes nested sections. Multiple patterns can produce duplicate content. An unmatched pattern warns if others match; no matches exits 1. Despite the help text, directory input is not supported by this implementation.
- `mdnav at <file> <line> [level]` prints the innermost section containing a 1-based line. `level` climbs to enclosing headings, capped at the outermost heading. A line before the first heading exits 1 (nothing found); a line past the end of the file is an error.

## Query a directory

Updated: 2026-12-05

- `mdnav find <dir> [filters]` finds matching sections. Combine `-t, --type <value>`, `--topic <value>`, `-H, --heading <pattern>`, `--has-table`, `--has-code <language>`, and `--newer-than <YYYY-MM-DD>`. Filters combine with AND. Type matches exactly, topic and heading match substrings, all case-insensitively. The date uses the file's modification time, compared inclusively at UTC midnight. `--newer-than` takes exactly `YYYY-MM-DD` (four-digit year, two-digit month and day, zero-padded); any other shape or an invalid date is a usage error (exit code 2).
- `mdnav agg <dir> [-H <pattern>] [-t <type>] [--topic <topic>] [--budget <lines>]` prints matching sections, newest files first, then shorter sections first. The default budget is 500 content lines. The first matching section is emitted even if it exceeds the budget; subsequent sections stop at the first one that would exceed it.
- `mdnav map <dir>` summarizes recent files, directory structure, topics, and content features. Recent means modified in the last three days.
- `mdnav stats <dir>` reports file and line counts, frontmatter coverage, types, content features, and heading depth.

These directory commands, directory `toc`, and directory `fm` use ignore-aware traversal, follow symlinks, and exclude files named `README.md`, `AGENTS.md`, `CLAUDE.md`, and `CLAUDE.local.md` unless `--all-files` is given. Naming such a file directly (`mdnav toc README.md`) always reads it.

## Links and frontmatter

Updated: 2026-12-05

- `mdnav links <path> [--check | --broken]` lists the inline, reference, collapsed, and shortcut links in a file's Markdown body, with the destination alone as the target (no title or angle brackets). Images, autolinks (`<https://...>`), and links inside code or frontmatter are not reported (see issue #11). `--check` tests whether local target paths exist; `--broken` implies checking and prints only broken local targets. HTTP, HTTPS, and mail links are labeled external, not fetched. Anchor fragments are not validated, and plain `links` exits 0 even when targets are broken, while `--check` and `--broken` exit 1 when at least one local target is broken. Directory scans use the exclusions above.
- `mdnav parts <file> [--filter key=value]` lists entries in a multi-frontmatter document. The filter compares the selected frontmatter value case-insensitively.
- `mdnav fm <path>` prints frontmatter fields for a file or coverage for a directory. `--list-values <field>` lists unique values. `mdnav` is read-only and never writes files. Directory `fm` scans use the same filename exclusions as the other directory commands.

## JSON output

Updated: 2026-11-02

`-f json` prints exactly one line per invocation: a compact JSON object with the keys `command` (the subcommand name), `items` (an array of objects) and `summary` (an object), followed by a newline. Every command has this shape, including `map`, `stats` and `fm`. This replaces the earlier per-command shapes (pretty objects for `toc`, `sec`, `at`, one object per line for `find`, `parts`, `links`, an array for `agg`, and no JSON for `map`, `stats`, `fm`). The human and agent formats, stderr and exit codes are unchanged.

- Every `path` is the path as you can pass it to the next command: the argument you typed, joined with the file's place below it (`toc fixtures` gives `fixtures/service-doc.md`; `at fixtures/x.md 3` gives `fixtures/x.md`). A leading `./` is dropped (`toc .` gives `a.md`, `toc ./docs` gives `docs/a.md`), an absolute argument stays absolute, and a `summary.path` for the current directory is `.`. In `links` the former `file` field is now `path`.
- Nothing found (exit 1) and errors (exit 2) print nothing to stdout; stderr is as before. This includes `toc`, `map` and `fm` on a directory without Markdown files, which print an empty report in the other formats. `links --check` and `links --broken` with a broken local target exit 1 and still print the full envelope.
- Counts that stderr also prints (files matched, links total, entries shown, sections emitted) are in `summary`.

| Command | `items` | `summary` |
|---|---|---|
| `toc <file>` | per section: `path`, `title`, `level`, `offset`, `limit`, `features` | `sections` |
| `toc <dir>` | per file: `path`, `total_lines`, `byte_size`, `first_heading`, `sub_headings` (`title`, `level`, `offset`, `limit`) | `files` |
| `sec` | per matched section: `path`, `title`, `offset`, `limit`, `content` | `matches`, `unmatched` (the patterns, as typed, that matched nothing) |
| `at` | one: `path`, `breadcrumb`, `title`, `level`, `offset`, `limit`, `features`, `content` | empty object |
| `find` | per file: `path`, `total_lines`, `byte_size`, `sections` (`title`, `level`, `offset`, `limit`) | `files_matched` |
| `links` | per link: `path`, `line`, `target`, `kind`, `status` (`OK`, `BROKEN`, `External`, or `""` when not checked) | `total`, `broken` (`null` when not checked) |
| `parts` | per entry: `path`, `index`, `offset`, `limit`, `frontmatter` (object), `headings` (titles) | `shown`, `total` |
| `agg` | per section: `path`, `title`, `offset`, `limit`, `content` | `sections_emitted`, `lines`, `truncated_sections`, `truncated_lines` (0 when nothing was cut) |
| `map` | per recent file: `path`, `total_lines`, `topic` (or `null`), `headings` | `path`, `files`, `total_lines`, `with_tables`, `with_code`, `structure` (`dir`, `files`, `with_frontmatter`, `fields`), `top_topics` (`topic`, `count`) |
| `stats` | none | `path`, `files`, `total_lines`, `total_bytes`, `with_frontmatter`, `types` (`type`, `count`), `with_tables`, `with_code`, `with_lists`, `avg_sections`, `max_depth` |
| `fm <file>` | per field: `key`, `value` | `path`, `fields` |
| `fm <dir>` | none | `path`, `files`, `with_frontmatter` |
| `fm --list-values <field>` | per distinct value: `value` | `field`, `unique_values` |

`features` is an object: `has_table`, `has_code_block`, `code_languages`, `has_list`, `list_item_count`, `link_count`, `word_count`. Object keys are sorted alphabetically. `parts` leaves `weight`, `weight-reason` and `agent` out of `frontmatter`, as it does in the other formats.

Frontmatter values (`fm` `value`, `parts` `frontmatter`) are converted from YAML: strings, numbers, booleans, null, sequences and mappings map to their JSON counterparts. A mapping key that is not a string is written as `fm` writes the same value in the other formats: `1`, `true`, `null`, a flow sequence such as `[1, 2]`, or YAML text such as `x: 1`; if two keys of one mapping give the same text, the later one wins. A float that is not finite (`.inf`, `-.inf`, `.nan`) is `null`. A tagged value (`!custom x`) is the text `fm` shows (`"!custom x"`). An integer beyond the 64-bit range makes the whole frontmatter block invalid, so it is ignored with a warning (or an error with `--strict`) and never reaches the JSON.
