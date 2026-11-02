//! Typed output of each command, and how each renders in every format.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

use super::{Render, Streams, agent, human, json, text};
use crate::parse::Section;

/// Implements [`Render`] for a view whose commands ignore `-f`: every format prints the same text.
macro_rules! impl_render_as_text {
    ($view:ty, $render:path) => {
        impl Render for $view {
            fn human(&self, s: &mut Streams<'_>) -> io::Result<()> {
                $render(self, s.out)
            }
            fn agent(&self, s: &mut Streams<'_>) -> io::Result<()> {
                $render(self, s.out)
            }
            fn json(&self, s: &mut Streams<'_>) -> io::Result<()> {
                $render(self, s.out)
            }
        }
    };
}

// -- TOC output types --

pub struct TocFileOutput<'a> {
    pub path: &'a Path,
    pub sections: Vec<&'a Section>,
    pub min_level: u8,
}

pub struct TocDirEntry {
    pub rel_path: PathBuf,
    pub total_lines: usize,
    pub byte_size: usize,
    pub first_heading: String,
    pub sub_headings: Vec<Section>,
    pub min_level: u8,
}

pub struct TocDirOutput<'a> {
    /// The directory as typed on the command line.
    pub root: &'a Path,
    pub entries: Vec<TocDirEntry>,
    pub total_files: usize,
}

// -- FIND output types --

pub struct FindFile<'a> {
    pub rel_path: &'a Path,
    pub total_lines: usize,
    pub byte_size: u64,
    pub sections: Vec<&'a Section>,
}

pub struct FindOutput<'a> {
    /// The directory as typed on the command line.
    pub root: &'a Path,
    pub files: Vec<FindFile<'a>>,
}

// -- LINKS output types --

#[derive(Clone, Copy)]
pub enum LinkStatus {
    Ok,
    Broken,
    External,
    Unchecked,
}

impl LinkStatus {
    /// The status word shown next to a link; empty when the link was not checked.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Broken => "BROKEN",
            Self::External => "External",
            Self::Unchecked => "",
        }
    }
}

pub struct LinkRow<'a> {
    /// The file name or the path below the directory argument, as the agent format shows it.
    pub file: &'a Path,
    /// The file below the argument: empty when the argument is the file itself.
    pub rel: &'a Path,
    pub line: usize,
    pub target: &'a str,
    pub status: LinkStatus,
}

pub struct LinksOutput<'a> {
    /// The file or directory as typed on the command line.
    pub root: &'a Path,
    pub rows: Vec<LinkRow<'a>>,
    /// Every link found, whether or not it is in `rows`.
    pub total: usize,
    /// How many local targets do not exist; `None` when the links were not checked.
    pub broken: Option<usize>,
}

/// Every link is a Markdown link.
pub(super) const LINK_KIND: &str = "Markdown";

// -- PARTS output types --

pub struct PartsEntry<'a> {
    /// 1-based position of the entry in the file.
    pub index: usize,
    pub offset: usize,
    pub limit: usize,
    /// `key=value` pairs of the entry's frontmatter, comma separated.
    pub frontmatter: String,
    /// The fields behind `frontmatter`, for the JSON format.
    pub fields: Vec<(&'a str, &'a serde_norway::Value)>,
    /// The entry's first headings.
    pub headings: Vec<&'a Section>,
}

pub struct PartsOutput<'a> {
    /// File name shown by the agent format.
    pub file: String,
    /// The file as typed on the command line.
    pub path: &'a Path,
    pub entries: Vec<PartsEntry<'a>>,
    /// How many entries the file has, whether or not they are in `entries`.
    pub total: usize,
}

// -- AGG output types --

/// A section with its content and the file it came from.
pub struct AggSection<'a> {
    pub rel_path: &'a Path,
    pub section: &'a Section,
    pub content: String,
}

pub struct AggOutput<'a> {
    /// The directory as typed on the command line.
    pub root: &'a Path,
    pub sections: Vec<AggSection<'a>>,
    /// Lines of the sections in `sections`.
    pub lines: usize,
    /// Matching sections left out because of the budget, and their lines.
    pub truncated_sections: usize,
    pub truncated_lines: usize,
}

// -- MAP output types --

/// A recently modified file.
pub struct HotFile<'a> {
    pub rel_path: &'a Path,
    pub total_lines: usize,
    pub topic: Option<String>,
    /// Titles of the file's second to fourth sections.
    pub headings: Vec<&'a str>,
}

/// A subdirectory and how many of its files have frontmatter.
pub struct StructureRow<'a> {
    pub dir: &'a str,
    pub file_count: usize,
    pub with_frontmatter: usize,
    pub fm_fields: Vec<&'a str>,
}

pub struct MapOutput<'a> {
    /// The directory as typed on the command line.
    pub root: &'a Path,
    pub dir_display: String,
    pub file_count: usize,
    pub total_lines: usize,
    pub hot: Vec<HotFile<'a>>,
    /// Empty when the directory has no subdirectories.
    pub structure: Vec<StructureRow<'a>>,
    /// Most frequent topics first.
    pub top_topics: Vec<(String, usize)>,
    pub with_tables: usize,
    pub with_code: usize,
}

// -- STATS output types --

pub struct StatsOutput<'a> {
    /// The directory as typed on the command line.
    pub root: &'a Path,
    pub dir_display: String,
    pub file_count: usize,
    pub total_lines: usize,
    pub total_bytes: u64,
    pub with_frontmatter: usize,
    /// Frontmatter `type` values, most frequent first.
    pub types: Vec<(&'a str, usize)>,
    pub with_tables: usize,
    pub with_code: usize,
    pub with_lists: usize,
    pub avg_sections: f64,
    pub max_depth: u8,
}

