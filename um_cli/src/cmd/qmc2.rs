use crate::Cli;
use anyhow::{bail, Result};
use clap::Args;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use umc_qmc::{footer, QMCv2Cipher};
use umc_utils::base64;

/// Decrypt a QMCv1 file
#[derive(Args)]
pub struct ArgsQMCv2 {
    /// Path to output file, e.g. /export/Music/song.flac
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Path to input file, e.g. /export/Music/song.qmcflac
    #[arg(name = "input")]
    input: PathBuf,

    /// Override EKey for this file.
    /// Prefix with "decrypted:" to use base64 encoded raw key.
    #[arg(short = 'K', long = "ekey")]
    ekey: Option<String>,

    /// Print info about this file, and do not perform decryption.
    #[arg(short = 'I', long, action=clap::ArgAction::SetTrue, default_value_t=false)]
    info_only: bool,
}

impl ArgsQMCv2 {
    pub fn run(&self, cli: &Cli) -> Result<i32> {
        let mut file_input = File::open(&self.input)?;
        let mut footer_detection_buffer = vec![0u8; footer::INITIAL_DETECTION_LEN];
        file_input.seek(SeekFrom::End(-(footer::INITIAL_DETECTION_LEN as i64)))?;
        file_input.read_exact(&mut footer_detection_buffer)?;
        let input_size = file_input.stream_position()?;
        file_input.seek(SeekFrom::Start(0))?;

        let (footer_len, ekey) = match footer::from_byte_slice(&footer_detection_buffer) {
            Ok(Some(metadata)) => {
                if self.info_only || cli.verbose {
                    println!("metadata: {:?}", metadata);
                }
                (metadata.size, metadata.ekey.or_else(|| self.ekey.clone()))
            }
            Ok(None) => {
                eprintln!("could not find any qmc metadata.");
                (0usize, self.ekey.clone())
            }
            Err(err) => {
                eprintln!("failed to parse qmc metadata: {}", err);
                (0usize, self.ekey.clone())
            }
        };

        if self.info_only {
            return Ok(0);
        }

        let key = match ekey {
            None => bail!("--ekey is required when embedded ekey is not present."),
            Some(ekey) => match ekey.strip_suffix("decrypted:") {
                Some(decrypted) => base64::decode(decrypted)?.into_boxed_slice(),
                None => umc_qmc::ekey::decrypt(ekey)?,
            },
        };
        let cipher = QMCv2Cipher::new(key)?;

        let mut file_output = match &self.output {
            None => bail!("--output is required"),
            Some(output) => BufWriter::new(File::create(output)?),
        };

        let mut buffer = vec![0u8; cli.buffer_size];
        let reader = BufReader::with_capacity(cli.buffer_size, file_input);
        let mut reader = reader.take(input_size - footer_len as u64);
        let mut offset = 0usize;
        while let Ok(n) = reader.read(&mut buffer) {
            if n == 0 {
                break;
            }

            cipher.decrypt(&mut buffer[..n], offset);
            file_output.write_all(&buffer[..n])?;
            offset += n;
        }

        Ok(0)
    }
}
