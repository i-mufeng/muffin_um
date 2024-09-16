use crate::Cli;
use clap::Args;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use umc_kgm::header::Header;
use umc_kgm::Decipher;

/// Decrypt a KGM/VPR file (Kugou Music)
#[derive(Args)]
pub struct ArgsKGM {
    /// Path to output file, e.g. /export/Music/song.flac
    #[arg(short, long)]
    output: PathBuf,

    /// Path to input file, e.g. /export/Music/song.kgm
    #[arg(name = "input")]
    input: PathBuf,
}

impl ArgsKGM {
    pub fn run(&self, cli: &Cli) -> anyhow::Result<i32> {
        let mut file_input = File::open(&self.input)?;
        let mut header = [0u8; 0x40];
        file_input.read_exact(&mut header)?;
        let kgm_header = Header::from_buffer(&mut header)?;
        let decipher = Decipher::new(&kgm_header)?;
        file_input.seek(SeekFrom::Start(kgm_header.offset_to_data as u64))?;

        let mut offset = 0usize;
        let mut buffer = vec![0u8; cli.buffer_size].into_boxed_slice();
        let mut file_output = File::create(&self.output)?;
        while let Ok(n) = file_input.read(&mut buffer) {
            if n == 0 {
                break;
            }

            decipher.decrypt(&mut buffer[..n], offset);
            file_output.write_all(&buffer[..n])?;
            offset += n;
        }

        Ok(0)
    }
}
