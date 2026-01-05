use std::fs::File;
use std::io::{self, Result};
use std::path::Path;

use blake3;

use crate::file_hasher::FileHasher;

pub struct Blake3;

impl FileHasher for Blake3 {
    fn hash_file(&self, path: &Path) -> Result<Vec<u8>> {
        let mut file = File::open(path)?;
        let mut hasher = blake3::Hasher::new();
        
        io::copy(&mut file, &mut hasher)?;
        
        Ok(hasher.finalize().as_bytes().to_vec())
    }
}