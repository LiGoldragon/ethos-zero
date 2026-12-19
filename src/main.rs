//! The ethos-zero CLI, expressed through its generated local Datom contract.

use std::path::Path as FilePath;
use std::process::ExitCode;

use datom_codec::{Actualizing as _, Budget, Datomizable, Path, Potential};
use ethos_zero::{
    Actualizing as _, Assembling as _, DigestBinding as CoreDigestBinding, File, Locating as _,
    Module, Nexus, Potential as EthosPotential, Printable as _, Problem, Refusal, Source,
    Spelled as _, Verifying as _,
};
use protos::{Compactable, Protosizable};

#[rustfmt::skip]
#[path = "ethos-zero.rs"]
mod contract;

mod configuration;

use configuration::Configured as _;
use contract::{
    Conceptual_Data as Generation_Conceptual_Data, ConfigurationRefusal, Generated_Data,
    Generation, Generation_Error, Handwritten as ContractHandwritten, Query, Rejected_Data,
    Response, Unreadable_Data, Unwritable_Data,
};

const ETHOS: &str = include_str!("../ethos-zero.ethos");

trait Serving {
    fn serve(&mut self) -> Response;
}
trait GenerationServing {
    fn serve_with(&mut self, bindings: &[CoreDigestBinding]) -> Response;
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
type LocatedSource = (String, EthosPotential<File>);
/// The trait whose capability reads an ethos source file into its checked-for-structure File.
trait Sourcing {
    fn source(&self) -> Result<Read, Response>;
}
/// The trait whose capability reads the root files of a Nexus, together.
trait Gathering {
    fn gather(&self) -> Result<(Nexus, Vec<LocatedSource>), Response>;
}
/// The trait whose capability turns an error in a read source into a located rejection.
trait Rejecting {
    fn reject(&self, source: &EthosPotential<File>, error: ethos_zero::Error) -> Response;
}
/// The trait whose capability turns a Nexus's refusal into a rejection of the file it lies in.
trait Refusing {
    fn refuse(&self, sources: &[LocatedSource]) -> Response;
}
/// The trait whose capability checks a Nexus whole, finding each sibling a
/// root names that the set does not hold from the file that imports it: the
/// file `<stem>.ethos` beside it, read for its names alone. A sibling is
/// sought where the check finds it unknown, and the check is made again with
/// it; one that is not there is refused as unknown.
trait Besiding {
    fn with_beside<T>(
        &mut self,
        sources: &mut Vec<LocatedSource>,
        read: impl Fn(&Self) -> Result<T, Refusal>,
    ) -> Result<T, Response>;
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
    fn gather(&self) -> Result<(Nexus, Vec<LocatedSource>), Response> {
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
            texts.push((source.clone(), potential));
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
    fn refuse(&self, sources: &[LocatedSource]) -> Response {
        let (path, text) = &sources[self.module];
        path.reject(text, self.error.clone())
    }
}

impl Besiding for Nexus {
    fn with_beside<T>(
        &mut self,
        sources: &mut Vec<LocatedSource>,
        read: impl Fn(&Self) -> Result<T, Refusal>,
    ) -> Result<T, Response> {
        loop {
            let refusal = match read(self) {
                Ok(value) => return Ok(value),
                Err(refusal) => refusal,
            };
            if let ethos_zero::Error::Conceptual(data) = &refusal.error
                && let Problem::UnknownNamespace(stem) = &data.problem
            {
                let mut read = false;
                for module in &self.beside {
                    read |= &module.stem == stem;
                }
                let path = FilePath::new(&sources[refusal.module].0)
                    .with_file_name(format!("{stem}.ethos"));
                if !read && path.is_file() {
                    let path = path.to_string_lossy().into_owned();
                    let (text, file) = path.source()?;
                    self.beside.push(Module {
                        stem: stem.clone(),
                        file,
                    });
                    sources.push((path, text));
                    continue;
                }
            }
            return Err(refusal.refuse(sources));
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
        self.serve_with(&[])
    }
}

impl Serving for contract::GenerationCrate {
    fn serve(&mut self) -> Response {
        let mut bindings = Vec::with_capacity(self.digest_binding_vector.len());
        for binding in &self.digest_binding_vector {
            let Ok(namespace) = Source::try_from(binding.second_string.as_str()) else {
                return Response::InvalidBinding(binding.second_string.clone());
            };
            if !self.generation.string_vector.iter().any(|p| {
                FilePath::new(p).file_stem().and_then(|s| s.to_str()) == Some(&binding.first_string)
            }) || !namespace.local()
                || binding.first_string.is_empty()
            {
                return Response::InvalidBinding(binding.first_string.clone());
            }
            bindings.push(CoreDigestBinding {
                stem: binding.first_string.clone(),
                namespace,
            });
        }
        self.generation.serve_with(&bindings)
    }
}

impl GenerationServing for Generation {
    fn serve_with(&mut self, bindings: &[CoreDigestBinding]) -> Response {
        let sources = &self.string_vector;
        let directory = &self.string;
        let (mut nexus, mut texts) = match sources.gather() {
            Ok(read) => read,
            Err(response) => return response,
        };
        let assembled = match nexus.with_beside(&mut texts, |nexus| nexus.assemble_in(bindings)) {
            Ok(assembled) => assembled,
            Err(response) => return response,
        };
        if let Err(error) = std::fs::create_dir_all(directory) {
            return Response::Unwritable(Unwritable_Data {
                first_string: directory.clone(),
                second_string: error.to_string(),
            });
        }
        let mut written = Vec::with_capacity(assembled.len());
        let mut handwritten = Vec::new();
        for (source, module) in sources.iter().zip(assembled) {
            let target = FilePath::new(directory).join(format!("{}.rs", module.stem));
            if let Err(error) = std::fs::write(&target, module.rust) {
                return Response::Unwritable(Unwritable_Data {
                    first_string: target.to_string_lossy().into_owned(),
                    second_string: error.to_string(),
                });
            }
            written.push(target.to_string_lossy().into_owned());
            for name in module.handwritten {
                handwritten.push(ContractHandwritten {
                    first_string: source.clone(),
                    second_string: name.namespace,
                    third_string: name.name,
                });
            }
        }
        Response::Generated(Generated_Data {
            string_vector: written,
            handwritten_vector: handwritten,
        })
    }
}

impl Serving for String {
    fn serve(&mut self) -> Response {
        let sources = std::slice::from_ref(self);
        let (mut nexus, mut texts) = match sources.gather() {
            Ok(read) => read,
            Err(response) => return response,
        };
        match nexus.with_beside(&mut texts, Nexus::verify) {
            Ok(()) => Response::Checked(vec![self.clone()]),
            Err(response) => response,
        }
    }
}

impl Serving for Vec<String> {
    fn serve(&mut self) -> Response {
        let sources = &self[..];
        let (mut nexus, mut texts) = match sources.gather() {
            Ok(read) => read,
            Err(response) => return response,
        };
        match nexus.with_beside(&mut texts, Nexus::verify) {
            Ok(()) => Response::Verified(self.clone()),
            Err(response) => response,
        }
    }
}

impl Serving for Query {
    fn serve(&mut self) -> Response {
        match self {
            Self::Generate(generation) => generation.serve(),
            Self::GenerateCrate(generation) => generation.serve(),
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
            | Self::InvalidBinding(_)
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
