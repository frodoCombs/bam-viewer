use std::path::Path;

use anyhow::{Context, Result};
use noodles::bam;
use noodles::bgzf;
use noodles::core::Region;
use noodles::sam::alignment::record::cigar::op::Kind;
use noodles::sam::alignment::record::cigar::Op;
use noodles::sam::Header;

use crate::alignment::{
    cigar_to_aligned_bases, AlignmentEntry, CigarOp, PileupData,
};

pub struct BamReader {
    reader: bam::io::IndexedReader<bgzf::Reader<std::fs::File>>,
    header: Header,
    chrom_names: Vec<String>,
    chrom_lengths: Vec<usize>,
}

impl BamReader {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let mut reader = bam::io::indexed_reader::Builder::default()
            .build_from_path(path.as_ref())
            .with_context(|| {
                format!(
                    "Failed to open BAM file: {}. Ensure .bai index exists.",
                    path.as_ref().display()
                )
            })?;

        let header = reader.read_header()?;

        let mut chrom_names = Vec::new();
        let mut chrom_lengths = Vec::new();
        for (name, metadata) in header.reference_sequences().iter() {
            let name_str = std::str::from_utf8(name)
                .unwrap_or("unknown")
                .to_string();
            chrom_names.push(name_str);
            chrom_lengths.push(metadata.length().get());
        }

        Ok(Self {
            reader,
            header,
            chrom_names,
            chrom_lengths,
        })
    }

    pub fn chrom_names(&self) -> &[String] {
        &self.chrom_names
    }

    pub fn chrom_lengths(&self) -> &[usize] {
        &self.chrom_lengths
    }

    /// Query a region and build pileup data.
    /// `ref_seq` is the optional reference sequence for the entire chromosome.
    pub fn query_region(
        &mut self,
        chrom: &str,
        start: usize, // 1-based
        end: usize,   // 1-based, inclusive
        ref_seq: Option<&[u8]>,
    ) -> Result<PileupData> {
        let region_str = format!("{}:{}-{}", chrom, start, end);
        let region: Region = region_str
            .parse()
            .with_context(|| format!("Invalid region: {}", region_str))?;

        let query = self.reader.query(&self.header, &region)?;

        let mut rows = Vec::new();

        for result in query {
            let record: bam::Record = result?;

            let flags = record.flags();
            if flags.is_unmapped() {
                continue;
            }

            let alignment_start: usize = match record.alignment_start() {
                Some(Ok(pos)) => pos.get(),
                _ => continue,
            };

            let read_name = record
                .name()
                .map(|n| String::from_utf8_lossy(n.as_ref()).to_string())
                .unwrap_or_else(|| "*".to_string());

            let mapq = record
                .mapping_quality()
                .map(u8::from)
                .unwrap_or(255);

            let is_reverse = flags.is_reverse_complemented();

            // Collect sequence
            let seq: Vec<u8> = record.sequence().iter().collect();

            // Collect CIGAR ops
            let mut cigar_ops = Vec::new();
            for op_result in record.cigar().iter() {
                let op: Op = op_result?;
                let kind = match op.kind() {
                    Kind::Match => CigarOp::Match,
                    Kind::Insertion => CigarOp::Insertion,
                    Kind::Deletion => CigarOp::Deletion,
                    Kind::Skip => CigarOp::Skip,
                    Kind::SoftClip => CigarOp::SoftClip,
                    Kind::HardClip => CigarOp::HardClip,
                    Kind::Pad => CigarOp::Pad,
                    Kind::SequenceMatch => CigarOp::SeqMatch,
                    Kind::SequenceMismatch => CigarOp::SeqMismatch,
                };
                cigar_ops.push((kind, op.len()));
            }

            // ref_offset: how many bases into the ref slice does this read start?
            // alignment_start is 1-based, start is 1-based viewport start
            let ref_offset = if alignment_start >= start {
                alignment_start - start
            } else {
                0
            };

            let ref_slice = ref_seq.map(|r| {
                // ref_seq covers the whole chromosome, 0-indexed
                // We need ref bases starting at (start - 1) in 0-based
                let chr_offset = start.saturating_sub(1);
                if chr_offset < r.len() {
                    &r[chr_offset..]
                } else {
                    &r[r.len()..]
                }
            });

            let bases = cigar_to_aligned_bases(
                &cigar_ops,
                &seq,
                ref_slice,
                ref_offset,
            );

            rows.push(AlignmentEntry {
                read_name,
                ref_start: alignment_start,
                bases,
                mapq,
                is_reverse,
            });
        }

        // Sort rows by reference start position
        rows.sort_by_key(|r| r.ref_start);

        Ok(PileupData {
            ref_name: chrom.to_string(),
            ref_start: start,
            ref_sequence: ref_seq.map(|r| {
                let s = start.saturating_sub(1);
                let e = end.min(r.len());
                if s < e {
                    r[s..e].to_vec()
                } else {
                    Vec::new()
                }
            }),
            rows,
        })
    }
}
