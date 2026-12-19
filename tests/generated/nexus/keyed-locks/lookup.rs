#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Tag(pub super::keys::LockName);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Tag {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
pub trait Lookup {
    fn list(&self) -> alloc::collections::BTreeMap<Tag, i64>;
}
#[rustfmt::skip]
impl ::signal::Contracted for Tag {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(6058090136953062964i64),
        &[<super::keys::LockName as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
