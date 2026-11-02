use std::path::PathBuf;

use super::Outcome;
use crate::cli::{LinksArgs, OutputFormat};
use crate::error::{MddError, Result};
use crate::output::{self, LinkRow, LinkStatus, LinksOutput, Streams};
use crate::parse::Link;
use crate::query::{self, Options};

pub fn run(
    args: &LinksArgs,
    format: OutputFormat,
    opts: Options,
    streams: &mut Streams<'_>,
) -> Result<Outcome> {
    let LinksArgs {
        path,
        check,
        broken,
    } = args;
    let (check, broken) = (*check, *broken);
    if !path.exists() {
        return Err(MddError::FileNotFound { path: path.clone() });
    }

    let check = check || broken;

    let all_links: Vec<(PathBuf, Vec<Link>)> = if path.is_dir() {
        query::scan(path, opts)?
            .parsed
            .into_iter()
            .filter(|(_, md)| !md.links.is_empty())
            .map(|(p, md)| {
                let rel = p.strip_prefix(path).unwrap_or(&p).to_path_buf();
                (rel, md.links)
            })
            .collect()
    } else {
        let md = query::parse_checked(path, opts)?;
        let rel = path.file_name().map_or_else(|| path.clone(), PathBuf::from);
        vec![(rel, md.links)]
    };

    let mut total = 0usize;
    let mut broken_count = 0usize;
    let mut rows: Vec<LinkRow> = Vec::new();

    for (rel_path, links) in &all_links {
        for link in links {
            total += 1;
            let status = if check {
                match &link.resolved_path {
                    None => LinkStatus::External,
                    Some(resolved) => {
                        if resolved.exists() {
                            LinkStatus::Ok
                        } else {
                            broken_count += 1;
                            LinkStatus::Broken
                        }
                    }
                }
            } else {
                LinkStatus::Unchecked
            };

            if broken && !matches!(status, LinkStatus::Broken) {
                continue;
            }

            rows.push(LinkRow {
                file: rel_path,
                line: link.line,
                target: &link.target,
                status,
            });
        }
    }

    output::emit(format, &LinksOutput { rows }, streams)?;

    if check {
        writeln!(streams.err, "\n{total} links total, {broken_count} broken")
    } else {
        writeln!(streams.err, "\n{total} links total")
    }
    .map_err(MddError::Output)?;

    if broken_count > 0 {
        return Ok(Outcome::BrokenLinks);
    }
    Ok(Outcome::Found)
}
