//! What is wrong is said, in a type, at its place. Nothing is mended.

use ethos::answer::Asking;
use protos::Datomizable;

#[test]
fn a_module_is_refused() {
    for (module, refusal) in [
        (
            "twice",
            "Unread.{ refused/twice.Types { 2 1 } Twice.Timer }",
        ),
        ("inline", "DeclaredTwice.{ inline Name.Label }"),
        ("masked", "DeclaredTwice.{ inline Name.Label }"),
        ("clash", "DeclaredTwice.{ clash Name.Timer }"),
        ("outcome", "DeclaredTwice.{ outcome Name.Outcome }"),
        ("undeclared", "Undeclared.{ undeclared Miliseconds }"),
        ("missing", "Undeclared.{ clock Hours }"),
        ("unshaped", "UnknownShape.{ unshaped Circle }"),
        (
            "place",
            "Unread.{ refused/place.Types { 4 3 } Expected.«BareName Named Applied Pillared» }",
        ),
        (
            "unclosed",
            "Unread.{ refused/unclosed.Types { 1 7 } Unclosed.«{» }",
        ),
        (
            "every",
            "Unread.{ refused/every.Imports { 1 7 } Unknown.Every }",
        ),
        ("extension", "UnknownExtension.refused/extension.Typs"),
        ("fileless", "Fileless.fileless"),
        (
            "nowhere",
            "Unopened.{ nowhere «No such file or directory (os error 2)» }",
        ),
        ("absent", "UnknownModule.absent"),
    ] {
        let request =
            format!("Specify.{{ ../ethos/language/prelude.datom ethos.datom refused {module} }}");
        let answer = request.ask().datom();
        let words: Vec<_> = answer.split_whitespace().collect();
        assert_eq!(words.join(" "), format!("Refused.{refusal}"), "{module}");
    }
}

#[test]
fn a_request_is_refused() {
    for (request, refusal) in [
        ("", "Misasked.{ { 1 1 } Missing }"),
        ("Specify.{ a b c }", "Misasked.{ { 1 9 } Arity.{ 4 3 } }"),
        (
            "Mend.{ a b c d }",
            "Misasked.{ { 1 1 } Unknown.«Mend.{ a b c d }» }",
        ),
        (
            "Specify.{ ../ethos/language/prelude.datom ethos.datom tomorrow clock }",
            "UnknownEnvironment.tomorrow",
        ),
    ] {
        let answer = request.ask().datom();
        let words: Vec<_> = answer.split_whitespace().collect();
        assert_eq!(words.join(" "), format!("Refused.{refusal}"));
    }
}
