//! `ethos '<Request>'`: one request, one answer, both in Datom. The two types
//! are in `language/command.Types`.

use std::process::ExitCode;

use ethos::answer::Asking;
use ethos::command::Answer;
use protos::Datomizable;

fn main() -> ExitCode {
    let request = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let answer = request.ask();
    println!("{}", answer.datom());
    match answer {
        Answer::Refused(_) => ExitCode::FAILURE,
        _ => ExitCode::SUCCESS,
    }
}
