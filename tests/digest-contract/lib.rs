//! The built generator emits these modules for each peer. The siblings
//! `signal` (our leaf) and `library` are distinct from the Signal crate
//! (`::signal`) that supplies the greeting protocol.
macro_rules! peer {
    ($peer:ident) => {
        mod $peer {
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
            pub mod beta;
            pub mod downstream;
        }
    };
}

cycle_peer!(baseline_cycle);
cycle_peer!(revision_cycle);

// Both generated peers name the declarations by the authored `:crate:cycle`
// namespace. One representative surface is enough to prove their Rust compiles;
// their DIGEST exports remain separate at the explicit paths above.
pub mod cycle {
    pub use crate::baseline_cycle::alpha::Alpha;
    pub use crate::baseline_cycle::beta::Beta;
}

// There is deliberately no DIGEST here. The generated Beta still uses the
// hand-written type, while its absent Ethos declaration makes the edge an
// omission report rather than a const reference to this module.
pub mod handwritten {
    #[derive(
        rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash,
    )]
    pub struct Missing(pub String);
}

#[cfg(test)]
mod tests {
    use super::{baseline, baseline_cycle, revision, revision_cycle, rewrite};
    use ::signal::{ContractDigest, Contracted, Handshake, HandshakeReceipt};

    fn fnv(bytes: impl IntoIterator<Item = u8>) -> i64 {
        let mut hash = 14_695_981_039_346_656_037_u64;
        for byte in bytes {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(1_099_511_628_211);
        }
        hash as i64
    }

    fn cycle_own(alpha: &str, beta: &str) -> ContractDigest {
        // The SCC's fixed order is its stems' lexical order. Length prefixes
        // keep two adjacent sources and stems from admitting another split.
        let mut bytes = Vec::new();
        for (stem, source) in [("alpha", alpha), ("beta", beta)] {
            bytes.extend_from_slice(&(stem.len() as u64).to_le_bytes());
            bytes.extend_from_slice(stem.as_bytes());
            bytes.extend_from_slice(&(source.len() as u64).to_le_bytes());
            bytes.extend_from_slice(source.as_bytes());
        }
        ContractDigest(fnv(bytes))
    }

    #[test]
    fn digests_compose_the_canonical_print_and_each_import_once_in_source_order() {
        // These fixtures are in File::print() form, including its final LF.
        // The oracle hashes the source, not the literal in the generated Rust.
        let own = |source| Handshake::of_source(source).contract_digest;
        let leaf = Handshake::composed(own(include_str!("baseline/signal.ethos")), &[]);
        assert_eq!(baseline::signal::DIGEST, leaf);

        // The Library has no import section entries: its only dependency
        // is the inline qualified field signal:Total.
        let library = Handshake::composed(own(include_str!("baseline/library.ethos")), &[leaf]);
        assert_eq!(baseline::library::DIGEST, library);

        // Explicit library:Reading precedes the inline external Signal name;
        // the repeated sibling reference and rooted std/core imports add none.
        let outer = Handshake::composed(
            own(include_str!("baseline/outer.ethos")),
            &[library, ::signal::DIGEST],
        );
        assert_eq!(baseline::outer::DIGEST, outer);
        assert_eq!(baseline::outer::Input::greeting().contract_digest, outer);
    }

    #[test]
    fn changing_only_the_leaf_type_changes_the_whole_chain_and_refuses_the_old_peer() {
        assert_ne!(baseline::signal::DIGEST, revision::signal::DIGEST);
        assert_ne!(baseline::library::DIGEST, revision::library::DIGEST);
        assert_ne!(baseline::outer::DIGEST, revision::outer::DIGEST);

        let before = baseline::outer::Input::greeting();
        let after = revision::outer::Input::greeting();
        assert_eq!(after.contract_digest, revision::outer::DIGEST);
        assert_ne!(before.contract_digest, after.contract_digest);
        assert_eq!(
            revision::outer::Input::receipt(&before),
            HandshakeReceipt::ContractMismatch(revision::outer::DIGEST)
        );
        assert_eq!(
            baseline::outer::Input::receipt(&after),
            HandshakeReceipt::ContractMismatch(baseline::outer::DIGEST)
        );
    }

    #[test]
    fn identical_or_merely_reformatted_peers_greet() {
        assert_eq!(baseline::signal::DIGEST, rewrite::signal::DIGEST);
        assert_eq!(baseline::library::DIGEST, rewrite::library::DIGEST);
        assert_eq!(baseline::outer::DIGEST, rewrite::outer::DIGEST);

        let greeting = baseline::outer::Input::greeting();
        let greeted = HandshakeReceipt::Greeted(baseline::outer::DIGEST);
        assert_eq!(baseline::outer::Input::receipt(&greeting), greeted);
        assert_eq!(rewrite::outer::Input::receipt(&greeting), greeted);
    }

    #[test]
    fn a_cycle_has_one_digest_in_fixed_order_and_carries_its_outgoing_dependency() {
        let own = cycle_own(
            include_str!("baseline_cycle/alpha.ethos"),
            include_str!("baseline_cycle/beta.ethos"),
        );
        let expected = Handshake::composed(own, &[::signal::DIGEST]);
        assert_eq!(baseline_cycle::alpha::DIGEST, expected);
        assert_eq!(baseline_cycle::beta::DIGEST, expected);
        assert_ne!(expected, Handshake::composed(own, &[]));
    }

    #[test]
    fn changing_one_cycle_member_changes_the_cycle_and_its_downstream_digest() {
        assert_eq!(baseline_cycle::alpha::DIGEST, baseline_cycle::beta::DIGEST);
        assert_eq!(revision_cycle::alpha::DIGEST, revision_cycle::beta::DIGEST);
        assert_ne!(baseline_cycle::alpha::DIGEST, revision_cycle::alpha::DIGEST);
        assert_ne!(
            baseline_cycle::downstream::DIGEST,
            revision_cycle::downstream::DIGEST
        );

        let baseline_downstream = Handshake::composed(
            Handshake::of_source(include_str!("baseline_cycle/downstream.ethos")).contract_digest,
            &[baseline_cycle::alpha::DIGEST],
        );
        let revision_downstream = Handshake::composed(
            Handshake::of_source(include_str!("revision_cycle/downstream.ethos")).contract_digest,
            &[revision_cycle::alpha::DIGEST],
        );
        assert_eq!(baseline_cycle::downstream::DIGEST, baseline_downstream);
        assert_eq!(revision_cycle::downstream::DIGEST, revision_downstream);
    }
}
