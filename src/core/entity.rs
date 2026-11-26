//! The Entity Model.

use std::collections::HashMap;

use uuid::Uuid;

use crate::core::DirTree;

/// A generic entity.
pub enum Entity {
    Mod(Mod),
    Component(Component),
}

pub struct Mod {
    uuid: Uuid,
    slug: String,
    components: HashMap<Uuid, Component>,
}

impl Mod {
    pub fn get_uuid(&self) -> Uuid {
        self.uuid
    }
}

pub enum ComponentType {
    Main,
    Optional,
}

pub struct Component {
    uuid: Uuid,
    slug: String,
    ty: ComponentType,
    dirtree: DirTree,
}

impl Component {
    pub fn get_uuid(&self) -> Uuid {
        self.uuid
    }
}

/// An object representing an incompatibility relation.
pub struct Incompat {

}