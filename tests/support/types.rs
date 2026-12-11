//! Hand-written types used by the generated Rust fixtures.

pub struct Wrapper<T>(pub T);

/// The stand-in for the signal library's `Frame`: one frame of a stream,
/// archived as every Output is, so each frame on the wire is one Output.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Frame<State, Change> {
    Opened(State),
    Changed(Change),
    Lagged(State),
    Ended(Ending),
}

/// The stand-in for how the signal library's stream ends.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Ending {
    Closed,
    Refused,
}

/// The stand-in for the signal library's live `Stream` of frames, never
/// archived: here the frames it will yield, in order.
pub struct Stream<State, Change>(pub std::vec::IntoIter<Frame<State, Change>>);

impl<State, Change> Iterator for Stream<State, Change> {
    type Item = Frame<State, Change>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

/// What the trait fixtures import from `super`: the error a capability
/// yields, and the traits a type is asserted to bear.
pub enum SinkError {
    Closed,
    Full,
}
pub trait Summarizable {
    fn summarize(&self) -> String;
}
pub trait Fillable {}
pub trait Serializable {}
