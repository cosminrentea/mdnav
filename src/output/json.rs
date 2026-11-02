use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

use serde_json::{Value, json};

use super::view::LINK_KIND;
use super::{
    AggOutput, AtOutput, FindOutput, LinksOutput, PartsOutput, SecOutput, TocDirOutput,
    TocFileOutput,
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
    for e in &output.entries {
        let headings: Vec<&str> = e.headings.iter().map(|s| s.title.as_str()).collect();
        writeln!(
            w,
            "{}",
            json!({
                "index": e.index,
                "offset": e.offset,
                "limit": e.limit,
                "frontmatter": e.frontmatter,
                "headings": headings,
            })
        )?;
    }
    Ok(())
}

pub fn render_agg(output: &AggOutput, w: &mut dyn Write) -> io::Result<()> {
    let sections: Vec<Value> = output
        .sections
        .iter()
        .map(|m| {
            json!({
                "path": m.rel_path.display().to_string(),
                "title": m.section.title,
                "offset": m.section.offset,
                "limit": m.section.limit,
                "content": m.content,
            })
        })
        .collect();
    writeln!(w, "{:#}", Value::Array(sections))?;
    Ok(())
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
}
