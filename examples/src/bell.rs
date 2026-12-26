//! The module `bell`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Bell {
    pub loudness: Loudness,
    pub timer: super::clock::Timer,
}
protos::sculpted!(Bell { loudness timer } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Loudness {
    Soft,
    Loud,
}
protos::variants!(Loudness { Soft Loud } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Silence {
    pub bell: Bell,
    pub until: Until,
}
protos::sculpted!(Silence { bell until } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Until(pub super::clock::Timer);
protos::wrapped!(Until);

pub trait Ringing {
    fn ring(&mut self, loudness: Loudness);
}
