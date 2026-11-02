use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

use serde_json::{Value, json};

use super::text::format_yaml_value;
use super::view::LINK_KIND;
use super::{
    AggOutput, AtOutput, FindOutput, FmOutput, LinksOutput, MapOutput, PartsOutput, SecOutput,
    StatsOutput, TocDirOutput, TocFileOutput,
};
use crate::parse::Section;

/// Prints the one line every command's JSON output is: `command`, `items` and `summary`.
fn envelope(w: &mut dyn Write, command: &str, items: &[Value], summary: &Value) -> io::Result<()> {
    let doc = json!({
        "command": command,
        "items": items,
        "summary": summary,
    });
    writeln!(w, "{doc}")
}

/// `rel` below `root`, spelled so that it can be the next command's argument: a leading `./` is
/// dropped, an absolute `root` stays absolute, and `.` stands for an empty path.
fn arg_path(root: &Path, rel: &Path) -> String {
    let mut path: PathBuf = root
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .collect();
    if !rel.as_os_str().is_empty() {
        path.push(rel);
    }
    if path.as_os_str().is_empty() {
        return ".".to_owned();
    }
    path.to_string_lossy().into_owned()
}

pub fn render_toc_file(output: &TocFileOutput, w: &mut dyn Write) -> io::Result<()> {
    let path = arg_path(output.path, Path::new(""));
    let items: Vec<Value> = output
        .sections
        .iter()
        .map(|s| {
            json!({
                "path": path,
                "title": s.title,
                "level": s.level,
                "offset": s.offset,
                "limit": s.limit,
                "features": features_json(&s.features),
            })
        })
        .collect();
    let summary = json!({ "sections": items.len() });
    envelope(w, "toc", &items, &summary)
}

pub fn render_toc_dir(output: &TocDirOutput, w: &mut dyn Write) -> io::Result<()> {
    let items: Vec<Value> = output
        .entries
        .iter()
        .map(|e| {
            let subs: Vec<Value> = e.sub_headings.iter().map(section_ref).collect();
            json!({
                "path": arg_path(output.root, &e.rel_path),
                "total_lines": e.total_lines,
                "byte_size": e.byte_size,
                "first_heading": e.first_heading,
                "sub_headings": subs,
            })
        })
        .collect();
    let summary = json!({ "files": output.total_files });
    envelope(w, "toc", &items, &summary)
}

pub fn render_sec(output: &SecOutput, w: &mut dyn Write) -> io::Result<()> {
    let path = arg_path(output.path, Path::new(""));
    let items: Vec<Value> = output
        .matches
        .iter()
        .map(|m| {
            json!({
                "path": path,
                "title": m.title,
                "offset": m.offset,
                "limit": m.limit,
                "content": m.content,
            })
        })
        .collect();
    let summary = json!({
        "matches": items.len(),
        "unmatched": output.unmatched,
    });
    envelope(w, "sec", &items, &summary)
}

pub fn render_at(output: &AtOutput, w: &mut dyn Write) -> io::Result<()> {
    let item = json!({
        "path": arg_path(output.path, Path::new("")),
        "breadcrumb": output.breadcrumb,
        "title": output.section.title,
        "level": output.section.level,
        "offset": output.section.offset,
        "limit": output.section.limit,
        "features": features_json(&output.section.features),
        "content": output.content,
    });
    envelope(w, "at", &[item], &json!({}))
}

fn features_json(f: &crate::parse::ContentFeatures) -> Value {
    json!({
        "has_table": f.has_table,
        "has_code_block": f.has_code_block,
        "code_languages": f.code_languages,
        "has_list": f.has_list,
        "list_item_count": f.list_item_count,
        "link_count": f.link_count,
        "word_count": f.word_count,
    })
}

