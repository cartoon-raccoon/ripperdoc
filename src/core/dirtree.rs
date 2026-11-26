use std::{
    collections::BTreeMap,
    path::{PathBuf, Path},
};

use unicase::UniCase;

use crate::core::File;

/// A Node in a DirTree.
#[derive(Debug, Clone)]
pub enum DirTreeNode {
    /// A directory, representing a subtree.
    Dir(DirTree),
    /// A file leaf node.
    File(File),
}

impl From<File> for DirTreeNode {
    fn from(from: File) -> DirTreeNode {
        DirTreeNode::File(from)
    }
}

impl From<DirTree> for DirTreeNode {
    fn from(from: DirTree) -> DirTreeNode {
        DirTreeNode::Dir(from)
    }
}

/// A trie-based structure representing a directory tree.
#[derive(Debug, Clone)]
pub struct DirTree {
    children: BTreeMap<UniCase<String>, DirTreeNode>,
    base: PathBuf,
}

impl DirTree {
    pub fn new() -> DirTree {
        DirTree {
            children: BTreeMap::new(),
            base: PathBuf::new(),
        }
    }
    
    pub fn new_with(base: PathBuf) -> DirTree {
        DirTree {
            children: BTreeMap::new(),
            base,
        }
    }

    pub fn add_child<C: Into<DirTreeNode>>(&mut self, child: C) {
        todo!()
    }

    pub fn contains_path(&self, path: &Path) -> bool {
        todo!()
    }

    /// Merge `from` into `self`.
    pub fn merge(&mut self, from: DirTree) {
        todo!()
    }
}