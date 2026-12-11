//! The ethos-zero CLI, expressed through its generated local Datom contract.

use std::path::Path as FilePath;
use std::process::ExitCode;

use datom_codec::{Actualizing as _, Budget, Datomizable, Path, Potential};
use ethos_zero::{
    Actualizing as _, Assembling as _, File, Locating as _, Module, Nexus,
    Potential as EthosPotential, Printable as _, Problem, Refusal, Verifying as _,
};
use protos::{Compactable, Protosizable};

#[rustfmt::skip]
#[path = "ethos-zero.rs"]
mod contract;

mod configuration;

use configuration::Configured as _;
use contract::{
    Conceptual_Data as Generation_Conceptual_Data, ConfigurationRefusal, Generation,
    Generation_Error, Query, Rejected_Data, Response, Unreadable_Data, Unwritable_Data,
};

const ETHOS: &str = include_str!("../ethos-zero.ethos");

trait Serving {
    fn serve(&mut self) -> Response;
}
/// The trait whose capability answers a request read within the operator's limits.
trait Answering {
    fn answer(&mut self, budget: &mut Budget) -> Response;
}
trait Exiting {
    fn exit(&self) -> ExitCode;
}
trait Invoking {
    fn invoke(&self) -> ExitCode;
}
trait Texting {
    fn text(&self) -> String;
}
trait Erroring<T> {
    fn error(self) -> T;
}
/// An ethos source file read for structure: its text, kept to situate an error in it.
type Read = (EthosPotential<File>, File);
/// The trait whose capability reads an ethos source file into its checked-for-structure File.
trait Sourcing {
    fn source(&self) -> Result<Read, Response>;
}
/// The trait whose capability reads the root files of a Nexus, together.
trait Gathering {
    fn gather(&self) -> Result<(Nexus, Vec<EthosPotential<File>>), Response>;
}
/// The trait whose capability turns an error in a read source into a located rejection.
trait Rejecting {
    fn reject(&self, source: &EthosPotential<File>, error: ethos_zero::Error) -> Response;
}
/// The trait whose capability turns a Nexus's refusal into a rejection of the file it lies in.
trait Refusing {
    fn refuse(&self, sources: &[String], texts: &[EthosPotential<File>]) -> Response;
}
/// The trait whose capability checks a Nexus whole, finding each sibling a
/// root names that the set does not hold from the file that imports it: the
/// file `<stem>.ethos` beside it, read for its names alone. A sibling is
/// sought where the check finds it unknown, and the check is made again with
/// it; one that is not there is refused as unknown.
trait Besiding {
    fn verified(
        &mut self,
        sources: &[String],
        texts: &[EthosPotential<File>],
    ) -> Result<(), Response>;
}

impl<Datom: Datomizable> Texting for Datom {
    /// A reply, or a refusal, is one line, so a caller matching it line by
    /// line still can.
    fn text(&self) -> String {
        self.datomize(Path::new()).protosize().compact()
    }
}

impl Exiting for ConfigurationRefusal {
    /// The code the Nexus clients exit with when their configuration is refused.
    fn exit(&self) -> ExitCode {
        ExitCode::from(2)
    }
}

impl Erroring<Generation_Error> for ethos_zero::Error {
    fn error(self) -> Generation_Error {
        match self {
            ethos_zero::Error::Structural(error) => Generation_Error::Structural(protos::Error {
                extent: error.extent,
                problem: error.problem,
            }),
            ethos_zero::Error::Conceptual(data) => {
                Generation_Error::Conceptual(Generation_Conceptual_Data {
                    integer_vector: data.integer_vector,
                    problem: data.problem,
                })
            }
        }
    }
}

impl Sourcing for String {
    fn source(&self) -> Result<(EthosPotential<File>, File), Response> {
        let text = match std::fs::read_to_string(self) {
            Ok(text) => text,
            Err(error) => {
                return Err(Response::Unreadable(Unreadable_Data {
                    first_string: self.clone(),
                    second_string: error.to_string(),
                }));
            }
        };
        let potential = EthosPotential::<File>::from(text);
        match potential.actualize() {
            Ok(file) => Ok((potential, file)),
            Err(error) => Err(self.reject(&potential, error)),
        }
    }
}

impl Gathering for [String] {
    fn gather(&self) -> Result<(Nexus, Vec<EthosPotential<File>>), Response> {
        let mut modules = Vec::with_capacity(self.len());
        let mut texts = Vec::with_capacity(self.len());
        for source in self {
            let (potential, file) = source.source()?;
            let stem = FilePath::new(source)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            modules.push(Module { stem, file });
            texts.push(potential);
        }
        Ok((
            Nexus {
                modules,
                beside: Vec::new(),
            },
            texts,
        ))
    }
}

impl Refusing for Refusal {
    fn refuse(&self, sources: &[String], texts: &[EthosPotential<File>]) -> Response {
        sources[self.module].reject(&texts[self.module], self.error.clone())
    }
}

