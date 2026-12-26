//! The bridge to the file system. The registry says where a module is; its
//! files are found there, side by side or in a Markdown document; and one
//! operation puts around each text what its extension implies.

use std::fs;
use std::path::{Path, PathBuf};

use protos::structure::Glyphed;
use protos::{Composable, Datomizable, Envelope, Enveloping, Error, Structuring};

use crate::command::{
    Column, Extension, Fileless, Line, Load, Position, Reason, Refusal, UnknownEnvironment,
    UnknownExtension, UnknownModule, Unopened, Unread,
};
use crate::prelude::Prelude;
use crate::registry::{Manifest, ModuleName, Registry};
use crate::syntax;

/// What a module is loaded in.
pub struct Environment {
    pub prelude: Prelude,
    pub registry: Registry,
    /// The manifest's own directory.
    pub directory: PathBuf,
}

/// One file of a module.
pub struct Source {
    pub path: PathBuf,
    /// `.ethos` has none: its text writes the variant out.
    pub extension: Option<Extension>,
    pub text: String,
}

pub trait Loading {
    fn environment(&self) -> Result<Environment, Refusal>;
}

impl Loading for Load {
    fn environment(&self) -> Result<Environment, Refusal> {
        let manifest = Path::new(&self.manifest_path.0);
        let name = &self.environment_name;
        let mut environments = manifest.open_as::<Manifest>()?.0;
        Ok(Environment {
            prelude: Path::new(&self.prelude_path.0).open_as()?,
            registry: environments
                .remove(name)
                .ok_or_else(|| Refusal::UnknownEnvironment(UnknownEnvironment(name.clone())))?,
            directory: manifest.parent().unwrap_or(Path::new("")).to_owned(),
        })
    }
}

pub trait Finding {
    fn sources(&self, module: &ModuleName) -> Result<Vec<Source>, Refusal>;
}

impl Finding for Environment {
    fn sources(&self, module: &ModuleName) -> Result<Vec<Source>, Refusal> {
        let path = match self.registry.0.get(module) {
            Some(path) => self.directory.join(&path.0),
            None => return Err(Refusal::UnknownModule(UnknownModule(module.clone()))),
        };
        let sources = match path.extension().is_some_and(|extension| extension == "md") {
            true => path.fences(module)?,
            false => path.beside()?,
        };
        match sources.is_empty() {
            true => Err(Refusal::Fileless(Fileless(module.clone()))),
            false => Ok(sources),
        }
    }
}

trait Opening {
    fn open(&self) -> Result<String, Refusal>;
    fn open_as<T: Composable>(&self) -> Result<T, Refusal>;
    /// The files this path names once an extension is added to it.
    fn beside(&self) -> Result<Vec<Source>, Refusal>;
    /// The fences of a document that name a file of this module. The blocks of
    /// one fence are one file, and each line keeps its number.
    fn fences(&self, module: &ModuleName) -> Result<Vec<Source>, Refusal>;
    /// What a file's extension says: `Some(None)` for `.ethos`, and `None` for
    /// a file that is not Ethos. Those of Ethos are capitalized.
    fn extended(&self, extension: &str) -> Result<Option<Option<Extension>>, Refusal>;
    fn named(&self) -> crate::command::Path;
    fn unopened(&self, reason: std::io::Error) -> Refusal;
}

impl Opening for Path {
    fn open(&self) -> Result<String, Refusal> {
        fs::read_to_string(self).map_err(|reason| self.unopened(reason))
    }

    fn open_as<T: Composable>(&self) -> Result<T, Refusal> {
        let text = self.open()?;
        T::read(&text).map_err(|error| {
            Refusal::Unread(Unread {
                path: self.named(),
                position: text.position(&error),
                problem: error.problem,
            })
        })
    }

    fn beside(&self) -> Result<Vec<Source>, Refusal> {
        let directory = self.parent().filter(|one| *one != Path::new(""));
        let directory = directory.unwrap_or(Path::new("."));
        let mut paths = fs::read_dir(directory)
            .and_then(|entries| {
                entries
                    .map(|entry| Ok(entry?.path()))
                    .collect::<Result<Vec<_>, _>>()
            })
            .map_err(|reason| directory.unopened(reason))?;
        paths.sort();
        let mut sources = Vec::new();
        for path in paths {
            let Some(extension) = path.extension().and_then(|extension| extension.to_str()) else {
                continue;
            };
            if path.file_stem() != self.file_name() {
                continue;
            }
            if let Some(extension) = path.extended(extension)? {
                let text = path.open()?;
                sources.push(Source {
                    path,
                    extension,
                    text,
                });
            }
        }
        Ok(sources)
    }

