use ratatui::style::{Color, Modifier, Style};

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum AlignedBase {
    Match(u8),
    Mismatch(u8, u8), // (read_base, ref_base)
    Deletion,
    Insertion(Vec<u8>),
    SoftClip(u8),
    Gap,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct AlignmentEntry {
    pub read_name: String,
    pub ref_start: usize,
    pub bases: Vec<AlignedBase>,
    pub mapq: u8,
    pub is_reverse: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct PileupData {
    pub ref_name: String,
    pub ref_start: usize,
    pub ref_sequence: Option<Vec<u8>>,
    pub rows: Vec<AlignmentEntry>,
}

impl AlignedBase {
    pub fn display_char(&self, is_reverse: bool) -> char {
        match self {
            AlignedBase::Match(_) => {
                if is_reverse {
                    ','
                } else {
                    '.'
                }
            }
            AlignedBase::Mismatch(read_base, _) => {
                let c = (*read_base as char).to_ascii_uppercase();
                if is_reverse {
                    c.to_ascii_lowercase()
                } else {
                    c
                }
            }
            AlignedBase::Deletion => '-',
            AlignedBase::Insertion(_) => '+',
            AlignedBase::SoftClip(_) => ' ',
            AlignedBase::Gap => ' ',
        }
    }

    pub fn style(&self, is_reverse: bool) -> Style {
        match self {
            AlignedBase::Match(_) => Style::default().fg(Color::DarkGray),
            AlignedBase::Mismatch(read_base, _) => {
                let color = base_color(*read_base);
                if is_reverse {
                    Style::default().fg(color).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(color).add_modifier(Modifier::BOLD)
                }
            }
            AlignedBase::Deletion => Style::default().fg(Color::Gray),
            AlignedBase::Insertion(_) => Style::default().fg(Color::Magenta),
            AlignedBase::SoftClip(_) => Style::default().fg(Color::DarkGray),
            AlignedBase::Gap => Style::default(),
        }
    }
}

pub fn base_color(base: u8) -> Color {
    match base.to_ascii_uppercase() {
        b'A' => Color::Green,
        b'C' => Color::Blue,
        b'G' => Color::Yellow,
        b'T' => Color::Red,
        _ => Color::White,
    }
}

pub fn ref_base_style(base: u8) -> Style {
    Style::default()
        .fg(base_color(base))
        .add_modifier(Modifier::BOLD)
}

/// Walk CIGAR operations to produce a Vec<AlignedBase> for one read.
pub fn cigar_to_aligned_bases(
    cigar: &[(CigarOp, usize)],
    read_seq: &[u8],
    ref_seq: Option<&[u8]>,
    ref_offset: usize, // 0-based index into `ref_seq` of the read's first aligned base
) -> Vec<AlignedBase> {
    let mut result = Vec::new();
    let mut read_pos: usize = 0;
    let mut ref_pos: usize = 0;

    for &(op, len) in cigar {
        match op {
            CigarOp::Match | CigarOp::SeqMatch | CigarOp::SeqMismatch => {
                for _ in 0..len {
                    let read_base = read_seq.get(read_pos).copied().unwrap_or(b'N');
                    let abs_ref_pos = ref_offset + ref_pos;
                    if let Some(ref_s) = ref_seq {
                        if let Some(&rb) = ref_s.get(abs_ref_pos) {
                            if read_base.to_ascii_uppercase() == rb.to_ascii_uppercase() {
                                result.push(AlignedBase::Match(read_base));
                            } else {
                                result.push(AlignedBase::Mismatch(read_base, rb));
                            }
                        } else {
                            result.push(AlignedBase::Match(read_base));
                        }
                    } else {
                        // No reference: treat everything as match
                        result.push(AlignedBase::Match(read_base));
                    }
                    read_pos += 1;
                    ref_pos += 1;
                }
            }
            CigarOp::Insertion => {
                let inserted: Vec<u8> = read_seq
                    .get(read_pos..read_pos + len)
                    .unwrap_or(&[])
                    .to_vec();
                // Insertions consume no reference positions, so they must not
                // take up a column of their own (that would shift every later
                // base out of alignment). Instead, mark the reference position
                // just before the insertion. If the read starts with an
                // insertion there is no such column, so nothing is drawn.
                if result.pop().is_some() {
                    result.push(AlignedBase::Insertion(inserted));
                }
                read_pos += len;
            }
            CigarOp::Deletion | CigarOp::Skip => {
                for _ in 0..len {
                    result.push(AlignedBase::Deletion);
                    ref_pos += 1;
                }
            }
            CigarOp::SoftClip => {
                read_pos += len;
            }
            CigarOp::HardClip | CigarOp::Pad => {}
        }
    }

    result
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CigarOp {
    Match,      // M
    Insertion,  // I
    Deletion,   // D
    Skip,       // N
    SoftClip,   // S
    HardClip,   // H
    Pad,        // P
    SeqMatch,   // =
    SeqMismatch, // X
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insertion_does_not_shift_later_bases() {
        // 3M2I3M: 8 read bases, but only 6 reference positions.
        let cigar = [
            (CigarOp::Match, 3),
            (CigarOp::Insertion, 2),
            (CigarOp::Match, 3),
        ];
        let reference = b"ACGTAC";
        let read = b"ACGNNTAG"; // last base mismatches (G vs C)
        let bases = cigar_to_aligned_bases(&cigar, read, Some(reference), 0);

        assert_eq!(bases.len(), 6, "one entry per reference position");
        assert!(matches!(bases[0], AlignedBase::Match(b'A')));
        assert!(matches!(bases[1], AlignedBase::Match(b'C')));
        assert!(matches!(&bases[2], AlignedBase::Insertion(ins) if ins == b"NN"));
        assert!(matches!(bases[3], AlignedBase::Match(b'T')));
        assert!(matches!(bases[4], AlignedBase::Match(b'A')));
        assert!(matches!(bases[5], AlignedBase::Mismatch(b'G', b'C')));
    }

    #[test]
    fn leading_insertion_is_dropped() {
        let cigar = [(CigarOp::Insertion, 1), (CigarOp::Match, 2)];
        let bases = cigar_to_aligned_bases(&cigar, b"TAC", Some(b"AC"), 0);
        assert_eq!(bases.len(), 2);
        assert!(matches!(bases[0], AlignedBase::Match(b'A')));
    }

    #[test]
    fn ref_offset_selects_correct_reference_bases() {
        // Read aligned at 0-based position 4 of the chromosome.
        let reference = b"GGGGACGT";
        let bases = cigar_to_aligned_bases(&[(CigarOp::Match, 4)], b"ACGA", Some(reference), 4);
        assert!(matches!(bases[0], AlignedBase::Match(b'A')));
        assert!(matches!(bases[2], AlignedBase::Match(b'G')));
        assert!(matches!(bases[3], AlignedBase::Mismatch(b'A', b'T')));
    }
}
