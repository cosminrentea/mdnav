use std::io::{self, Write};

use serde_json::{Value, json};

use super::view::LINK_KIND;
use super::{
    AggOutput, AtOutput, FindOutput, LinksOutput, PartsOutput, SecOutput, TocDirOutput,
    TocFileOutput,
};

pub fn render_toc_file(output: &TocFileOutput, w: &mut dyn Write) -> io::Result<()> {
    let sections: Vec<Value> = output
        .sections
        .iter()
        .map(|s| {
            json!({
                "title": s.title,
                "level": s.level,
                "offset": s.offset,
                "limit": s.limit,
                "features": features_json(&s.features),
            })
        })
        .collect();

    let doc = json!({
        "path": output.path.display().to_string(),
        "sections": sections,
    });
    writeln!(w, "{doc:#}")?;
    Ok(())
}

pub fn render_toc_dir(output: &TocDirOutput, w: &mut dyn Write) -> io::Result<()> {
    let entries: Vec<Value> = output
        .entries
        .iter()
        .map(|e| {
            let subs: Vec<Value> = e
                .sub_headings
                .iter()
                .map(|s| {
                    json!({
                        "title": s.title,
                        "level": s.level,
                        "offset": s.offset,
                        "limit": s.limit,
                    })
                })
                .collect();
            json!({
                "path": e.rel_path.display().to_string(),
                "total_lines": e.total_lines,
                "byte_size": e.byte_size,
                "first_heading": e.first_heading,
                "sub_headings": subs,
            })
        })
        .collect();

    let doc = json!({
        "total_files": output.total_files,
        "entries": entries,
    });
    writeln!(w, "{doc:#}")?;
    Ok(())
}

pub fn render_sec(output: &SecOutput, w: &mut dyn Write) -> io::Result<()> {
    let matches: Vec<Value> = output
        .matches
        .iter()
        .map(|m| {
            json!({
                "title": m.title,
                "offset": m.offset,
                "limit": m.limit,
                "content": m.content,
            })
        })
        .collect();

    let doc = json!({
        "path": output.path.display().to_string(),
        "matches": matches,
    });
    writeln!(w, "{doc:#}")?;
    Ok(())
}

pub fn render_at(output: &AtOutput, w: &mut dyn Write) -> io::Result<()> {
    let doc = json!({
        "path": output.path.display().to_string(),
        "breadcrumb": output.breadcrumb,
        "section": {
            "title": output.section.title,
            "level": output.section.level,
            "offset": output.section.offset,
            "limit": output.section.limit,
            "features": features_json(&output.section.features),
        },
        "content": output.content,
    });
    writeln!(w, "{doc:#}")?;
    Ok(())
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
    for file in &output.files {
        let sections: Vec<Value> = file
            .sections
            .iter()
            .map(|s| {
                json!({
                    "title": s.title,
                    "level": s.level,
                    "offset": s.offset,
                    "limit": s.limit,
                })
            })
            .collect();
        writeln!(
            w,
            "{}",
            json!({
                "path": file.rel_path.display().to_string(),
                "total_lines": file.total_lines,
                "byte_size": file.byte_size,
                "sections": sections,
            })
        )?;
    }
    Ok(())
}

pub fn render_links(output: &LinksOutput, w: &mut dyn Write) -> io::Result<()> {
    for row in &output.rows {
        writeln!(
            w,
            "{}",
            json!({
                "file": row.file.display().to_string(),
                "line": row.line,
                "target": row.target,
                "kind": LINK_KIND,
                "status": row.status.as_str(),
            })
        )?;
    }
    Ok(())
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
