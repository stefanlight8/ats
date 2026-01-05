mod blake3;
mod command;
mod encoding;
mod file_hasher;
mod md5;

use std::collections::HashMap;
use std::error::Error;
use std::io;
use std::path::PathBuf;

use clap::{self, Parser};

use crate::blake3::Blake3;
use crate::file_hasher::FileHasher;
use crate::md5::MD5;

#[derive(clap::Parser)]
#[command(version, long_about = "Are the same?")]
struct ATS {
    #[arg(required = true)]
    input: Vec<PathBuf>,
    #[arg(long, default_value = "blake3")]
    hasher: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut file_hashers: HashMap<&str, Box<dyn FileHasher>> = HashMap::new();

    file_hashers.insert("blake3", Box::new(Blake3));

    if cfg!(target_os = "linux") {
        todo!();
    } else if cfg!(target_os = "macos") {
        file_hashers.insert(
            "md5",
            Box::new(MD5 {
                command: command::Command {
                    executable: "md5",
                    args: &["-q"],
                },
            }),
        );
    }

    let args = ATS::parse();

    if args.input.len() < 2 {
        return Err(Box::new(io::Error::new(
            io::ErrorKind::InvalidInput,
            "need at least 2 paths",
        )));
    }

    let mut files: u16 = 0;
    let mut dirs: u16 = 0;
    let mut paths = args.input;

    for path in paths.iter_mut() {
        if path.is_symlink() {
            *path = path.read_link()?;
        }
        if path.is_dir() {
            dirs += 1;
        }
        if path.is_file() {
            files += 1;
        }
        if files > 0 && dirs > 0 {
            return Err(Box::new(io::Error::new(
                io::ErrorKind::InvalidInput,
                "provide or files or directories",
            )));
        }
    }

    Ok(())
}