    fn fences(&self, module: &ModuleName) -> Result<Vec<Source>, Refusal> {
        let document = self.open()?;
        let mut files = std::collections::BTreeMap::<&str, String>::new();
        let mut open: Option<(usize, &str)> = None;
        for (index, line) in document.lines().enumerate() {
            let content = line.trim_start_matches('`');
            let ticks = line.len() - content.len();
            match open {
                None if ticks >= 3 => open = Some((ticks, content.trim())),
                Some((opened, _)) if ticks >= opened && content.trim().is_empty() => open = None,
                Some((_, fence)) => {
                    if let Some((name, extension)) = fence.rsplit_once('.')
                        && name == module.0.0
                    {
                        let text = files.entry(extension).or_default();
                        let missing = index - text.matches('\n').count();
                        text.extend(std::iter::repeat_n('\n', missing));
                        text.push_str(line);
                        text.push('\n');
                    }
                }
                None => {}
            }
        }
        let mut sources = Vec::new();
        for (extension, text) in files {
            if let Some(extension) = self.extended(extension)? {
                let path = self.to_owned();
                sources.push(Source {
                    path,
                    extension,
                    text,
                });
            }
        }
        Ok(sources)
    }

    fn extended(&self, extension: &str) -> Result<Option<Option<Extension>>, Refusal> {
        if extension == "ethos" {
            return Ok(Some(None));
        }
        if !extension.starts_with(char::is_uppercase) {
            return Ok(None);
        }
        match Extension::read(extension) {
            Ok(extension) => Ok(Some(Some(extension))),
            Err(_) => Err(Refusal::UnknownExtension(UnknownExtension(self.named()))),
        }
    }

    fn named(&self) -> crate::command::Path {
        crate::command::Path(self.display().to_string())
    }

    fn unopened(&self, reason: std::io::Error) -> Refusal {
        Refusal::Unopened(Unopened {
            path: self.named(),
            reason: Reason(reason.to_string()),
        })
    }
}

pub trait Storing {
    fn store(&self, text: &str) -> Result<(), Refusal>;
}

impl Storing for str {
    fn store(&self, text: &str) -> Result<(), Refusal> {
        let path = Path::new(self);
        fs::write(path, text).map_err(|reason| path.unopened(reason))
    }
}

pub trait WritingOut {
    /// The text with its variant written out: `Types.⦃ … ⦄`.
    fn written_out(&self) -> String;
    fn structure(&self) -> Result<protos::Structure, Refusal>;
    fn file(&self) -> Result<syntax::File, Refusal>;
    fn refuse(&self, error: Error) -> Refusal;
}

impl WritingOut for Source {
    fn written_out(&self) -> String {
        let Some(extension) = &self.extension else {
            return self.text.clone();
        };
        let (opener, closer) = extension.envelope().glyphs();
        format!("{}.{opener}\n{}\n{closer}", extension.datom(), self.text)
    }

    fn structure(&self) -> Result<protos::Structure, Refusal> {
        self.written_out()
            .structure()
            .map_err(|error| self.refuse(error))
    }

    fn file(&self) -> Result<syntax::File, Refusal> {
        syntax::File::compose(&self.structure()?).map_err(|error| self.refuse(error))
    }

    fn refuse(&self, error: Error) -> Refusal {
        let mut position = self.written_out().position(&error);
        position.line.0 -= i64::from(self.extension.is_some());
        Refusal::Unread(Unread {
            path: self.path.named(),
            position,
            problem: error.problem,
        })
    }
}

trait Implying {
    /// The envelope that the type an extension names is written in.
    fn envelope(&self) -> Envelope;
}

impl Implying for Extension {
    fn envelope(&self) -> Envelope {
        match self {
            Self::Imports => syntax::Imports::ENVELOPE,
            Self::Types => syntax::Types::ENVELOPE,
            Self::Traits => syntax::Traits::ENVELOPE,
            Self::Implementations => syntax::Implementations::ENVELOPE,
            Self::Library => syntax::Library::ENVELOPE,
            Self::Signal => syntax::Signal::ENVELOPE,
            Self::Matrix => syntax::Matrix::ENVELOPE,
            Self::Emission => syntax::Emission::ENVELOPE,
        }
    }
}

pub trait Positioning {
    /// Where an error starts, in lines and glyphs, both counted from one.
    fn position(&self, error: &Error) -> Position;
}

impl Positioning for str {
    fn position(&self, error: &Error) -> Position {
        let before = &self[..error.extent.start];
        let line = before.matches('\n').count() + 1;
        let column = before
            .chars()
            .rev()
            .take_while(|glyph| *glyph != '\n')
            .count()
            + 1;
        Position {
            line: Line(line as i64),
            column: Column(column as i64),
        }
    }
}
