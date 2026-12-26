//! The files of a module, joined into one library.

use std::collections::BTreeMap;

use protos::Name;

use crate::command::{Declared, DeclaredTwice, Refusal};
use crate::file::{Environment, Finding, WritingOut};
use crate::registry::ModuleName;
use crate::syntax::{Body, EnumBody, File, Implementations, Imports, Library, Traits, Types};

pub trait Joining {
    fn library(&self, module: &ModuleName) -> Result<Library, Refusal>;
}

impl Joining for Environment {
    fn library(&self, module: &ModuleName) -> Result<Library, Refusal> {
        let mut library = Library {
            imports: Imports(BTreeMap::new()),
            types: Types(BTreeMap::new()),
            traits: Traits(BTreeMap::new()),
            implementations: Implementations(BTreeMap::new()),
        };
        for source in self.sources(module)? {
            library.join(source.file()?).map_err(|declared| {
                let module_name = module.clone();
                Refusal::DeclaredTwice(DeclaredTwice {
                    module_name,
                    declared,
                })
            })?;
        }
        Ok(library)
    }
}

trait Taking {
    /// Takes in what a file holds. A signal is its types, and two more: `Input`
    /// and `Output`; an emission's two are `Emission` and `Outcome`.
    fn join(&mut self, file: File) -> Result<(), Declared>;
    fn join_root(&mut self, name: &str, body: EnumBody) -> Result<(), Declared>;
}

impl Taking for Library {
    fn join(&mut self, file: File) -> Result<(), Declared> {
        match file {
            File::Imports(imports) => self.imports.0.add(imports.0).map_err(Declared::Word),
            File::Types(types) => self.types.0.add(types.0).map_err(Declared::Name),
            File::Traits(traits) => self.traits.0.add(traits.0).map_err(Declared::Name),
            File::Implementations(borne) => {
                self.implementations.0.add(borne.0).map_err(Declared::Name)
            }
            File::Library(library) => {
                self.join(File::Imports(library.imports))?;
                self.join(File::Types(library.types))?;
                self.join(File::Traits(library.traits))?;
                self.join(File::Implementations(library.implementations))
            }
            File::Signal(signal) => {
                self.join(File::Imports(signal.imports))?;
                self.join_root("Input", signal.input.0)?;
                self.join_root("Output", signal.output.0)?;
                self.join(File::Types(signal.types))
            }
            File::Matrix(matrix) => {
                self.join(File::Imports(matrix.imports))?;
                self.join(File::Types(matrix.types))
            }
            File::Emission(emission) => {
                self.join(File::Imports(emission.imports))?;
                self.join_root("Emission", emission.emissions.0)?;
                self.join_root("Outcome", emission.outcomes.0)?;
                self.join(File::Types(emission.types))
            }
        }
    }

    fn join_root(&mut self, name: &str, body: EnumBody) -> Result<(), Declared> {
        let root = BTreeMap::from([(Name(name.to_owned()), Body::EnumBody(body))]);
        self.join(File::Types(Types(root)))
    }
}

pub trait Adding<K, V> {
    /// Adds the entries of another map, or gives the key that stands in both.
    fn add(&mut self, other: impl IntoIterator<Item = (K, V)>) -> Result<(), K>;
}

impl<K: Ord + Clone, V> Adding<K, V> for BTreeMap<K, V> {
    fn add(&mut self, other: impl IntoIterator<Item = (K, V)>) -> Result<(), K> {
        for (key, value) in other {
            if self.insert(key.clone(), value).is_some() {
                return Err(key);
            }
        }
        Ok(())
    }
}
