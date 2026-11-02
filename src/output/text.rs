//! Plain text reports of map, stats and fm: the human and agent formats print these.

use std::io::{self, Write};

use super::{FmOutput, MapOutput, StatsOutput, fmt_size};

pub fn render_map(output: &MapOutput, w: &mut dyn Write) -> io::Result<()> {
    writeln!(
        w,
        "=== {}/ ({} files, {}K lines) ===",
        output.dir_display,
        output.file_count,
        output.total_lines / 1000,
    )?;

    if !output.hot.is_empty() {
        writeln!(w, "\nHOT (modified last 3 days):")?;
        for hot in &output.hot {
            write!(w, "  {} [{}L]", hot.rel_path.display(), hot.total_lines)?;
            if let Some(topic) = &hot.topic {
                write!(w, " topic={topic}")?;
            }
            if !hot.headings.is_empty() {
                let headings: Vec<String> =
                    hot.headings.iter().map(|h| format!("## {h}")).collect();
                write!(w, " {}", headings.join(", "))?;
            }
            writeln!(w)?;
        }
    }

    if !output.structure.is_empty() {
        writeln!(w, "\nSTRUCTURE:")?;
        for row in &output.structure {
            let coverage = if row.file_count > 0 {
                row.with_frontmatter as f64 / row.file_count as f64 * 100.0
            } else {
                0.0
            };
            let fields_str = if row.fm_fields.is_empty() {
                String::new()
            } else {
                format!(", fields: {}", row.fm_fields.join(", "))
            };
            writeln!(
                w,
                "  {}/ ({} files) -- frontmatter: {:.0}%{}",
                row.dir, row.file_count, coverage, fields_str
            )?;
        }
    }

    if !output.top_topics.is_empty() {
        let top: Vec<String> = output
            .top_topics
            .iter()
            .map(|(k, v)| format!("{k}({v})"))
            .collect();
        writeln!(w, "\nTOP TOPICS: {}", top.join(", "))?;
    }

    writeln!(
        w,
        "TOTAL: {} files, {} with tables, {} with code blocks",
        output.file_count, output.with_tables, output.with_code
    )?;
    Ok(())
}

#[allow(clippy::cast_possible_truncation, reason = "file sizes fit in usize")]
pub fn render_stats(output: &StatsOutput, w: &mut dyn Write) -> io::Result<()> {
    writeln!(w, "=== stats for {}/ ===", output.dir_display)?;
    writeln!(
        w,
        "Files: {} ({} lines, {})",
        output.file_count,
        format_number(output.total_lines),
        fmt_size(output.total_bytes as usize),
    )?;

    let coverage_pct = output.with_frontmatter as f64 / output.file_count as f64 * 100.0;
    writeln!(
        w,
        "Frontmatter: {}/{} ({coverage_pct:.0}% coverage)",
        output.with_frontmatter, output.file_count
    )?;

    if !output.types.is_empty() {
        let types: Vec<String> = output
            .types
            .iter()
            .map(|(k, v)| format!("{k}({v})"))
            .collect();
        writeln!(w, "  type: {}", types.join(", "))?;
    }

    writeln!(
        w,
        "Content: {} with tables, {} with code, {} with lists",
        output.with_tables, output.with_code, output.with_lists
    )?;
    writeln!(
        w,
        "Headings: avg {:.1}/file, max depth {}",
        output.avg_sections, output.max_depth
    )?;
    Ok(())
}

fn format_number(n: usize) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{},{:03}", n / 1000, n % 1000)
    } else {
        n.to_string()
    }
}
pub(super) fn format_yaml_value(val: &serde_norway::Value) -> String {
    match val {
        serde_norway::Value::String(s) => s.clone(),
        serde_norway::Value::Number(n) => n.to_string(),
        serde_norway::Value::Bool(b) => b.to_string(),
        serde_norway::Value::Null => "null".to_owned(),
        serde_norway::Value::Sequence(seq) => {
            let items: Vec<String> = seq.iter().map(format_yaml_value).collect();
            format!("[{}]", items.join(", "))
        }
        serde_norway::Value::Mapping(_) | serde_norway::Value::Tagged(_) => {
            serde_norway::to_string(val)
                .unwrap_or_default()
                .trim()
                .to_owned()
        }
    }
}

