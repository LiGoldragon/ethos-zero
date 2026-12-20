//! The built generator emits these modules for each peer. The siblings
//! `signal` (our leaf) and `library` are distinct from the Signal crate
//! (`::signal`) that supplies the greeting protocol.
macro_rules! peer {
    ($peer:ident) => {
        mod $peer {
            pub mod applied;
            pub mod library;
            pub mod outer;
            pub mod signal;
        }
    };
}

peer!(baseline);
peer!(revision);
peer!(rewrite);

// These modules, like the peers above, exist only in the generated check crate.
macro_rules! cycle_peer {
    ($peer:ident) => {
        mod $peer {
            pub mod alpha;
            pub mod downstream;
        }
    };
}

cycle_peer!(baseline_cycle);
cycle_peer!(revision_cycle);

// A hand-written type no Ethos file declares: the generated Beta carries it,
// reported as Handwritten, and it bears its digest by hand, which Beta's
// digest takes in. Without this impl the crate does not build.
pub mod handwritten {
    #[derive(
        rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash,
    )]
    pub struct Missing(pub String);

    impl ::signal::Contracted for Missing {
        const CONTRACT_DIGEST: ::signal::ContractDigest =
            ::signal::Handshake::of_source("Library\n[]\n[ Missing.String ]\n").contract_digest;
    }

    // Kept carries C on the wire, so Kept<C> bears a digest that composes
    // its Library declaration with C's digest.
    #[derive(
        rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash,
    )]
    pub struct Kept<C>(pub C);

    const KEPT_SOURCE: &str = "Library\n[]\n[ Kept<Kept>.{ Kept } ]\n";

    impl<C: ::signal::Contracted> ::signal::Contracted for Kept<C> {
        const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
            ::signal::Handshake::of_source(KEPT_SOURCE).contract_digest,
            &[C::CONTRACT_DIGEST],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{baseline, baseline_cycle, revision, revision_cycle, rewrite};
    use ::signal::{ContractDigest, Contracted, Greeting, Handshake, HandshakeReceipt};

    fn fnv(bytes: impl IntoIterator<Item = u8>) -> i64 {
        let mut hash = 14_695_981_039_346_656_037_u64;
        for byte in bytes {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(1_099_511_628_211);
        }
        hash as i64
    }

    /// A declaration's own digest: its canonical print as the only type of
    /// a Library.
    fn own(declaration: &str) -> ContractDigest {
        ContractDigest(fnv(format!("Library\n[]\n[ {declaration} ]\n").into_bytes()))
    }

    /// A type already entered, named and not entered again.
    fn named(name: &str) -> ContractDigest {
        ContractDigest(fnv(name.bytes()))
    }

    fn leaf(total: &str) -> ContractDigest {
        Handshake::composed(own(&format!("Total.{total}")), &[])
    }

    #[test]
    fn each_type_composes_its_print_with_each_type_it_names_and_the_greeting_is_input_and_output() {
        let total = leaf("Integer");
        assert_eq!(baseline::signal::Total::CONTRACT_DIGEST, total);
        let reading = Handshake::composed(own("Reading.{ signal:Total }"), &[total]);
        assert_eq!(baseline::library::Reading::CONTRACT_DIGEST, reading);
        let input = Handshake::composed(own("Input.[ Inspect.{ library:Reading } ]"), &[reading]);
        let output = Handshake::composed(own("Output.[ Inspected.Integer ]"), &[]);
        assert_eq!(baseline::outer::Output::CONTRACT_DIGEST, output);
        // Input bears its own digest; the greeting is the Signal's, apart.
        assert_eq!(baseline::outer::Input::CONTRACT_DIGEST, input);
        let greeting = Handshake::composed(input, &[output]);
        assert_eq!(baseline::outer::Input::GREETING, greeting);
        assert_eq!(baseline::outer::Input::greeting().contract_digest, greeting);
    }

    #[test]
    fn changing_only_the_leaf_type_changes_the_whole_chain_and_refuses_the_old_peer() {
        assert_eq!(revision::signal::Total::CONTRACT_DIGEST, leaf("String"));
        assert_ne!(
            baseline::library::Reading::CONTRACT_DIGEST,
            revision::library::Reading::CONTRACT_DIGEST
        );
        assert_eq!(
            baseline::outer::Output::CONTRACT_DIGEST,
            revision::outer::Output::CONTRACT_DIGEST
        );

        let before = baseline::outer::Input::greeting();
        let after = revision::outer::Input::greeting();
        assert_ne!(before.contract_digest, after.contract_digest);
        assert_eq!(
            revision::outer::Input::receipt(&before),
            HandshakeReceipt::ContractMismatch(revision::outer::Input::GREETING)
        );
        assert_eq!(
            baseline::outer::Input::receipt(&after),
            HandshakeReceipt::ContractMismatch(baseline::outer::Input::GREETING)
        );
    }

    #[test]
    fn identical_or_merely_reformatted_peers_greet() {
        assert_eq!(
            baseline::signal::Total::CONTRACT_DIGEST,
            rewrite::signal::Total::CONTRACT_DIGEST
        );
        assert_eq!(
            baseline::library::Reading::CONTRACT_DIGEST,
            rewrite::library::Reading::CONTRACT_DIGEST
        );
        let greeting = baseline::outer::Input::greeting();
        let greeted = HandshakeReceipt::Greeted(baseline::outer::Input::GREETING);
        assert_eq!(baseline::outer::Input::receipt(&greeting), greeted);
        assert_eq!(rewrite::outer::Input::receipt(&greeting), greeted);
    }

    #[test]
    fn a_handwritten_head_bears_a_digest_for_each_application() {
        use super::handwritten::Kept;
        let count = Handshake::composed(own("Count.Integer"), &[]);
        assert_eq!(baseline::applied::Count::CONTRACT_DIGEST, count);
        let label = Handshake::composed(own("Label.String"), &[]);
        assert_eq!(baseline::applied::Label::CONTRACT_DIGEST, label);
        let own_kept = own("Kept<Kept>.{ Kept }");
        let kept = Kept::<baseline::applied::Count>::CONTRACT_DIGEST;
        let kept_label = Kept::<baseline::applied::Label>::CONTRACT_DIGEST;
        assert_eq!(kept, Handshake::composed(own_kept, &[count]));
        assert_eq!(kept_label, Handshake::composed(own_kept, &[label]));
        assert_ne!(kept, kept_label);
        assert_eq!(
            super::handwritten::Missing::CONTRACT_DIGEST,
            own("Missing.String")
        );
        // Applied takes in the instantiated head and the separate Count field.
        assert_eq!(
            baseline::applied::Applied::CONTRACT_DIGEST,
            Handshake::composed(own("Applied.{ Kept<Count> Count }"), &[kept, count])
        );
        // Reformatting the file moves nothing.
        assert_eq!(
            baseline::applied::Applied::CONTRACT_DIGEST,
            rewrite::applied::Applied::CONTRACT_DIGEST
        );
    }

    #[test]
    fn a_handwritten_head_builds_and_takes_in_builtin_argument_digests() {
        use super::handwritten::Kept;
        use baseline::applied::{Count, Listed, Named};

        let count = Handshake::composed(own("Count.Integer"), &[]);
        let vector = Handshake::composed(named("Vector"), &[count]);
        let own_kept = own("Kept<Kept>.{ Kept }");
        let kept_vector = Handshake::composed(own_kept, &[vector]);
        let kept_string = Handshake::composed(own_kept, &[named("String")]);
        assert_eq!(Kept::<Vec<Count>>::CONTRACT_DIGEST, kept_vector);
        assert_eq!(Kept::<String>::CONTRACT_DIGEST, kept_string);
        assert_eq!(
            Listed::CONTRACT_DIGEST,
            Handshake::composed(own("Listed.{ Kept<⟦Count⟧> }"), &[kept_vector])
        );
        assert_eq!(
            Named::CONTRACT_DIGEST,
            Handshake::composed(own("Named.{ Kept<String> }"), &[kept_string])
        );
    }

    #[test]
    fn two_types_that_name_each_other_each_enter_the_other_once() {
        let alpha = own("Alpha.{ Option<Beta> }");
        let beta = own("Beta.{\n    ⟦Alpha⟧\n    Missing }");
        let missing = super::handwritten::Missing::CONTRACT_DIGEST;
        assert_eq!(
            baseline_cycle::alpha::Alpha::CONTRACT_DIGEST,
            Handshake::composed(
                alpha,
                &[Handshake::composed(beta, &[named("Alpha"), missing])]
            )
        );
        assert_eq!(
            baseline_cycle::alpha::Beta::CONTRACT_DIGEST,
            Handshake::composed(
                beta,
                &[Handshake::composed(alpha, &[named("Beta")]), missing]
            )
        );
        assert_eq!(
            baseline_cycle::downstream::Downstream::CONTRACT_DIGEST,
            Handshake::composed(
                own("Downstream.⟦Alpha⟧"),
                &[baseline_cycle::alpha::Alpha::CONTRACT_DIGEST]
            )
        );
        assert_eq!(
            baseline_cycle::alpha::Marker::CONTRACT_DIGEST,
            Handshake::composed(own("Marker.Integer"), &[])
        );
    }

    #[test]
    fn changing_one_of_the_pair_changes_both_and_what_names_them_and_nothing_else() {
        assert_ne!(
            baseline_cycle::alpha::Beta::CONTRACT_DIGEST,
            revision_cycle::alpha::Beta::CONTRACT_DIGEST
        );
        assert_ne!(
            baseline_cycle::alpha::Alpha::CONTRACT_DIGEST,
            revision_cycle::alpha::Alpha::CONTRACT_DIGEST
        );
        assert_ne!(
            baseline_cycle::downstream::Downstream::CONTRACT_DIGEST,
            revision_cycle::downstream::Downstream::CONTRACT_DIGEST
        );
        assert_eq!(
            baseline_cycle::alpha::Marker::CONTRACT_DIGEST,
            revision_cycle::alpha::Marker::CONTRACT_DIGEST
        );
        let beta = own("Beta.{\n    ⟦Alpha⟧\n    Missing\n    Integer }");
        assert_eq!(
            revision_cycle::alpha::Beta::CONTRACT_DIGEST,
            Handshake::composed(
                beta,
                &[
                    Handshake::composed(own("Alpha.{ Option<Beta> }"), &[named("Beta")]),
                    super::handwritten::Missing::CONTRACT_DIGEST
                ]
            )
        );
    }
}
