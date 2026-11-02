//! Every view model rendered in every format into byte buffers, compared with literal expected text.
//!
//! ANSI sequences in the human format: bold `ESC[1m..ESC[0m`, dimmed `ESC[2m..ESC[0m`,
//! green `ESC[32m..ESC[39m`, blue `ESC[34m..ESC[39m`.
#![allow(clippy::too_many_lines)]

use std::collections::BTreeSet;
use std::path::Path;

use super::*;
use crate::parse::Section;

// -- Builders --

fn sec(level: u8, title: &str, offset: usize, limit: usize, features: ContentFeatures) -> Section {
    Section {
        level,
        title: title.to_owned(),
        offset,
        limit,
        features,
    }
}

fn words(word_count: u32) -> ContentFeatures {
    ContentFeatures {
        word_count,
        ..ContentFeatures::default()
    }
}

fn rich() -> ContentFeatures {
    ContentFeatures {
        has_table: true,
        has_code_block: true,
        code_languages: vec!["rust".to_owned(), "sh".to_owned()],
        has_list: true,
        list_item_count: 2,
        link_count: 3,
        word_count: 12,
    }
}

/// Renders `view` in `format`; returns what went to (stdout, stderr).
fn render(view: &dyn Render, format: OutputFormat) -> (String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut streams = Streams {
        out: &mut out,
        err: &mut err,
    };
    emit(format, view, &mut streams).unwrap();
    (
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

/// One expected rendering: stdout and stderr.
type Expected<'a> = (&'a str, &'a str);

fn assert_renders(view: &dyn Render, human: Expected<'_>, agent: Expected<'_>, json: Expected<'_>) {
    for (format, (out, err)) in [
        (OutputFormat::Human, human),
        (OutputFormat::Agent, agent),
        (OutputFormat::Json, json),
    ] {
        assert_eq!(
            render(view, format),
            (out.to_owned(), err.to_owned()),
            "{format:?}"
        );
    }
}

// -- toc <file> --

#[test]
fn toc_file_in_every_format() {
    let sections = [sec(1, "Top", 1, 10, words(7)), sec(2, "Sub", 3, 5, rich())];
    let view = TocFileOutput {
        path: Path::new("d/a.md"),
        sections: sections.iter().collect(),
        min_level: 1,
    };
    assert_renders(
        &view,
        (
            "\x1b[2m-\x1b[0m \x1b[1mTop\x1b[0m \x1b[2m(offset=1, limit=10)\x1b[0m\n  \
             \x1b[2m-\x1b[0m \x1b[1mSub\x1b[0m \x1b[2m(offset=3, limit=5)\x1b[0m\n",
            "",
        ),
        (
            "[d/a.md:1,10] # Top {words:7}\n  \
             [d/a.md:3,5] ## Sub {tables:1, code:rust,sh, lists:2, words:12, links:3}\n",
            "",
        ),
        (
            concat!(
                r#"{"command":"toc","items":["#,
                r#"{"features":{"code_languages":[],"has_code_block":false,"has_list":false,"has_table":false,"link_count":0,"list_item_count":0,"word_count":7},"level":1,"limit":10,"offset":1,"path":"d/a.md","title":"Top"},"#,
                r#"{"features":{"code_languages":["rust","sh"],"has_code_block":true,"has_list":true,"has_table":true,"link_count":3,"list_item_count":2,"word_count":12},"level":2,"limit":5,"offset":3,"path":"d/a.md","title":"Sub"}"#,
                r#"],"summary":{"sections":2}}"#,
                "\n"
            ),
            "",
        ),
    );
}

#[test]
fn toc_file_indents_relative_to_the_shallowest_level() {
    let sections = [
        sec(2, "Sub", 3, 5, ContentFeatures::default()),
        sec(3, "Deep", 6, 2, ContentFeatures::default()),
    ];
    let view = TocFileOutput {
        path: Path::new("a.md"),
        sections: sections.iter().collect(),
        min_level: 2,
    };
    assert_eq!(
        render(&view, OutputFormat::Agent).0,
        "[a.md:3,5] ## Sub\n  [a.md:6,2] ### Deep\n"
    );
    assert_eq!(
        render(&view, OutputFormat::Human).0,
        "\x1b[2m-\x1b[0m \x1b[1mSub\x1b[0m \x1b[2m(offset=3, limit=5)\x1b[0m\n  \
         \x1b[2m-\x1b[0m \x1b[1mDeep\x1b[0m \x1b[2m(offset=6, limit=2)\x1b[0m\n"
    );
}

// -- toc <dir> --

fn toc_dir_view() -> TocDirOutput<'static> {
    TocDirOutput {
        root: Path::new("./docs"),
        entries: vec![
            TocDirEntry {
                rel_path: "a.md".into(),
                total_lines: 12,
                byte_size: 1500,
                first_heading: "Alpha".to_owned(),
                sub_headings: vec![sec(2, "Beta", 3, 4, ContentFeatures::default())],
                min_level: 1,
            },
            TocDirEntry {
                rel_path: "d/b.md".into(),
                total_lines: 3,
                byte_size: 1_048_576,
                first_heading: "Bravo".to_owned(),
                sub_headings: Vec::new(),
                min_level: 1,
            },
        ],
        total_files: 2,
    }
}

#[test]
fn toc_dir_in_every_format_with_the_total_on_stderr() {
    assert_renders(
        &toc_dir_view(),
        (
            "\x1b[1ma.md\x1b[0m \x1b[2m(12 lines, 1K)\x1b[0m -- \x1b[32mAlpha\x1b[39m\n    Beta\n\
             \x1b[1md/b.md\x1b[0m \x1b[2m(3 lines, 1.0M)\x1b[0m -- \x1b[32mBravo\x1b[39m\n",
            "\n\x1b[2m2 files\x1b[0m\n",
        ),
        (
            "[a.md] (12 lines, 1K) Alpha\n    Beta\n[d/b.md] (3 lines, 1.0M) Bravo\n",
            "\n2 files\n",
        ),
        (
            concat!(
                r#"{"command":"toc","items":["#,
                r#"{"byte_size":1500,"first_heading":"Alpha","path":"docs/a.md","sub_headings":[{"level":2,"limit":4,"offset":3,"title":"Beta"}],"total_lines":12},"#,
                r#"{"byte_size":1048576,"first_heading":"Bravo","path":"docs/d/b.md","sub_headings":[],"total_lines":3}"#,
                r#"],"summary":{"files":2}}"#,
                "\n"
            ),
            "",
        ),
    );
}

// -- sec --

#[test]
fn sec_in_every_format() {
    let view = SecOutput {
        path: Path::new("a.md"),
        matches: vec![
            SecMatch {
                title: "Top".to_owned(),
                offset: 1,
                limit: 3,
                content: "# Top\nbody".to_owned(),
            },
            SecMatch {
                title: "Sub".to_owned(),
                offset: 5,
                limit: 2,
                content: "## Sub\nx".to_owned(),
            },
        ],
        unmatched: vec!["Nope", "Zip"],
    };
    assert_renders(
        &view,
        ("# Top\nbody\n\x1b[2m---\x1b[0m\n\n## Sub\nx", ""),
        ("[a.md:1,3]\n# Top\nbody\n---\n\n[a.md:5,2]\n## Sub\nx", ""),
        (
            concat!(
                r#"{"command":"sec","items":["#,
                r###"{"content":"# Top\nbody","limit":3,"offset":1,"path":"a.md","title":"Top"},"###,
                r###"{"content":"## Sub\nx","limit":2,"offset":5,"path":"a.md","title":"Sub"}"###,
                r#"],"summary":{"matches":2,"unmatched":["Nope","Zip"]}}"#,
                "\n"
            ),
            "",
        ),
    );
}

// -- at --

#[test]
fn at_in_every_format_with_the_breadcrumb_on_stderr_in_human() {
    let section = sec(2, "Sub", 3, 5, words(7));
    let view = AtOutput {
        path: Path::new("a.md"),
        breadcrumb: vec!["Top".to_owned(), "Sub".to_owned()],
        section: &section,
        content: "## Sub\nbody".to_owned(),
    };
    assert_renders(
        &view,
        ("## Sub\nbody", "[\x1b[34mTop > Sub\x1b[39m]\n"),
        ("[a.md:3,5] ## Sub\n## Sub\nbody", ""),
        (
            concat!(
                r###"{"command":"at","items":[{"breadcrumb":["Top","Sub"],"content":"## Sub\nbody","###,
                r#""features":{"code_languages":[],"has_code_block":false,"has_list":false,"has_table":false,"link_count":0,"list_item_count":0,"word_count":7},"#,
                r#""level":2,"limit":5,"offset":3,"path":"a.md","title":"Sub"}],"summary":{}}"#,
                "\n"
            ),
            "",
        ),
    );
}

#[test]
fn at_agent_with_an_empty_breadcrumb_has_an_empty_title() {
    let section = sec(1, "Top", 1, 2, ContentFeatures::default());
    let view = AtOutput {
        path: Path::new("a.md"),
        breadcrumb: Vec::new(),
        section: &section,
        content: "x".to_owned(),
    };
    assert_eq!(render(&view, OutputFormat::Agent).0, "[a.md:1,2] # \nx");
}

// -- find --

#[test]
fn find_in_every_format() {
    let (top, sub, only) = (
        sec(1, "Top", 1, 10, words(7)),
        sec(2, "Sub", 3, 5, ContentFeatures::default()),
        sec(1, "Only", 1, 3, ContentFeatures::default()),
    );
    let view = FindOutput {
        root: Path::new("./docs"),
        files: vec![
            FindFile {
                rel_path: Path::new("a.md"),
                total_lines: 12,
                byte_size: 1500,
                sections: vec![&top, &sub],
            },
            FindFile {
                rel_path: Path::new("d/b.md"),
                total_lines: 3,
                byte_size: 10,
                sections: vec![&only],
            },
        ],
    };
    assert_renders(
        &view,
        (
            "\x1b[1ma.md\x1b[0m \x1b[2m(12 lines, 1K)\x1b[0m\n  \
             Top \x1b[2m(offset=1, limit=10)\x1b[0m\n    \
             Sub \x1b[2m(offset=3, limit=5)\x1b[0m\n\
             \x1b[1md/b.md\x1b[0m \x1b[2m(3 lines, 10B)\x1b[0m\n  \
             Only \x1b[2m(offset=1, limit=3)\x1b[0m\n",
            "",
        ),
        (
            "[a.md:1,10] # Top {words:7}\n[a.md:3,5] ## Sub\n[d/b.md:1,3] # Only\n",
            "",
        ),
        (
            concat!(
                r#"{"command":"find","items":["#,
                r#"{"byte_size":1500,"path":"docs/a.md","sections":["#,
                r#"{"level":1,"limit":10,"offset":1,"title":"Top"},"#,
                r#"{"level":2,"limit":5,"offset":3,"title":"Sub"}],"total_lines":12},"#,
                r#"{"byte_size":10,"path":"docs/d/b.md","sections":["#,
                r#"{"level":1,"limit":3,"offset":1,"title":"Only"}],"total_lines":3}"#,
                r#"],"summary":{"files_matched":2}}"#,
                "\n"
            ),
            "",
        ),
    );
}

// -- links --

#[test]
fn links_in_every_format_human_prints_like_agent() {
    let row = |file: &'static str, line, target, status| LinkRow {
        file: Path::new(file),
        rel: Path::new(file),
        line,
        target,
        status,
    };
    let view = LinksOutput {
        root: Path::new("./docs"),
        total: 9,
        broken: Some(1),
        rows: vec![
            row("a.md", 3, "b.md", LinkStatus::Ok),
            row("a.md", 5, "http://x", LinkStatus::External),
            row("c.md", 1, "gone.md", LinkStatus::Broken),
            row("c.md", 2, "z.md", LinkStatus::Unchecked),
        ],
    };
    let text = "[a.md:3] -> b.md (Markdown, OK)\n\
                [a.md:5] -> http://x (Markdown, External)\n\
                [c.md:1] -> gone.md (Markdown, BROKEN)\n\
                [c.md:2] -> z.md (Markdown)\n";
    assert_renders(
        &view,
        (text, ""),
        (text, ""),
        (
            concat!(
                r#"{"command":"links","items":["#,
                r#"{"kind":"Markdown","line":3,"path":"docs/a.md","status":"OK","target":"b.md"},"#,
                r#"{"kind":"Markdown","line":5,"path":"docs/a.md","status":"External","target":"http://x"},"#,
                r#"{"kind":"Markdown","line":1,"path":"docs/c.md","status":"BROKEN","target":"gone.md"},"#,
                r#"{"kind":"Markdown","line":2,"path":"docs/c.md","status":"","target":"z.md"}"#,
                r#"],"summary":{"broken":1,"total":9}}"#,
                "\n"
            ),
            "",
        ),
    );
}

