use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use anyhow::{Context, Result};
use noodles::fasta;

/// Loads an entire FASTA file into memory as a map of chrom name -> sequence bytes.
pub fn load_fasta<P: AsRef<Path>>(path: P) -> Result<HashMap<String, Vec<u8>>> {
    let file = File::open(path.as_ref())
        .with_context(|| format!("Failed to open FASTA: {}", path.as_ref().display()))?;
    let buf = BufReader::new(file);
    let mut reader = fasta::io::Reader::new(buf);

    let mut sequences = HashMap::new();

    for result in reader.records() {
        let record = result?;
        let name = String::from_utf8_lossy(record.name()).to_string();
        let seq: Vec<u8> = record
            .sequence()
            .as_ref()
            .iter()
            .map(|b| b.to_ascii_uppercase())
            .collect();
        sequences.insert(name, seq);
    }

    Ok(sequences)
}
