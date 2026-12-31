# bam_viewer

A fast terminal viewer for BAM alignment files, written in Rust. It shows reads stacked against the reference in a pileup view, similar to `samtools tview`. If you give it a reference FASTA, mismatched bases are highlighted.

Example screen (shortened):

```
 BamView  NC_000964.3:1-120
         |    :    |    :    |    :    |    :    |    :    |
        10        20        30        40        50        60
ATCTTTTTCGGCTTTTTTTAGTATCCACAGAGGTTATCGACAACATTTTCACATTACCAAC
..........................G.........................
   ,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,t,,,,,,,,,,,,,,,,,,,,,,,,,
         ...............-----..............................
 Chrom: NC_000964.3 | Pos: 1 | Depth: 42 | Chrom 1/1 | Scroll: 0
 Length: 4300 | View: 1-120
 q quit h/l scroll j/k up/down n/p chrom g goto ? help
```

## Features

- Pileup view of the reads that overlap the visible window, sorted by start position
- Reads only the visible region on demand, using the BAM index (`.bai`)
- Optional reference FASTA, used to show the reference row and highlight mismatches
- Forward and reverse strand reads are drawn differently (`.` and `,`)
- Shows deletions, insertions and spliced regions (`N`)
- Vim-style keyboard navigation, a go-to-position prompt and a help overlay
- Redraws to fit when the terminal is resized

## Requirements

- **Rust**, a recent stable toolchain with Cargo. Install it with [rustup](https://rustup.rs):
  ```sh
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- A terminal that supports colors (most modern terminals do)
- Optional: [samtools](http://www.htslib.org/) to sort and index BAM files, and an aligner such as [minimap2](https://github.com/lh3/minimap2) or `bwa` to make BAM files from FASTQ reads

## Installation

Clone the repository and build it:

```sh
git clone <repo-url> bam_viewer
cd bam_viewer
cargo build --release
```

The binary is written to `target/release/bam_viewer`.

To put `bam_viewer` on your `PATH` (it is installed to `~/.cargo/bin`):

```sh
cargo install --path .
```

## Usage

```
bam_viewer [OPTIONS] <BAM>

Arguments:
  <BAM>  Path to the BAM file (must be indexed)

Options:
  -r, --reference <REFERENCE>  Path to the reference FASTA file (optional, enables mismatch detection)
  -h, --help                   Print help
```

### Quick start with the included sample data

The repository includes a small test dataset: simulated paired-end reads aligned to a piece of the *Bacillus subtilis* 168 genome.

```sh
# Reads only
cargo run --release -- sorted.bam

# Reads plus the reference, with mismatches highlighted
cargo run --release -- sorted.bam --reference seq.fasta
```

### Using your own data

The BAM file has to be **coordinate-sorted and indexed**, with a `.bai` file next to it (for example `sample.bam` and `sample.bam.bai`). Without an index, the viewer stops with:

```
Failed to open BAM file: sample.bam. Ensure .bai index exists.
```

To make a sorted, indexed BAM from FASTQ reads:

```sh
# 1. Align the reads (minimap2 shown here; bwa mem works too)
minimap2 -ax sr reference.fasta reads_1.fastq reads_2.fastq > aln.sam

# 2. Sort and convert to BAM
samtools sort -o sample.bam aln.sam

# 3. Index
samtools index sample.bam        # writes sample.bam.bai

# 4. View
bam_viewer sample.bam -r reference.fasta
```

If you already have an unsorted BAM, steps 2 and 3 are enough.

> **About the reference:** the FASTA is read fully into memory, which is fine for bacterial genomes and single chromosomes. For a large genome like human, use a FASTA that contains only the chromosomes you need. The sequence names in the FASTA (the text after `>` up to the first space) have to match the reference names in the BAM header. Otherwise no reference row is drawn and no mismatches are shown.

## Keyboard controls

Press `?` in the viewer to show these at any time.

### Navigation

| Key | Action |
| --- | --- |
| `h` / `←` | Scroll left 1 bp |
| `l` / `→` | Scroll right 1 bp |
| `H` / `Shift+←` | Scroll left 10 bp |
| `L` / `Shift+→` | Scroll right 10 bp |
| `Ctrl+B` / `PgUp` | Scroll left one screen width |
| `Ctrl+F` / `PgDn` | Scroll right one screen width |
| `k` / `↑` | Scroll the reads up |
| `j` / `↓` | Scroll the reads down |

### Commands

| Key | Action |
| --- | --- |
| `n` | Next chromosome (contig) |
| `p` | Previous chromosome (contig) |
| `g` | Go to a position: type a 1-based coordinate, then `Enter` (`Esc` cancels) |
| `?` | Show or hide the help overlay |
| `q` / `Ctrl+C` | Quit |

Go to position jumps within the **current** chromosome. Use `n` and `p` to change chromosome first.

## Reading the display

The screen has four parts, from top to bottom:

1. **Header**: the current region as `chrom:start-end`.
2. **Pileup**:
   - a ruler (`:` every 5 bp, `|` every 10 bp) and position labels
   - the reference sequence, if `--reference` was given
   - one row per read
3. **Status bar**: chromosome, position, depth (the number of reads in view), chromosome index, vertical scroll offset, chromosome length and visible range.
4. **Key hint line**.

### Symbols in a read row

| Symbol | Meaning |
| --- | --- |
| `.` | Base matches the reference, forward strand |
| `,` | Base matches the reference, reverse strand |
| `A C G T` (uppercase, colored) | Mismatch on a forward-strand read |
| `a c g t` (lowercase, colored) | Mismatch on a reverse-strand read |
| `-` | Deletion (`D`) or reference skip/intron (`N`) |
| `+` (magenta) | Insertion (`I`) right after this position. It is drawn in place of that base, so the read stays aligned. The inserted bases are not shown |
| (blank) | No read coverage here; soft-clipped bases are not drawn |

Base colors: **A** green, **C** blue, **G** yellow, **T** red, other bases white.

Without `--reference`, every aligned base is shown as a match (`.` or `,`), because there is nothing to compare it to.

## Development

```sh
cargo build          # debug build
cargo test           # run the test suite (uses the sample data in the repo root)
cargo run -- sorted.bam -r seq.fasta
```

Project layout:

```
src/
├── main.rs        # CLI parsing, terminal setup, event loop, key handling
├── app.rs         # application state and viewport navigation
├── bam.rs         # indexed BAM reading and region queries (noodles)
├── reference.rs   # FASTA loading
├── alignment.rs   # CIGAR walking, base classification and colors
├── event.rs       # keyboard and resize event thread
└── ui/            # ratatui widgets: header, pileup, status bar, help
```

Built with [ratatui](https://ratatui.rs), [crossterm](https://github.com/crossterm-rs/crossterm), [noodles](https://github.com/zaeleus/noodles) and [clap](https://github.com/clap-rs/clap).
