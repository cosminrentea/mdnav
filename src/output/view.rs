//! Typed output of each command, and how each renders in every format.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::{Render, agent, human, json};
use crate::parse::Section;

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

pub struct TocDirOutput {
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
    pub files: Vec<FindFile<'a>>,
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
}

// -- AT output types --

pub struct AtOutput<'a> {
    pub path: &'a Path,
    pub breadcrumb: Vec<String>,
    pub section: &'a Section,
    pub content: String,
}

impl Render for TocFileOutput<'_> {
    fn human(&self, w: &mut dyn Write) -> io::Result<()> {
        human::render_toc_file(self, w)
    }
    fn agent(&self, w: &mut dyn Write) -> io::Result<()> {
        agent::render_toc_file(self, w)
    }
    fn json(&self, w: &mut dyn Write) -> io::Result<()> {
        json::render_toc_file(self, w)
    }
}

impl Render for TocDirOutput {
    fn human(&self, w: &mut dyn Write) -> io::Result<()> {
        human::render_toc_dir(self, w)
    }
    fn agent(&self, w: &mut dyn Write) -> io::Result<()> {
        agent::render_toc_dir(self, w)
    }
    fn json(&self, w: &mut dyn Write) -> io::Result<()> {
        json::render_toc_dir(self, w)
    }
}

impl Render for FindOutput<'_> {
    fn human(&self, w: &mut dyn Write) -> io::Result<()> {
        human::render_find(self, w)
    }
    fn agent(&self, w: &mut dyn Write) -> io::Result<()> {
        agent::render_find(self, w)
    }
    fn json(&self, w: &mut dyn Write) -> io::Result<()> {
        json::render_find(self, w)
    }
}

impl Render for SecOutput<'_> {
    fn human(&self, w: &mut dyn Write) -> io::Result<()> {
        human::render_sec(self, w)
    }
    fn agent(&self, w: &mut dyn Write) -> io::Result<()> {
        agent::render_sec(self, w)
    }
    fn json(&self, w: &mut dyn Write) -> io::Result<()> {
        json::render_sec(self, w)
    }
}

impl Render for AtOutput<'_> {
    fn human(&self, w: &mut dyn Write) -> io::Result<()> {
        human::render_at(self, w)
    }
    fn agent(&self, w: &mut dyn Write) -> io::Result<()> {
        agent::render_at(self, w)
    }
    fn json(&self, w: &mut dyn Write) -> io::Result<()> {
        json::render_at(self, w)
    }
}
