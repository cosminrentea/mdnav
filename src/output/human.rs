use std::io::{self, Write};

use owo_colors::OwoColorize;

use super::{AtOutput, SecOutput, TocDirOutput, TocFileOutput, fmt_size};

pub fn render_toc_file(output: &TocFileOutput, w: &mut dyn Write) -> io::Result<()> {
    for section in &output.sections {
        let indent = "  ".repeat((section.level - output.min_level) as usize);
        writeln!(
            w,
            "{}{} {} {}",
            indent,
            "-".dimmed(),
            section.title.bold(),
            format!("(offset={}, limit={})", section.offset, section.limit).dimmed(),
        )?;
    }
    Ok(())
}

pub fn render_toc_dir(output: &TocDirOutput, w: &mut dyn Write) -> io::Result<()> {
    for entry in &output.entries {
        writeln!(
            w,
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

        for s in &entry.sub_headings {
            let indent = "  ".repeat((s.level - entry.min_level) as usize);
            writeln!(w, "  {}{}", indent, s.title)?;
        }
    }

    eprintln!("\n{}", format!("{} files", output.total_files).dimmed());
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

pub fn render_at(output: &AtOutput, w: &mut dyn Write) -> io::Result<()> {
    eprintln!("[{}]", output.breadcrumb.join(" > ").blue());
    write!(w, "{}", output.content)?;
    Ok(())
}