pub fn render_find(output: &FindOutput, w: &mut dyn Write) -> io::Result<()> {
    let items: Vec<Value> = output
        .files
        .iter()
        .map(|file| {
            let sections: Vec<Value> = file.sections.iter().copied().map(section_ref).collect();
            json!({
                "path": arg_path(output.root, file.rel_path),
                "total_lines": file.total_lines,
                "byte_size": file.byte_size,
                "sections": sections,
            })
        })
        .collect();
    let summary = json!({ "files_matched": items.len() });
    envelope(w, "find", &items, &summary)
}

pub fn render_links(output: &LinksOutput, w: &mut dyn Write) -> io::Result<()> {
    let items: Vec<Value> = output
        .rows
        .iter()
        .map(|row| {
            json!({
                "path": arg_path(output.root, row.rel),
                "line": row.line,
                "target": row.target,
                "kind": LINK_KIND,
                "status": row.status.as_str(),
            })
        })
        .collect();
    let summary = json!({
        "total": output.total,
        "broken": output.broken,
    });
    envelope(w, "links", &items, &summary)
}

pub fn render_parts(output: &PartsOutput, w: &mut dyn Write) -> io::Result<()> {
    let path = arg_path(output.path, Path::new(""));
    let items: Vec<Value> = output
        .entries
        .iter()
        .map(|e| {
            let headings: Vec<&str> = e.headings.iter().map(|s| s.title.as_str()).collect();
            json!({
                "path": path,
                "index": e.index,
                "offset": e.offset,
                "limit": e.limit,
                "frontmatter": fields_json(&e.fields),
                "headings": headings,
            })
        })
        .collect();
    let summary = json!({
        "shown": items.len(),
        "total": output.total,
    });
    envelope(w, "parts", &items, &summary)
}

pub fn render_agg(output: &AggOutput, w: &mut dyn Write) -> io::Result<()> {
    let items: Vec<Value> = output
        .sections
        .iter()
        .map(|m| {
            json!({
                "path": arg_path(output.root, m.rel_path),
                "title": m.section.title,
                "offset": m.section.offset,
                "limit": m.section.limit,
                "content": m.content,
            })
        })
        .collect();
    let summary = json!({
        "sections_emitted": items.len(),
        "lines": output.lines,
        "truncated_sections": output.truncated_sections,
        "truncated_lines": output.truncated_lines,
    });
    envelope(w, "agg", &items, &summary)
}

pub fn render_map(output: &MapOutput, w: &mut dyn Write) -> io::Result<()> {
    let items: Vec<Value> = output
        .hot
        .iter()
        .map(|hot| {
            json!({
                "path": arg_path(output.root, hot.rel_path),
                "total_lines": hot.total_lines,
                "topic": hot.topic,
                "headings": hot.headings,
            })
        })
        .collect();
    let structure: Vec<Value> = output
        .structure
        .iter()
        .map(|row| {
            json!({
                "dir": row.dir,
                "files": row.file_count,
                "with_frontmatter": row.with_frontmatter,
                "fields": row.fm_fields,
            })
        })
        .collect();
    let top_topics: Vec<Value> = output
        .top_topics
        .iter()
        .map(|(topic, count)| json!({ "topic": topic, "count": count }))
        .collect();
    let summary = json!({
        "path": arg_path(output.root, Path::new("")),
        "files": output.file_count,
        "total_lines": output.total_lines,
        "with_tables": output.with_tables,
        "with_code": output.with_code,
        "structure": structure,
        "top_topics": top_topics,
    });
    envelope(w, "map", &items, &summary)
}

pub fn render_stats(output: &StatsOutput, w: &mut dyn Write) -> io::Result<()> {
    let types: Vec<Value> = output
        .types
        .iter()
        .map(|(kind, count)| json!({ "type": kind, "count": count }))
        .collect();
    let summary = json!({
        "path": arg_path(output.root, Path::new("")),
        "files": output.file_count,
        "total_lines": output.total_lines,
        "total_bytes": output.total_bytes,
        "with_frontmatter": output.with_frontmatter,
        "types": types,
        "with_tables": output.with_tables,
        "with_code": output.with_code,
        "with_lists": output.with_lists,
        "avg_sections": output.avg_sections,
        "max_depth": output.max_depth,
    });
    envelope(w, "stats", &[], &summary)
}