// -- parts --

#[test]
fn parts_in_every_format() {
    let (top, sub) = (
        sec(1, "Top", 1, 4, ContentFeatures::default()),
        sec(2, "Sub", 3, 2, ContentFeatures::default()),
    );
    let (topic, kind) = (
        serde_norway::Value::String("x".to_owned()),
        serde_norway::Value::String("a".to_owned()),
    );
    let view = PartsOutput {
        file: "m.md".to_owned(),
        path: Path::new("./docs/m.md"),
        total: 5,
        entries: vec![
            PartsEntry {
                index: 1,
                offset: 1,
                limit: 6,
                frontmatter: "topic=x, type=a".to_owned(),
                fields: vec![("topic", &topic), ("type", &kind)],
                headings: vec![&top, &sub],
            },
            PartsEntry {
                index: 2,
                offset: 7,
                limit: 3,
                frontmatter: String::new(),
                fields: Vec::new(),
                headings: Vec::new(),
            },
        ],
    };
    assert_renders(
        &view,
        (
            "\x1b[1mEntry 1\x1b[0m \x1b[2m(offset=1, limit=6)\x1b[0m topic=x, type=a {# Top, ## Sub}\n\
             \x1b[1mEntry 2\x1b[0m \x1b[2m(offset=7, limit=3)\x1b[0m \n",
            "",
        ),
        (
            "[m.md:1,6] Entry 1: topic=x, type=a {# Top, ## Sub}\n[m.md:7,3] Entry 2: \n",
            "",
        ),
        (
            concat!(
                r#"{"command":"parts","items":["#,
                r#"{"frontmatter":{"topic":"x","type":"a"},"headings":["Top","Sub"],"index":1,"limit":6,"offset":1,"path":"docs/m.md"},"#,
                r#"{"frontmatter":{},"headings":[],"index":2,"limit":3,"offset":7,"path":"docs/m.md"}"#,
                r#"],"summary":{"shown":2,"total":5}}"#,
                "\n"
            ),
            "",
        ),
    );
}

