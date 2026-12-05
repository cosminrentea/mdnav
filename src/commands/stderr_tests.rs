//! The notices each command writes to the injected stderr, with the stdout they accompany.

use std::fs;
use std::path::Path;

use tempfile::TempDir;

use super::*;
use crate::cli::{
    AggArgs, FindArgs, FmArgs, LinksArgs, OutputFormat, PartsArgs, SecArgs, StatsArgs,
};
use crate::error::Result;
use crate::output::Streams;
use crate::query::Options;

const OPTS: Options = Options {
    strict: false,
    all_files: false,
};

/// Runs a command in the agent format; returns its outcome, stdout and stderr.
fn run_agent(
    command: impl FnOnce(&mut Streams<'_>) -> Result<Outcome>,
) -> (Outcome, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let outcome = command(&mut Streams {
        out: &mut out,
        err: &mut err,
    })
    .unwrap();
    (
        outcome,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

fn dir_with(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, content) in files {
        fs::write(dir.path().join(name), content).unwrap();
    }
    dir
}

fn links_args(path: &Path, check: bool, broken: bool) -> LinksArgs {
    LinksArgs {
        path: path.to_path_buf(),
        check,
        broken,
    }
}

const LINKS: &str = "# A\n\n[ok](b.md) [bad](nope.md) [ext](http://x)\n";

#[test]
fn links_without_check_report_the_total_only() {
    let dir = dir_with(&[("a.md", LINKS), ("b.md", "# B\n")]);
    let (outcome, out, err) = run_agent(|s| {
        links::run(
            &links_args(dir.path(), false, false),
            OutputFormat::Agent,
            OPTS,
            s,
        )
    });
    assert_eq!(outcome, Outcome::Found);
    assert_eq!(
        out,
        "[a.md:3] -> b.md (Markdown)\n[a.md:3] -> nope.md (Markdown)\n[a.md:3] -> http://x (Markdown)\n"
    );
    assert_eq!(err, "\n3 links total\n");
}

#[test]
fn links_check_reports_the_total_and_the_broken_count() {
    let dir = dir_with(&[("a.md", LINKS), ("b.md", "# B\n")]);
    let (outcome, out, err) = run_agent(|s| {
        links::run(
            &links_args(dir.path(), true, false),
            OutputFormat::Agent,
            OPTS,
            s,
        )
    });
    assert_eq!(outcome, Outcome::BrokenLinks);
    assert_eq!(
        out,
        "[a.md:3] -> b.md (Markdown, OK)\n[a.md:3] -> nope.md (Markdown, BROKEN)\n[a.md:3] -> http://x (Markdown, External)\n"
    );
    assert_eq!(err, "\n3 links total, 1 broken\n");
}

#[test]
fn links_broken_lists_only_broken_rows_but_counts_every_link() {
    let dir = dir_with(&[("a.md", LINKS), ("b.md", "# B\n")]);
    let (outcome, out, err) = run_agent(|s| {
        links::run(
            &links_args(dir.path(), false, true),
            OutputFormat::Agent,
            OPTS,
            s,
        )
    });
    assert_eq!(outcome, Outcome::BrokenLinks);
    assert_eq!(out, "[a.md:3] -> nope.md (Markdown, BROKEN)\n");
    assert_eq!(err, "\n3 links total, 1 broken\n");
}

#[test]
fn links_check_with_nothing_broken_still_prints_the_count() {
    let dir = dir_with(&[("a.md", "[ok](b.md)\n"), ("b.md", "# B\n")]);
    let (outcome, _, err) = run_agent(|s| {
        links::run(
            &links_args(dir.path(), true, false),
            OutputFormat::Agent,
            OPTS,
            s,
        )
    });
    assert_eq!(outcome, Outcome::Found);
    assert_eq!(err, "\n1 links total, 0 broken\n");
}

#[test]
fn fm_list_values_reports_the_unique_value_count() {
    let dir = dir_with(&[
        ("a.md", "---\ntopic: x\n---\n# A\n"),
        ("b.md", "---\ntopic: y\n---\n# B\n"),
        ("c.md", "---\ntopic: x\n---\n# C\n"),
    ]);
    let args = FmArgs {
        path: dir.path().to_path_buf(),
        list_values: Some("topic".to_owned()),
    };
    let (outcome, out, err) = run_agent(|s| fm::run(&args, OutputFormat::Agent, OPTS, s));
    assert_eq!(outcome, Outcome::Found);
    assert_eq!(out, "x\ny\n");
    assert_eq!(err, "\n2 unique values\n");
}

const SECTIONS: &str = "# T\n## One\na\n## Two\nb\n## Three\nc\n";

fn agg_args(dir: &Path, budget: usize) -> AggArgs {
    AggArgs {
        dir: dir.to_path_buf(),
        heading: None,
        r#type: None,
        topic: None,
        budget,
    }
}

#[test]
fn agg_within_budget_reports_the_emitted_sections_only() {
    let dir = dir_with(&[("a.md", SECTIONS)]);
    let args = agg_args(dir.path(), 500);
    let (outcome, _, err) = run_agent(|s| agg::run(&args, OutputFormat::Agent, OPTS, s));
    assert_eq!(outcome, Outcome::Found);
    assert_eq!(err, "4 sections emitted (13 lines)\n");
}

#[test]
fn agg_over_budget_reports_what_was_truncated_before_what_was_emitted() {
    let dir = dir_with(&[("a.md", SECTIONS)]);
    let args = agg_args(dir.path(), 4);
    let (outcome, out, err) = run_agent(|s| agg::run(&args, OutputFormat::Agent, OPTS, s));
    assert_eq!(outcome, Outcome::Found);
    assert_eq!(
        out,
        "[a.md:2,2] ## One {words:1}\n## One\na\n\n[a.md:4,2] ## Two {words:1}\n## Two\nb\n\n"
    );
    assert_eq!(
        err,
        "--- (2 more sections, 9 lines truncated) ---\n2 sections emitted (4 lines)\n"
    );
}

const TWO_ENTRIES: &str = "---\ntype: a\n---\n# One\n\n---\ntype: b\n---\n# Two\n";

fn parts_args(path: &Path, filter: Option<&str>) -> PartsArgs {
    PartsArgs {
        path: path.to_path_buf(),
        filter: filter.map(str::to_owned),
    }
}

#[test]
fn parts_reports_how_many_entries_were_shown() {
    let dir = dir_with(&[("m.md", TWO_ENTRIES)]);
    let path = dir.path().join("m.md");
    let (outcome, _, err) =
        run_agent(|s| parts::run(&parts_args(&path, None), OutputFormat::Agent, OPTS, s));
    assert_eq!(outcome, Outcome::Found);
    assert_eq!(err, "2 entries shown (of 2 total)\n");

    let (outcome, _, err) = run_agent(|s| {
        parts::run(
            &parts_args(&path, Some("type=a")),
            OutputFormat::Agent,
            OPTS,
            s,
        )
    });
    assert_eq!(outcome, Outcome::Found);
    assert_eq!(err, "1 entries shown (of 2 total)\n");
}

#[test]
fn parts_with_no_entry_left_prints_no_notice_and_reports_nothing_found() {
    let dir = dir_with(&[("m.md", TWO_ENTRIES)]);
    let path = dir.path().join("m.md");
    let (outcome, out, err) = run_agent(|s| {
        parts::run(
            &parts_args(&path, Some("type=zzz")),
            OutputFormat::Agent,
            OPTS,
            s,
        )
    });
    assert_eq!(
        outcome,
        Outcome::NothingFound("0 entries shown (of 2 total)".to_owned())
    );
    assert_eq!((out.as_str(), err.as_str()), ("", ""));
}

fn sec_args(path: &Path, patterns: &[&str]) -> SecArgs {
    SecArgs {
        path: path.to_path_buf(),
        patterns: patterns.iter().map(|p| (*p).to_owned()).collect(),
    }
}

#[test]
fn sec_warns_on_stderr_about_each_pattern_without_a_match() {
    let dir = dir_with(&[("a.md", "# Alpha\n\ntext\n")]);
    let path = dir.path().join("a.md");
    let (outcome, out, err) = run_agent(|s| {
        sec::run(
            &sec_args(&path, &["alpha", "zzz", "qqq"]),
            OutputFormat::Agent,
            OPTS,
            s,
        )
    });
    assert_eq!(outcome, Outcome::Found);
    assert_eq!(out, format!("[{}:1,3]\n# Alpha\n\ntext", path.display()));
    assert_eq!(err, "mdnav: warning: no match for: zzz, qqq\n");
}

#[test]
fn sec_without_unmatched_patterns_prints_no_warning() {
    let dir = dir_with(&[("a.md", "# Alpha\n\ntext\n")]);
    let path = dir.path().join("a.md");
    let (_, _, err) =
        run_agent(|s| sec::run(&sec_args(&path, &["alpha"]), OutputFormat::Agent, OPTS, s));
    assert_eq!(err, "");
}

#[test]
fn sec_with_no_match_at_all_prints_neither_output_nor_warning() {
    let dir = dir_with(&[("a.md", "# Alpha\n\ntext\n")]);
    let path = dir.path().join("a.md");
    let (outcome, out, err) =
        run_agent(|s| sec::run(&sec_args(&path, &["zzz"]), OutputFormat::Agent, OPTS, s));
    assert!(matches!(outcome, Outcome::NothingFound(_)), "{outcome:?}");
    assert_eq!((out.as_str(), err.as_str()), ("", ""));
}

fn find_args(dir: &Path, heading: &str) -> FindArgs {
    FindArgs {
        dir: dir.to_path_buf(),
        r#type: None,
        topic: None,
        heading: Some(heading.to_owned()),
        has_table: false,
        has_code: None,
        newer_than: None,
    }
}

#[test]
fn find_reports_the_matched_file_count() {
    let dir = dir_with(&[
        ("a.md", "# Alpha\n"),
        ("b.md", "# Alpha two\n"),
        ("c.md", "# Other\n"),
    ]);
    let (outcome, out, err) = run_agent(|s| {
        find::run(
            &find_args(dir.path(), "alpha"),
            OutputFormat::Agent,
            OPTS,
            s,
        )
    });
    assert_eq!(outcome, Outcome::Found);
    assert_eq!(out, "[a.md:1,1] # Alpha\n[b.md:1,1] # Alpha two\n");
    assert_eq!(err, "\n2 files matched\n");
}

#[test]
fn commands_that_print_no_notice_leave_stderr_empty() {
    let dir = dir_with(&[("a.md", "# Alpha\n")]);
    let (_, _, err) = run_agent(|s| {
        stats::run(
            &StatsArgs {
                dir: dir.path().to_path_buf(),
            },
            OutputFormat::Agent,
            OPTS,
            s,
        )
    });
    assert_eq!(err, "");
}