pub fn render_fm(output: &FmOutput, w: &mut dyn Write) -> io::Result<()> {
    match output {
        FmOutput::Values { values, .. } => {
            for val in *values {
                writeln!(w, "{val}")?;
            }
        }
        FmOutput::Fields { fields, .. } => {
            for (key, val) in fields {
                writeln!(w, "{}: {}", key, format_yaml_value(val))?;
            }
        }
        FmOutput::Coverage {
            with_frontmatter,
            files,
            ..
        } => {
            writeln!(
                w,
                "{}/{} files have frontmatter ({:.0}%)",
                with_frontmatter,
                files,
                if *files > 0 {
                    f64::from(*with_frontmatter) / f64::from(*files) * 100.0
                } else {
                    0.0
                }
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_format_yaml_value() {
        let raw = concat!(
            "map:\n",
            "  yes_s: \"yes\"\n",
            "  one: \"1\"\n",
            "  empty: \"\"\n",
            "  colon: \"a: b\"\n",
            "  lead: \" x\"\n",
            "  trail: \"x \"\n",
            "  real_bool: true\n",
            "  nul: ~\n",
            "  n: 5\n",
            "  f: 1.5\n",
            "  nested:\n",
            "    k: v\n",
            "multi: \"l1\\nl2\\n\"\n",
            "seq_of_maps:\n",
            "  - x: 1\n",
            "    y: \"yes\"\n",
            "  - z: [1, 2]\n",
            "seq_scalars: [a, \"b c\", \"1\", yes, \"\"]\n",
            "tag: !custom x\n",
            "tag_map: !custom\n",
            "  k: v\n",
            "tag_seq: !custom [1, 2]\n",
        );
        let fm = crate::parse::frontmatter::parse_frontmatter(raw)
            .unwrap()
            .unwrap();
        let shown = |key: &str| format_yaml_value(&fm.fields[key]);

        assert_eq!(
            shown("map"),
            "yes_s: yes\none: '1'\nempty: ''\ncolon: 'a: b'\nlead: ' x'\ntrail: 'x '\nreal_bool: true\nnul: null\nn: 5\nf: 1.5\nnested:\n  k: v"
        );
        assert_eq!(shown("multi"), "l1\nl2\n");
        assert_eq!(shown("seq_of_maps"), "[x: 1\ny: yes, z:\n- 1\n- 2]");
        assert_eq!(shown("seq_scalars"), "[a, b c, 1, yes, ]");
        assert_eq!(shown("tag"), "!custom x");
        assert_eq!(shown("tag_map"), "!custom\nk: v");
        assert_eq!(shown("tag_seq"), "!custom\n- 1\n- 2");
    }

    #[test]
    fn pins_format_yaml_value_numbers() {
        let raw = "a: 1e3\nb: .5\nc: -0.0\nd: .inf\ne: -.inf\nf: .nan\ng: 18446744073709551615\nh: -9223372036854775808\ni: [1e3, .inf, .nan]";
        let fm = crate::parse::frontmatter::parse_frontmatter(raw)
            .unwrap()
            .unwrap();
        let shown = |key: &str| format_yaml_value(&fm.fields[key]);
        assert_eq!(shown("a"), "1000.0");
        assert_eq!(shown("b"), "0.5");
        assert_eq!(shown("c"), "-0.0");
        assert_eq!(shown("d"), ".inf");
        assert_eq!(shown("e"), "-.inf");
        assert_eq!(shown("f"), ".nan");
        assert_eq!(shown("g"), u64::MAX.to_string());
        assert_eq!(shown("h"), i64::MIN.to_string());
        assert_eq!(shown("i"), "[1000.0, .inf, .nan]");
    }
}