// -- agg --

#[test]
fn agg_in_every_format() {
    let (top, sub) = (sec(1, "Top", 1, 3, words(7)), sec(2, "Sub", 5, 2, rich()));
    let view = AggOutput {
        root: Path::new("./docs"),
        lines: 5,
        truncated_sections: 3,
        truncated_lines: 40,
        sections: vec![
            AggSection {
                rel_path: Path::new("a.md"),
                section: &top,
                content: "# Top\nbody".to_owned(),
            },
            AggSection {
                rel_path: Path::new("d/b.md"),
                section: &sub,
                content: "## Sub\nx".to_owned(),
            },
        ],
    };
    assert_renders(
        &view,
        (
            "\x1b[2m[a.md:1,3]\x1b[0m \x1b[1mTop\x1b[0m\n# Top\nbody\n\n\
             \x1b[2m[d/b.md:5,2]\x1b[0m \x1b[1mSub\x1b[0m\n## Sub\nx\n\n",
            "",
        ),
        (
            "[a.md:1,3] # Top {words:7}\n# Top\nbody\n\n\
             [d/b.md:5,2] ## Sub {tables:1, code:rust,sh, lists:2, words:12, links:3}\n## Sub\nx\n\n",
            "",
        ),
        (
            concat!(
                r#"{"command":"agg","items":["#,
                r###"{"content":"# Top\nbody","limit":3,"offset":1,"path":"docs/a.md","title":"Top"},"###,
                r###"{"content":"## Sub\nx","limit":2,"offset":5,"path":"docs/d/b.md","title":"Sub"}"###,
                r#"],"summary":{"lines":5,"sections_emitted":2,"truncated_lines":40,"truncated_sections":3}}"#,
                "\n"
            ),
            "",
        ),
    );
}

