//! What is asked is done, and the answer says it.

use protos::Composable;

use crate::command::{
    Answer, Generated, Misasked, Parsed, Refusal, Refused, Request, Specified, WrittenOut,
};
use crate::file::{Finding, Loading, Positioning, Storing, WritingOut};
use crate::parse::Showing;
use crate::rust::Generating;
use crate::specify::Specifying;

pub trait Asking {
    /// Reads this text as a request, and answers it.
    fn ask(&self) -> Answer;
}

impl Asking for str {
    fn ask(&self) -> Answer {
        let asked = Request::read(self).map_err(|error| {
            Refusal::Misasked(Misasked {
                position: self.position(&error),
                problem: error.problem,
            })
        });
        match asked.and_then(|request| request.answer()) {
            Ok(answer) => answer,
            Err(refusal) => Answer::Refused(Refused(refusal)),
        }
    }
}

pub trait Answering {
    fn answer(&self) -> Result<Answer, Refusal>;
}

impl Answering for Request {
    fn answer(&self) -> Result<Answer, Refusal> {
        match self {
            Self::WriteOut(asked) => {
                let sources = asked.0.environment()?.sources(&asked.0.module_name)?;
                let files = sources
                    .iter()
                    .map(WritingOut::file)
                    .collect::<Result<_, _>>()?;
                Ok(Answer::WrittenOut(WrittenOut(files)))
            }
            Self::Parse(asked) => {
                let sources = asked.0.environment()?.sources(&asked.0.module_name)?;
                let structures = sources
                    .iter()
                    .map(|source| Ok(source.structure()?.shown()))
                    .collect::<Result<_, _>>()?;
                Ok(Answer::Parsed(Parsed(structures)))
            }
            Self::Specify(asked) => {
                let module = asked.0.environment()?.specify(&asked.0.module_name)?;
                Ok(Answer::Specified(Specified(module)))
            }
            Self::Generate(asked) => {
                let environment = asked.load.environment()?;
                let module = environment.specify(&asked.load.module_name)?;
                asked
                    .generated_path
                    .0
                    .store(&module.rust(&environment.prelude))?;
                Ok(Answer::Generated(Generated(asked.generated_path.clone())))
            }
        }
    }
}
