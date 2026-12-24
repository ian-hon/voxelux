use std::collections::HashMap;

use crate::material::MaterialDef;
use crate::material::MaterialId;

pub struct Registry {
    defs: Vec<MaterialDef>,
    name_lookup: HashMap<Box<str>, MaterialId>,
}

impl Registry {
    pub fn new() -> Self {
        Registry {
            defs: vec![],
            name_lookup: HashMap::new(),
        }
    }
    
    pub fn add(&mut self, def: MaterialDef) {
        if self.name_lookup.contains_key(&def.name) {
            return;
        }

        let new_id = MaterialId::from(self.defs.len());
        self.name_lookup.insert(def.name.clone(), new_id);
        self.defs.push(def);
    }

    pub fn get(&self, id: MaterialId) -> &MaterialDef {
        &self.defs[usize::from(id)]
    }

    pub fn id_of(&self, name: &str) -> Option<MaterialId> {
        self.name_lookup.get(name).copied()
    }

    // lets not support removal lol
    // it would shift or leave gaps in the def vec id lookup
    // pub fn remove(&mut self, name: &str) {
    //     if let Some(id) = self.name_lookup.get(name) {
    //     }
    // }

    // pub fn remove_by_id(&mut self, id: usize) {
        
    // }
}