// -- map --

#[test]
fn map_in_every_format() {
    let view = MapOutput {
        root: Path::new("./docs"),
        dir_display: "docs".to_owned(),
        file_count: 3,
        total_lines: 2500,
        hot: vec![
            HotFile {
                rel_path: Path::new("a.md"),
                total_lines: 10,
                topic: Some("t".to_owned()),
                headings: vec!["H1", "H2"],
            },
            HotFile {
                rel_path: Path::new("b.md"),
                total_lines: 5,
                topic: None,
                headings: Vec::new(),
            },
        ],
        structure: vec![
            StructureRow {
                dir: "sub",
                file_count: 2,
                with_frontmatter: 1,
                fm_fields: vec!["topic", "type"],
            },
            StructureRow {
                dir: "x",
                file_count: 0,
                with_frontmatter: 0,
                fm_fields: Vec::new(),
            },
        ],
        top_topics: vec![("t".to_owned(), 2), ("u".to_owned(), 1)],
        with_tables: 4,
        with_code: 5,
    };
    let text = "=== docs/ (3 files, 2K lines) ===\n\
         \nHOT (modified last 3 days):\n  a.md [10L] topic=t ## H1, ## H2\n  b.md [5L]\n\
         \nSTRUCTURE:\n  sub/ (2 files) -- frontmatter: 50%, fields: topic, type\n  x/ (0 files) -- frontmatter: 0%\n\
         \nTOP TOPICS: t(2), u(1)\n\
         TOTAL: 3 files, 4 with tables, 5 with code blocks\n";
    assert_renders(
        &view,
        (text, ""),
        (text, ""),
        (
            concat!(
                r#"{"command":"map","items":["#,
                r#"{"headings":["H1","H2"],"path":"docs/a.md","topic":"t","total_lines":10},"#,
                r#"{"headings":[],"path":"docs/b.md","topic":null,"total_lines":5}"#,
                r#"],"summary":{"files":3,"path":"docs","structure":["#,
                r#"{"dir":"sub","fields":["topic","type"],"files":2,"with_frontmatter":1},"#,
                r#"{"dir":"x","fields":[],"files":0,"with_frontmatter":0}"#,
                r#"],"top_topics":[{"count":2,"topic":"t"},{"count":1,"topic":"u"}],"#,
                r#""total_lines":2500,"with_code":5,"with_tables":4}}"#,
                "\n"
            ),
            "",
        ),
    );
}