pub fn render_fm(output: &FmOutput, w: &mut dyn Write) -> io::Result<()> {
    match output {
        FmOutput::Values { field, values } => {
            let items: Vec<Value> = values
                .iter()
                .map(|value| json!({ "value": value }))
                .collect();
            let summary = json!({ "field": field, "unique_values": items.len() });
            envelope(w, "fm", &items, &summary)
        }
        FmOutput::Fields { path, fields } => {
            let items: Vec<Value> = fields
                .iter()
                .map(|(key, val)| json!({ "key": key, "value": yaml_json(val) }))
                .collect();
            let summary = json!({
                "path": arg_path(path, Path::new("")),
                "fields": items.len(),
            });
            envelope(w, "fm", &items, &summary)
        }
        FmOutput::Coverage {
            path,
            with_frontmatter,
            files,
        } => {
            let summary = json!({
                "path": arg_path(path, Path::new("")),
                "files": files,
                "with_frontmatter": with_frontmatter,
            });
            envelope(w, "fm", &[], &summary)
        }
    }
}

/// Frontmatter fields as a JSON object.
fn fields_json(fields: &[(&str, &serde_norway::Value)]) -> Value {
    Value::Object(
        fields
            .iter()
            .map(|(key, val)| ((*key).to_owned(), yaml_json(val)))
            .collect(),
    )
}

/// A YAML value as JSON. Mapping keys that are not strings, and tagged values, are
/// written as `fm` shows them in the human and agent formats; a float that is not finite is `null`.
fn yaml_json(val: &serde_norway::Value) -> Value {
    use serde_norway::Value as Yaml;
    match val {
        Yaml::Null => Value::Null,
        Yaml::Bool(b) => Value::Bool(*b),
        Yaml::Number(n) => n
            .as_i64()
            .map(Value::from)
            .or_else(|| n.as_u64().map(Value::from))
            .or_else(|| {
                n.as_f64()
                    .and_then(serde_json::Number::from_f64)
                    .map(Value::Number)
            })
            .unwrap_or(Value::Null),
        Yaml::String(s) => Value::String(s.clone()),
        Yaml::Sequence(seq) => Value::Array(seq.iter().map(yaml_json).collect()),
        Yaml::Mapping(map) => Value::Object(
            map.iter()
                .map(|(key, val)| {
                    let key = match key {
                        Yaml::String(s) => s.clone(),
                        other => format_yaml_value(other),
                    };
                    (key, yaml_json(val))
                })
                .collect(),
        ),
        Yaml::Tagged(_) => Value::String(format_yaml_value(val)),
    }
}

