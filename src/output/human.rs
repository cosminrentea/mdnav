use std::io::{self, Write};

use owo_colors::OwoColorize;

use super::{
    AggOutput, AtOutput, FindOutput, PartsOutput, SecOutput, Streams, TocDirOutput, TocFileOutput,
    fmt_size, headings_suffix, range_label,
};

pub fn render_toc_file(output: &TocFileOutput, w: &mut dyn Write) -> io::Result<()> {
    for section in &output.sections {
        let indent = "  ".repeat((section.level - output.min_level) as usize);
        writeln!(
            w,
            "{}{} {} {}",
            indent,
            "-".dimmed(),
            section.title.bold(),
            range_label(section.offset, section.limit).dimmed(),
        )?;
    }
    Ok(())
}

pub fn render_toc_dir(output: &TocDirOutput, s: &mut Streams<'_>) -> io::Result<()> {
    for entry in &output.entries {
        writeln!(
            s.out,
            "{} {} -- {}",
            entry.rel_path.display().to_string().bold(),
            format!(
                "({} lines, {})",
                entry.total_lines,
                fmt_size(entry.byte_size)
            )
            .dimmed(),
            entry.first_heading.green(),
        )?;

        for sub in &entry.sub_headings {
            let indent = "  ".repeat((sub.level - entry.min_level) as usize);
            writeln!(s.out, "  {}{}", indent, sub.title)?;
        }
    }

    writeln!(
        s.err,
        "\n{}",
        format!("{} files", output.total_files).dimmed()
    )?;
    Ok(())
}

pub fn render_sec(output: &SecOutput, w: &mut dyn Write) -> io::Result<()> {
    let mut first = true;
    for m in &output.matches {
        if !first {
            writeln!(w, "\n{}\n", "---".dimmed())?;
        }
        first = false;
        write!(w, "{}", m.content)?;
    }
    Ok(())
}

pub fn render_at(output: &AtOutput, s: &mut Streams<'_>) -> io::Result<()> {
    writeln!(s.err, "[{}]", output.breadcrumb.join(" > ").blue())?;
    write!(s.out, "{}", output.content)?;
    Ok(())
}

#[allow(clippy::cast_possible_truncation, reason = "file sizes fit in usize")]
pub fn render_find(output: &FindOutput, w: &mut dyn Write) -> io::Result<()> {
    for file in &output.files {
        writeln!(
            w,
            "{} {}",
            file.rel_path.display().to_string().bold(),
            format!(
                "({} lines, {})",
                file.total_lines,
                fmt_size(file.byte_size as usize)
            )
            .dimmed(),
        )?;
        for s in &file.sections {
            let indent = "  ".repeat((s.level.saturating_sub(1)) as usize);
            writeln!(
                w,
                "  {}{} {}",
                indent,
                s.title,
                range_label(s.offset, s.limit).dimmed(),
            )?;
        }
    }
    Ok(())
}

pub fn render_parts(output: &PartsOutput, w: &mut dyn Write) -> io::Result<()> {
    for e in &output.entries {
        writeln!(
            w,
            "{} {} {}{}",
            format!("Entry {}", e.index).bold(),
            range_label(e.offset, e.limit).dimmed(),
            e.frontmatter,
            headings_suffix(&e.headings),
        )?;
    }
    Ok(())
}

pub fn render_agg(output: &AggOutput, w: &mut dyn Write) -> io::Result<()> {
    for m in &output.sections {
        writeln!(
            w,
            "{} {}",
            format!(
                "[{}:{},{}]",
                m.rel_path.display(),
                m.section.offset,
                m.section.limit
            )
            .dimmed(),
            m.section.title.bold(),
        )?;
        writeln!(w, "{}\n", m.content)?;
    }
    Ok(())
}