#[test]
fn map_of_an_empty_directory_has_only_the_header_and_the_total() {
    let view = MapOutput {
        root: Path::new("."),
        dir_display: "docs".to_owned(),
        file_count: 0,
        total_lines: 0,
        hot: Vec::new(),
        structure: Vec::new(),
        top_topics: Vec::new(),
        with_tables: 0,
        with_code: 0,
    };
    let text =
        "=== docs/ (0 files, 0K lines) ===\nTOTAL: 0 files, 0 with tables, 0 with code blocks\n";
    assert_renders(
        &view,
        (text, ""),
        (text, ""),
        (
            concat!(
                r#"{"command":"map","items":[],"summary":{"files":0,"path":".","structure":[],"#,
                r#""top_topics":[],"total_lines":0,"with_code":0,"with_tables":0}}"#,
                "\n"
            ),
            "",
        ),
    );
}

// -- stats --

#[test]
fn stats_in_every_format() {
    let view = StatsOutput {
        root: Path::new("./docs"),
        dir_display: "docs".to_owned(),
        file_count: 4,
        total_lines: 1500,
        total_bytes: 3_000_000,
        with_frontmatter: 3,
        types: vec![("ref", 2), ("note", 1)],
        with_tables: 1,
        with_code: 2,
        with_lists: 3,
        avg_sections: 2.5,
        max_depth: 4,
    };
    let text = "=== stats for docs/ ===\n\
         Files: 4 (1,500 lines, 2.9M)\n\
         Frontmatter: 3/4 (75% coverage)\n\
         \x20 type: ref(2), note(1)\n\
         Content: 1 with tables, 2 with code, 3 with lists\n\
         Headings: avg 2.5/file, max depth 4\n";
    assert_renders(
        &view,
        (text, ""),
        (text, ""),
        (
            concat!(
                r#"{"command":"stats","items":[],"summary":{"avg_sections":2.5,"files":4,"max_depth":4,"#,
                r#""path":"docs","total_bytes":3000000,"total_lines":1500,"types":["#,
                r#"{"count":2,"type":"ref"},{"count":1,"type":"note"}],"#,
                r#""with_code":2,"with_frontmatter":3,"with_lists":3,"with_tables":1}}"#,
                "\n"
            ),
            "",
        ),
    );
}

