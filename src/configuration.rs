//! The operator's limits, read from the configuration file before the request.

use std::ffi::OsStr;
use std::path::{Path as FilePath, PathBuf};

use datom_codec::{Actualizing as _, Budget, Integer, Potential};
use protos::ReaderBudget;

use super::contract::{
    ConfigurationRefusal, InputLimits, Invalid_Data, OutOfRange_Data, Unopened_Data,
};

/// The trait whose capability finds the configuration file: under the
/// configuration home, `nexus/<crate>.datom`, found as the Nexus clients find theirs.
trait ConfigurationLocating: Sized {
    const NEXUS_DIRECTORY: &'static str = "nexus";
    const FILE_NAME: &'static str = concat!(env!("CARGO_PKG_NAME"), ".datom");
    fn under(
        configuration_home: Option<&OsStr>,
        home: Option<&OsStr>,
    ) -> Result<Self, ConfigurationRefusal>;
    fn of_process() -> Result<Self, ConfigurationRefusal> {
        Self::under(
            std::env::var_os("XDG_CONFIG_HOME").as_deref(),
            std::env::var_os("HOME").as_deref(),
        )
    }
}
/// The trait whose capability reads the configuration file.
trait ConfigurationReading: Sized {
    fn read(path: &FilePath) -> Result<Self, ConfigurationRefusal>;
}
/// The trait whose capability reads the configuration of this run.
pub(super) trait Configured: Sized {
    fn configured() -> Result<Self, ConfigurationRefusal>;
}
/// The trait whose capability sizes a reading to the text it reads.
trait Sizing {
    fn sized_to(text: &str) -> Self;
}
/// The trait whose capability spends the operator's limits as a reading budget.
trait Budgeting {
    fn budget(&self) -> Option<Budget>;
}

impl ConfigurationLocating for PathBuf {
    fn under(
        configuration_home: Option<&OsStr>,
        home: Option<&OsStr>,
    ) -> Result<Self, ConfigurationRefusal> {
        // An empty XDG_CONFIG_HOME is an unset one, as the standard has it.
        let directory = match (configuration_home, home) {
            (Some(directory), _) if !directory.is_empty() => PathBuf::from(directory),
            (_, Some(home)) => PathBuf::from(home).join(".config"),
            (_, None) => {
                return Err(ConfigurationRefusal::Unlocated(
                    "neither XDG_CONFIG_HOME nor HOME is set".to_owned(),
                ));
            }
        };
        if !directory.is_absolute() {
            return Err(ConfigurationRefusal::Unlocated(format!(
                "the configuration home {} is not absolute",
                directory.display()
            )));
        }
        Ok(directory.join(Self::NEXUS_DIRECTORY).join(Self::FILE_NAME))
    }
}

impl Sizing for Budget {
    /// A datom holds no more nodes, and nests no deeper, than it has bytes,
    /// so the file is read within its own length and no bound is chosen for it.
    fn sized_to(text: &str) -> Self {
        // A string's length is at most isize::MAX, which an Integer and a
        // reader budget both hold.
        let bytes = text.len();
        let count = Integer::try_from(bytes).unwrap();
        Budget {
            remaining: count,
            reader: ReaderBudget::try_from(bytes).unwrap(),
            depth: 0,
            maximum_depth: count,
        }
    }
}

impl Budgeting for InputLimits {
    /// A limit is a count: a negative one, or one this machine cannot count
    /// to, is no budget.
    fn budget(&self) -> Option<Budget> {
        if self.request_nodes.0 < 0 || self.maximum_depth.0 < 0 {
            return None;
        }
        let reader = usize::try_from(self.reader_nodes.0).ok()?;
        Some(Budget {
            remaining: self.request_nodes.0,
            reader: ReaderBudget::try_from(reader).ok()?,
            depth: 0,
            maximum_depth: self.maximum_depth.0,
        })
    }
}

impl ConfigurationReading for Budget {
    fn read(path: &FilePath) -> Result<Self, ConfigurationRefusal> {
        let named = path.to_string_lossy().into_owned();
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(ConfigurationRefusal::Missing(named));
            }
            Err(error) => {
                return Err(ConfigurationRefusal::Unopened(Unopened_Data {
                    first_string: named,
                    second_string: error.to_string(),
                }));
            }
        };
        let mut reading = Budget::sized_to(&text);
        let limits = match Potential::<InputLimits>::from(text).actualize(&mut reading) {
            Ok(limits) => limits,
            Err(error) => {
                return Err(ConfigurationRefusal::Invalid(Invalid_Data {
                    string: named,
                    error,
                }));
            }
        };
        match limits.budget() {
            Some(budget) => Ok(budget),
            None => Err(ConfigurationRefusal::OutOfRange(OutOfRange_Data {
                string: named,
                input_limits: limits,
            })),
        }
    }
}

impl Configured for Budget {
    fn configured() -> Result<Self, ConfigurationRefusal> {
        Self::read(&PathBuf::of_process()?)
    }
}
