use std::path::{PathBuf, Path};

#[derive(Debug, Clone)]
pub struct File {
    path: PathBuf,
}

#[derive(Debug, Clone)]
pub enum DirOp {
    Create(PathBuf),
    Remove(PathBuf),
}

#[derive(Debug, Clone)]
pub enum FileOp {
    Copy(PathBuf, PathBuf),
    Delete(PathBuf),
}

#[derive(Debug, Clone)]
pub enum FsOp {

}