#[test]
fn stats_without_types_omits_the_type_line() {
    let view = StatsOutput {
        root: Path::new("docs"),
        dir_display: "docs".to_owned(),
        file_count: 1,
        total_lines: 999,
        total_bytes: 10,
        with_frontmatter: 0,
        types: Vec::new(),
        with_tables: 0,
        with_code: 0,
        with_lists: 0,
        avg_sections: 0.0,
        max_depth: 0,
    };
    let text = "=== stats for docs/ ===\n\
         Files: 1 (999 lines, 10B)\n\
         Frontmatter: 0/1 (0% coverage)\n\
         Content: 0 with tables, 0 with code, 0 with lists\n\
         Headings: avg 0.0/file, max depth 0\n";
    assert_renders(
        &view,
        (text, ""),
        (text, ""),
        (
            concat!(
                r#"{"command":"stats","items":[],"summary":{"avg_sections":0.0,"files":1,"max_depth":0,"#,
                r#""path":"docs","total_bytes":10,"total_lines":999,"types":[],"#,
                r#""with_code":0,"with_frontmatter":0,"with_lists":0,"with_tables":0}}"#,
                "\n"
            ),
            "",
        ),
    );
}

// -- fm --

#[test]
fn fm_values_in_every_format() {
    let values: BTreeSet<String> = ["b", "a"].iter().map(|v| (*v).to_owned()).collect();
    assert_renders(
        &FmOutput::Values {
            field: "type",
            values: &values,
        },
        ("a\nb\n", ""),
        ("a\nb\n", ""),
        (
            concat!(
                r#"{"command":"fm","items":[{"value":"a"},{"value":"b"}],"#,
                r#""summary":{"field":"type","unique_values":2}}"#,
                "\n"
            ),
            "",
        ),
    );
}

#[test]
fn fm_fields_in_every_format() {
    let (topic, count, tags) = (
        serde_norway::Value::String("x".to_owned()),
        serde_norway::Value::Number(3.into()),
        serde_norway::Value::Sequence(vec![
            serde_norway::Value::Bool(true),
            serde_norway::Value::Null,
        ]),
    );
    let view = FmOutput::Fields {
        path: Path::new("./docs/a.md"),
        fields: vec![("topic", &topic), ("count", &count), ("tags", &tags)],
    };
    let text = "topic: x\ncount: 3\ntags: [true, null]\n";
    assert_renders(
        &view,
        (text, ""),
        (text, ""),
        (
            concat!(
                r#"{"command":"fm","items":["#,
                r#"{"key":"topic","value":"x"},{"key":"count","value":3},{"key":"tags","value":[true,null]}"#,
                r#"],"summary":{"fields":3,"path":"docs/a.md"}}"#,
                "\n"
            ),
            "",
        ),
    );
}

#[test]
fn fm_coverage_in_every_format() {
    let view = FmOutput::Coverage {
        path: Path::new("./docs"),
        with_frontmatter: 3,
        files: 4,
    };
    let text = "3/4 files have frontmatter (75%)\n";
    assert_renders(
        &view,
        (text, ""),
        (text, ""),
        (
            concat!(
                r#"{"command":"fm","items":[],"summary":{"files":4,"path":"docs","with_frontmatter":3}}"#,
                "\n"
            ),
            "",
        ),
    );

    let none = FmOutput::Coverage {
        path: Path::new("."),
        with_frontmatter: 0,
        files: 0,
    };
    assert_eq!(
        render(&none, OutputFormat::Agent).0,
        "0/0 files have frontmatter (0%)\n"
    );
    assert_eq!(
        render(&none, OutputFormat::Json).0,
        "{\"command\":\"fm\",\"items\":[],\"summary\":{\"files\":0,\"path\":\".\",\"with_frontmatter\":0}}\n"
    );
}

