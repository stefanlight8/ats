use std::io::{Error, ErrorKind, Result};
use std::path::Path;
use std::fs::canonicalize;

use crate::command::Command;
use crate::encoding::convert_hex;
use crate::file_hasher::FileHasher;

pub struct MD5 {
    pub command: Command
}

impl FileHasher for MD5 {
    fn hash_file(&self, path: &Path) -> Result<Vec<u8>> {
        let process = std::process::Command::new(&self.command.executable)
            .args(self.command.args)
            .arg(canonicalize(path)?)
            .output()?;
        let data = process.stdout
            .iter()
            .filter(|b| !b.is_ascii_whitespace())
            .copied()
            .collect::<Vec<u8>>();
        convert_hex(&data)
            .map_err(|e| Error::new(ErrorKind::InvalidData, e))
    }
}