/// The heading and where to read it.
fn section_ref(s: &Section) -> Value {
    json!({
        "title": s.title,
        "level": s.level,
        "offset": s.offset,
        "limit": s.limit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(root: &str, rel: &str) -> String {
        arg_path(Path::new(root), Path::new(rel))
    }

    #[test]
    fn arg_path_joins_the_typed_argument_with_the_relative_path() {
        assert_eq!(joined("fixtures", "a.md"), "fixtures/a.md");
        assert_eq!(joined("fixtures/", "d/a.md"), "fixtures/d/a.md");
        assert_eq!(joined("../up", "a.md"), "../up/a.md");
    }

    #[test]
    fn arg_path_drops_a_leading_dot() {
        assert_eq!(joined(".", "a.md"), "a.md");
        assert_eq!(joined("./", "a.md"), "a.md");
        assert_eq!(joined("./docs", "a.md"), "docs/a.md");
        assert_eq!(joined("./x.md", ""), "x.md");
    }

    #[test]
    fn arg_path_keeps_an_absolute_root_absolute() {
        assert_eq!(joined("/tmp/docs", "a.md"), "/tmp/docs/a.md");
        assert_eq!(joined("/tmp/docs/", ""), "/tmp/docs");
    }

    #[test]
    fn arg_path_of_a_file_argument_is_the_argument() {
        assert_eq!(joined("fixtures/x.md", ""), "fixtures/x.md");
    }

    #[test]
    fn arg_path_of_the_current_directory_is_a_dot() {
        assert_eq!(joined(".", ""), ".");
        assert_eq!(joined("./", ""), ".");
    }

    #[test]
    fn envelope_is_one_compact_line_with_sorted_keys() {
        let mut buf = Vec::new();
        envelope(&mut buf, "toc", &[json!({"b": 1, "a": "x"})], &json!({})).unwrap();
        assert_eq!(
            String::from_utf8(buf).unwrap(),
            "{\"command\":\"toc\",\"items\":[{\"a\":\"x\",\"b\":1}],\"summary\":{}}\n"
        );
    }

    fn yaml(raw: &str) -> Value {
        let val: serde_norway::Value = serde_norway::from_str(raw).unwrap();
        yaml_json(&val)
    }

    #[test]
    fn yaml_scalars_map_to_json_scalars() {
        assert_eq!(
            yaml(
                "s: x\nn: 5\nneg: -7\nf: 1.5\nwhole: 3.0\nb: true\nz: ~\ne:\nq: \"yes\"\nbig: 18446744073709551615"
            ),
            json!({
                "s": "x", "n": 5, "neg": -7, "f": 1.5, "whole": 3.0, "b": true,
                "z": null, "e": null, "q": "yes", "big": u64::MAX
            })
        );
        assert_eq!(yaml("v: 0x1F\nw: 0o17"), json!({"v": 31, "w": 15}));
    }

    #[test]
    fn yaml_floats_that_are_not_finite_are_null() {
        assert_eq!(
            yaml("a: .inf\nb: -.inf\nc: .nan\nd: [1e3, .inf]"),
            json!({"a": null, "b": null, "c": null, "d": [1000.0, null]})
        );
    }

    #[test]
    fn yaml_collections_map_to_arrays_and_objects() {
        assert_eq!(
            yaml("seq: [a, 1, [x, y]]\nmap:\n  k: v\n  list: [1, 2]\nempty_seq: []\nempty_map: {}"),
            json!({
                "seq": ["a", 1, ["x", "y"]],
                "map": {"k": "v", "list": [1, 2]},
                "empty_seq": [],
                "empty_map": {}
            })
        );
    }

    #[test]
    fn yaml_keys_that_are_not_strings_are_written_as_fm_writes_such_a_value() {
        assert_eq!(
            yaml("m:\n  1: a\n  true: b\n  ~: c\n  1.5: d\n  [1, 2]: e\n  {x: 1}: f"),
            json!({"m": {
                "1": "a", "true": "b", "null": "c", "1.5": "d", "[1, 2]": "e", "x: 1": "f"
            }})
        );
    }

    #[test]
    fn yaml_keys_with_the_same_text_keep_the_later_one() {
        assert_eq!(yaml("m:\n  1: a\n  \"1\": b"), json!({"m": {"1": "b"}}));
    }

    #[test]
    fn yaml_tagged_values_are_the_text_fm_shows() {
        assert_eq!(
            yaml("a: !custom x\nb: !custom\n  k: v\nc: !custom [1, 2]"),
            json!({"a": "!custom x", "b": "!custom\nk: v", "c": "!custom\n- 1\n- 2"})
        );
    }

    #[test]
    fn yaml_multiline_strings_keep_their_line_breaks() {
        assert_eq!(
            yaml("m: |\n  one\n  two\nf: >\n  a\n  b"),
            json!({"m": "one\ntwo\n", "f": "a b"})
        );
    }
}