impl Besiding for Nexus {
    fn verified(
        &mut self,
        sources: &[String],
        texts: &[EthosPotential<File>],
    ) -> Result<(), Response> {
        loop {
            let Err(refusal) = self.verify() else {
                return Ok(());
            };
            if let ethos_zero::Error::Conceptual(data) = &refusal.error
                && let Problem::UnknownNamespace(stem) = &data.problem
            {
                let mut read = false;
                for module in &self.beside {
                    read |= &module.stem == stem;
                }
                let path =
                    FilePath::new(&sources[refusal.module]).with_file_name(format!("{stem}.ethos"));
                if !read && path.is_file() {
                    let (_, file) = path.to_string_lossy().into_owned().source()?;
                    self.beside.push(Module {
                        stem: stem.clone(),
                        file,
                    });
                    continue;
                }
            }
            return Err(refusal.refuse(sources, texts));
        }
    }
}

impl Rejecting for String {
    fn reject(&self, source: &EthosPotential<File>, error: ethos_zero::Error) -> Response {
        Response::Rejected(Rejected_Data {
            string: self.clone(),
            location: source.locate(&error),
            generation__error: error.error(),
        })
    }
}

impl Serving for Generation {
    fn serve(&mut self) -> Response {
        let sources = &self.string_vector;
        let directory = &self.string;
        let (mut nexus, texts) = match sources.gather() {
            Ok(read) => read,
            Err(response) => return response,
        };
        if let Err(response) = nexus.verified(sources, &texts) {
            return response;
        }
        let assembled = match nexus.assemble() {
            Ok(assembled) => assembled,
            Err(refusal) => return refusal.refuse(sources, &texts),
        };
        if let Err(error) = std::fs::create_dir_all(directory) {
            return Response::Unwritable(Unwritable_Data {
                first_string: directory.clone(),
                second_string: error.to_string(),
            });
        }
        let mut written = Vec::with_capacity(assembled.len());
        for module in assembled {
            let target = FilePath::new(directory).join(format!("{}.rs", module.stem));
            if let Err(error) = std::fs::write(&target, module.rust) {
                return Response::Unwritable(Unwritable_Data {
                    first_string: target.to_string_lossy().into_owned(),
                    second_string: error.to_string(),
                });
            }
            written.push(target.to_string_lossy().into_owned());
        }
        Response::Generated(written)
    }
}

impl Serving for String {
    fn serve(&mut self) -> Response {
        let sources = std::slice::from_ref(self);
        let (mut nexus, texts) = match sources.gather() {
            Ok(read) => read,
            Err(response) => return response,
        };
        match nexus.verified(sources, &texts) {
            Ok(()) => Response::Checked(vec![self.clone()]),
            Err(response) => response,
        }
    }
}

impl Serving for Vec<String> {
    fn serve(&mut self) -> Response {
        let sources = &self[..];
        let (mut nexus, texts) = match sources.gather() {
            Ok(read) => read,
            Err(response) => return response,
        };
        match nexus.verified(sources, &texts) {
            Ok(()) => Response::Verified(self.clone()),
            Err(response) => response,
        }
    }
}

impl Serving for Query {
    fn serve(&mut self) -> Response {
        match self {
            Self::Generate(generation) => generation.serve(),
            Self::Check(source) => source.serve(),
            Self::Verify(sources) => sources.serve(),
        }
    }
}

impl Answering for Potential<Query> {
    fn answer(&mut self, budget: &mut Budget) -> Response {
        match self.actualize(budget) {
            Ok(mut request) => request.serve(),
            Err(error) => Response::Malformed(error),
        }
    }
}

impl Exiting for Response {
    fn exit(&self) -> ExitCode {
        match self {
            Self::Generated(_) | Self::Checked(_) | Self::Verified(_) => ExitCode::SUCCESS,
            Self::Arguments(_)
            | Self::Malformed(_)
            | Self::Unreadable(_)
            | Self::Rejected(_)
            | Self::Unwritable(_) => ExitCode::FAILURE,
        }
    }
}

impl Invoking for [String] {
    fn invoke(&self) -> ExitCode {
        // The operator's limits are read first, before the request is.
        let mut budget = match Budget::configured() {
            Ok(budget) => budget,
            Err(refusal) => {
                eprintln!("{}", refusal.text());
                return refusal.exit();
            }
        };
        let response = match self {
            [] => {
                // The crate's own ethos, in the canonical print.
                return match EthosPotential::<File>::from(ETHOS).actualize() {
                    Ok(file) => {
                        print!("{}", file.print());
                        ExitCode::SUCCESS
                    }
                    Err(_) => ExitCode::FAILURE,
                };
            }
            [argument] => {
                let mut potential = Potential::<Query>::from(argument.as_str());
                potential.answer(&mut budget)
            }
            many => Response::Arguments(many.len() as datom_codec::Integer),
        };
        println!("{}", response.text());
        response.exit()
    }
}

fn main() -> ExitCode {
    std::env::args().skip(1).collect::<Vec<_>>().invoke()
}
