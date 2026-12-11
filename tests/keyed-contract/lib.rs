//! Two Libraries generated together as a Nexus's modules from
//! fixtures/nexus/keyed-locks, compiled as a crate of their own: `keys`
//! declares a word newtype and no map, `locks` declares a map keyed by it
//! from the other module, as a map in another crate keys by an imported
//! name. It compiles once with no `datom-codec` at all and once with its
//! `datom` feature, where a map of it reads from datom text and writes back,
//! and in both it archives with rkyv and restores equal. `wrapped` declares a
//! local newtype over that imported word and a map keyed by the newtype: the
//! wrapper derives native ordering, which `Keying` asks of it, so it compiles.
//! `lookup` declares such a wrapper and no map of its own: only a trait's
//! capability yields a map keyed by it, and a caller inserts into that map.

#[path = "../generated/nexus/keyed-locks/keys.rs"]
pub mod keys;
#[path = "../generated/nexus/keyed-locks/locks.rs"]
pub mod locks;
#[path = "../generated/nexus/keyed-locks/lookup.rs"]
pub mod lookup;
#[path = "../generated/nexus/keyed-locks/wrapped.rs"]
pub mod wrapped;

#[cfg(test)]
mod keyed {
    use super::keys::LockName;
    use super::locks::Locks;
    use std::collections::BTreeMap;

    fn locks() -> Locks {
        Locks(BTreeMap::from([
            (LockName("deploy".to_owned()), 43),
            (LockName("build".to_owned()), 42),
        ]))
    }

    #[test]
    fn a_map_keyed_by_an_imported_word_archives_and_restores() {
        type ArchiveError = rkyv::rancor::Error;
        let locks = locks();
        let bytes = rkyv::to_bytes::<ArchiveError>(&locks).expect("the map archives");
        assert_eq!(
            rkyv::from_bytes::<Locks, ArchiveError>(&bytes).expect("the map restores"),
            locks
        );
    }

    #[cfg(feature = "datom")]
    #[test]
    fn a_map_keyed_by_an_imported_word_round_trips_as_datom_text() {
        use datom_codec::{Actualizing, Budget, Datomizable, Potential};
        use protos::{Compactable, Protosizable, ReaderBudget};
        let budget = || Budget {
            remaining: 1024,
            reader: ReaderBudget::try_from(1024).unwrap(),
            depth: 0,
            maximum_depth: 1024,
        };
        let text = "⦃ build.42 deploy.43 ⦄";
        let read = Potential::<Locks>::from(text)
            .actualize(&mut budget())
            .expect("the map reads");
        assert_eq!(read, locks());
        assert_eq!(read.datomize(vec![]).protosize().compact(), text);
    }
}

#[cfg(test)]
mod wrapped_key {
    use super::keys::LockName;
    use super::wrapped::{Handle, Held};
    use std::collections::BTreeMap;

    fn held() -> Held {
        Held(BTreeMap::from([
            (Handle(LockName("deploy".to_owned())), 43),
            (Handle(LockName("build".to_owned())), 42),
        ]))
    }

    #[test]
    fn a_wrapper_over_an_imported_word_is_ordered_natively() {
        assert!(Handle(LockName("build".to_owned())) < Handle(LockName("deploy".to_owned())));
        assert_eq!(held().0.keys().next().unwrap().0.0, "build");
    }

    #[test]
    fn a_map_keyed_by_a_wrapper_archives_and_restores() {
        type ArchiveError = rkyv::rancor::Error;
        let held = held();
        let bytes = rkyv::to_bytes::<ArchiveError>(&held).expect("the map archives");
        assert_eq!(
            rkyv::from_bytes::<Held, ArchiveError>(&bytes).expect("the map restores"),
            held
        );
    }

    #[cfg(feature = "datom")]
    #[test]
    fn a_map_keyed_by_a_wrapper_round_trips_as_datom_text() {
        use datom_codec::{Actualizing, Budget, Datomizable, Potential};
        use protos::{Compactable, Protosizable, ReaderBudget};
        let budget = || Budget {
            remaining: 1024,
            reader: ReaderBudget::try_from(1024).unwrap(),
            depth: 0,
            maximum_depth: 1024,
        };
        let text = "⦃ build.42 deploy.43 ⦄";
        let read = Potential::<Held>::from(text)
            .actualize(&mut budget())
            .expect("the map reads");
        assert_eq!(read, held());
        assert_eq!(read.datomize(vec![]).protosize().compact(), text);
    }
}

#[cfg(test)]
mod capability_key {
    use super::keys::LockName;
    use super::lookup::{Lookup, Tag};
    use std::collections::BTreeMap;

    struct Registry;

    impl Lookup for Registry {
        fn list(&self) -> BTreeMap<Tag, i64> {
            let mut listed = BTreeMap::new();
            listed.insert(Tag(LockName("deploy".to_owned())), 43);
            listed.insert(Tag(LockName("build".to_owned())), 42);
            listed
        }
    }

    #[test]
    fn a_map_a_capability_yields_is_keyed_by_an_ordered_wrapper() {
        let listed = Registry.list();
        assert_eq!(listed.keys().next().unwrap().0.0, "build");
        assert_eq!(listed.len(), 2);
    }
}