// -- FM output types --

pub enum FmOutput<'a> {
    /// `fm --list-values`: the distinct values of one field.
    Values(&'a BTreeSet<String>),
    /// `fm <file>`: every frontmatter field in document order.
    Fields(Vec<(&'a str, &'a serde_norway::Value)>),
    /// `fm <dir>`: how many Markdown files have frontmatter.
    Coverage { with_frontmatter: u32, files: u32 },
}

// -- SEC output types --

pub struct SecMatch {
    pub title: String,
    pub offset: usize,
    pub limit: usize,
    pub content: String,
}

pub struct SecOutput<'a> {
    pub path: &'a Path,
    pub matches: Vec<SecMatch>,
    /// The patterns, as typed, that matched no section.
    pub unmatched: Vec<&'a str>,
}

// -- AT output types --

pub struct AtOutput<'a> {
    pub path: &'a Path,
    pub breadcrumb: Vec<String>,
    pub section: &'a Section,
    pub content: String,
}

impl Render for TocFileOutput<'_> {
    fn human(&self, s: &mut Streams<'_>) -> io::Result<()> {
        human::render_toc_file(self, s.out)
    }
    fn agent(&self, s: &mut Streams<'_>) -> io::Result<()> {
        agent::render_toc_file(self, s.out)
    }
    fn json(&self, s: &mut Streams<'_>) -> io::Result<()> {
        json::render_toc_file(self, s.out)
    }
}

impl Render for TocDirOutput<'_> {
    fn human(&self, s: &mut Streams<'_>) -> io::Result<()> {
        human::render_toc_dir(self, s)
    }
    fn agent(&self, s: &mut Streams<'_>) -> io::Result<()> {
        agent::render_toc_dir(self, s)
    }
    fn json(&self, s: &mut Streams<'_>) -> io::Result<()> {
        json::render_toc_dir(self, s.out)
    }
}

impl Render for FindOutput<'_> {
    fn human(&self, s: &mut Streams<'_>) -> io::Result<()> {
        human::render_find(self, s.out)
    }
    fn agent(&self, s: &mut Streams<'_>) -> io::Result<()> {
        agent::render_find(self, s.out)
    }
    fn json(&self, s: &mut Streams<'_>) -> io::Result<()> {
        json::render_find(self, s.out)
    }
}

impl Render for LinksOutput<'_> {
    fn human(&self, s: &mut Streams<'_>) -> io::Result<()> {
        agent::render_links(self, s.out)
    }
    fn agent(&self, s: &mut Streams<'_>) -> io::Result<()> {
        agent::render_links(self, s.out)
    }
    fn json(&self, s: &mut Streams<'_>) -> io::Result<()> {
        json::render_links(self, s.out)
    }
}

impl Render for PartsOutput<'_> {
    fn human(&self, s: &mut Streams<'_>) -> io::Result<()> {
        human::render_parts(self, s.out)
    }
    fn agent(&self, s: &mut Streams<'_>) -> io::Result<()> {
        agent::render_parts(self, s.out)
    }
    fn json(&self, s: &mut Streams<'_>) -> io::Result<()> {
        json::render_parts(self, s.out)
    }
}

impl Render for AggOutput<'_> {
    fn human(&self, s: &mut Streams<'_>) -> io::Result<()> {
        human::render_agg(self, s.out)
    }
    fn agent(&self, s: &mut Streams<'_>) -> io::Result<()> {
        agent::render_agg(self, s.out)
    }
    fn json(&self, s: &mut Streams<'_>) -> io::Result<()> {
        json::render_agg(self, s.out)
    }
}

impl Render for MapOutput<'_> {
    fn human(&self, s: &mut Streams<'_>) -> io::Result<()> {
        text::render_map(self, s.out)
    }
    fn agent(&self, s: &mut Streams<'_>) -> io::Result<()> {
        text::render_map(self, s.out)
    }
    fn json(&self, s: &mut Streams<'_>) -> io::Result<()> {
        json::render_map(self, s.out)
    }
}

impl Render for StatsOutput<'_> {
    fn human(&self, s: &mut Streams<'_>) -> io::Result<()> {
        text::render_stats(self, s.out)
    }
    fn agent(&self, s: &mut Streams<'_>) -> io::Result<()> {
        text::render_stats(self, s.out)
    }
    fn json(&self, s: &mut Streams<'_>) -> io::Result<()> {
        json::render_stats(self, s.out)
    }
}
impl_render_as_text!(FmOutput<'_>, text::render_fm);

impl Render for SecOutput<'_> {
    fn human(&self, s: &mut Streams<'_>) -> io::Result<()> {
        human::render_sec(self, s.out)
    }
    fn agent(&self, s: &mut Streams<'_>) -> io::Result<()> {
        agent::render_sec(self, s.out)
    }
    fn json(&self, s: &mut Streams<'_>) -> io::Result<()> {
        json::render_sec(self, s.out)
    }
}

impl Render for AtOutput<'_> {
    fn human(&self, s: &mut Streams<'_>) -> io::Result<()> {
        human::render_at(self, s)
    }
    fn agent(&self, s: &mut Streams<'_>) -> io::Result<()> {
        agent::render_at(self, s.out)
    }
    fn json(&self, s: &mut Streams<'_>) -> io::Result<()> {
        json::render_at(self, s.out)
    }
}