#[test]
fn format_signature_of_each_flag_alone() {
    let sig = |features: ContentFeatures| format_signature(&features);
    let none = ContentFeatures::default;
    assert_eq!(sig(none()), "");
    assert_eq!(
        sig(ContentFeatures {
            has_table: true,
            ..none()
        }),
        "{tables:1}"
    );
    assert_eq!(
        sig(ContentFeatures {
            has_code_block: true,
            ..none()
        }),
        "{code:1}"
    );
    assert_eq!(
        sig(ContentFeatures {
            has_code_block: true,
            code_languages: vec!["rust".to_owned(), "sh".to_owned()],
            ..none()
        }),
        "{code:rust,sh}"
    );
    assert_eq!(
        sig(ContentFeatures {
            has_list: true,
            list_item_count: 4,
            ..none()
        }),
        "{lists:4}"
    );
    assert_eq!(
        sig(ContentFeatures {
            word_count: 9,
            ..none()
        }),
        "{words:9}"
    );
    assert_eq!(
        sig(ContentFeatures {
            link_count: 2,
            ..none()
        }),
        "{links:2}"
    );
}

#[test]
fn format_signature_of_all_flags_together() {
    assert_eq!(
        format_signature(&rich()),
        "{tables:1, code:rust,sh, lists:2, words:12, links:3}"
    );
}

#[test]
fn signature_suffix_is_empty_or_space_prefixed() {
    assert_eq!(signature_suffix(&ContentFeatures::default()), "");
    assert_eq!(signature_suffix(&words(7)), " {words:7}");
}

#[test]
fn fmt_size_switches_unit_at_1024_and_1_mib() {
    for (bytes, expected) in [
        (0, "0B"),
        (1023, "1023B"),
        (1024, "1K"),
        (1025, "1K"),
        (1_048_575, "1023K"),
        (1_048_576, "1.0M"),
        (1_572_864, "1.5M"),
    ] {
        assert_eq!(fmt_size(bytes), expected, "{bytes}");
    }
}

#[test]
fn range_label_names_offset_and_limit() {
    assert_eq!(range_label(3, 5), "(offset=3, limit=5)");
}

#[test]
fn headings_suffix_is_empty_without_headings_and_lists_levels_when_nested() {
    assert_eq!(headings_suffix(&[]), "");
    let (a, b, c) = (
        sec(1, "A", 1, 1, ContentFeatures::default()),
        sec(2, "B", 2, 1, ContentFeatures::default()),
        sec(3, "C", 3, 1, ContentFeatures::default()),
    );
    assert_eq!(headings_suffix(&[&a]), " {# A}");
    assert_eq!(headings_suffix(&[&a, &b, &c]), " {# A, ## B, ### C}");
}

#[test]
fn links_of_a_file_argument_use_the_argument_as_path_and_report_unchecked_as_null() {
    let view = LinksOutput {
        root: Path::new("./docs/a.md"),
        total: 1,
        broken: None,
        rows: vec![LinkRow {
            file: Path::new("a.md"),
            rel: Path::new(""),
            line: 4,
            target: "b.md",
            status: LinkStatus::Unchecked,
        }],
    };
    assert_eq!(
        render(&view, OutputFormat::Json),
        (
            concat!(
                r#"{"command":"links","items":[{"kind":"Markdown","line":4,"path":"docs/a.md","status":"","target":"b.md"}],"#,
                r#""summary":{"broken":null,"total":1}}"#,
                "\n"
            )
            .to_owned(),
            String::new()
        )
    );
}

#[test]
fn links_without_rows_still_print_the_envelope() {
    let view = LinksOutput {
        root: Path::new("d"),
        total: 0,
        broken: None,
        rows: Vec::new(),
    };
    assert_eq!(
        render(&view, OutputFormat::Json).0,
        "{\"command\":\"links\",\"items\":[],\"summary\":{\"broken\":null,\"total\":0}}\n"
    );
}
