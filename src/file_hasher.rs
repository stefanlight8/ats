use std::path::Path;
use std::io::Result;

pub trait FileHasher: Send + Sync {
    fn hash_file(&self, path: &Path) -> Result<Vec<u8>>;
}