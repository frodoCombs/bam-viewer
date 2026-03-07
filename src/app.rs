use std::collections::HashMap;

use anyhow::Result;

use crate::alignment::PileupData;
use crate::bam::BamReader;

pub struct App {
    pub bam: BamReader,
    pub ref_seqs: HashMap<String, Vec<u8>>,
    pub chrom_idx: usize,
    pub viewport_start: usize, // 1-based
    pub viewport_width: usize,
    pub scroll_y: usize,
    pub pileup: Option<PileupData>,
    pub dirty: bool,
    pub show_help: bool,
    pub goto_input: Option<String>,
    pub running: bool,
}

impl App {
    pub fn new(bam: BamReader, ref_seqs: HashMap<String, Vec<u8>>) -> Self {
        Self {
            bam,
            ref_seqs,
            chrom_idx: 0,
            viewport_start: 1,
            viewport_width: 80,
            scroll_y: 0,
            pileup: None,
            dirty: true,
            show_help: false,
            goto_input: None,
            running: true,
        }
    }

    pub fn current_chrom(&self) -> &str {
        &self.bam.chrom_names()[self.chrom_idx]
    }

    pub fn current_chrom_len(&self) -> usize {
        self.bam.chrom_lengths()[self.chrom_idx]
    }

    pub fn num_chroms(&self) -> usize {
        self.bam.chrom_names().len()
    }

    pub fn viewport_end(&self) -> usize {
        (self.viewport_start + self.viewport_width - 1).min(self.current_chrom_len())
    }

    pub fn scroll_left(&mut self, n: usize) {
        if self.viewport_start > n {
            self.viewport_start -= n;
        } else {
            self.viewport_start = 1;
        }
        self.dirty = true;
    }

    pub fn scroll_right(&mut self, n: usize) {
        let max_start = self.current_chrom_len().saturating_sub(self.viewport_width) + 1;
        self.viewport_start = (self.viewport_start + n).min(max_start.max(1));
        self.dirty = true;
    }

    pub fn scroll_up(&mut self, n: usize) {
        self.scroll_y = self.scroll_y.saturating_sub(n);
    }

    pub fn scroll_down(&mut self, n: usize) {
        let max_y = self
            .pileup
            .as_ref()
            .map(|p| p.rows.len().saturating_sub(1))
            .unwrap_or(0);
        self.scroll_y = (self.scroll_y + n).min(max_y);
    }

    pub fn next_chrom(&mut self) {
        if self.chrom_idx + 1 < self.num_chroms() {
            self.chrom_idx += 1;
            self.viewport_start = 1;
            self.scroll_y = 0;
            self.dirty = true;
        }
    }

    pub fn prev_chrom(&mut self) {
        if self.chrom_idx > 0 {
            self.chrom_idx -= 1;
            self.viewport_start = 1;
            self.scroll_y = 0;
            self.dirty = true;
        }
    }

    pub fn goto_position(&mut self, pos: usize) {
        let clamped = pos.max(1).min(self.current_chrom_len());
        self.viewport_start = clamped;
        self.scroll_y = 0;
        self.dirty = true;
    }

    pub fn set_viewport_width(&mut self, width: usize) {
        if width != self.viewport_width {
            self.viewport_width = width.max(1);
            self.dirty = true;
        }
    }

    pub fn reload_pileup(&mut self) -> Result<()> {
        if !self.dirty {
            return Ok(());
        }

        let chrom = self.current_chrom().to_string();
        let start = self.viewport_start;
        let end = self.viewport_end();

        let ref_seq = self.ref_seqs.get(&chrom).map(|v| v.as_slice());

        let pileup = self.bam.query_region(&chrom, start, end, ref_seq)?;
        self.pileup = Some(pileup);
        self.dirty = false;

        Ok(())
    }
}
