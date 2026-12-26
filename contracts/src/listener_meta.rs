//! The module `listener_meta`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Changed(#[rkyv(omit_bounds)] pub Set);
#[cfg(feature = "datom")]
protos::wrapped!(Changed);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Configure(#[rkyv(omit_bounds)] pub Set);
#[cfg(feature = "datom")]
protos::wrapped!(Configure);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Configured(#[rkyv(omit_bounds)] pub Set);
#[cfg(feature = "datom")]
protos::wrapped!(Configured);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Input {
    Configure(#[rkyv(omit_bounds)] Configure),
    Read,
    Remember(#[rkyv(omit_bounds)] Remember),
    Subscribe,
}
#[cfg(feature = "datom")]
protos::variants!(Input { Read Subscribe } { Configure Remember });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Output {
    Configured(#[rkyv(omit_bounds)] Configured),
    Configuration(#[rkyv(omit_bounds)] super::listener::Configuration),
    Remembered(#[rkyv(omit_bounds)] Remembered),
    Subscribed(#[rkyv(omit_bounds)] Subscribed),
    Changed(#[rkyv(omit_bounds)] Changed),
    Refused(#[rkyv(omit_bounds)] Refused),
}
#[cfg(feature = "datom")]
protos::variants!(Output {} { Configured Configuration Remembered Subscribed Changed Refused });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Refused {
    UnknownBackend(#[rkyv(omit_bounds)] super::listener::UnknownBackend),
    InvalidValue,
    Unwritable,
}
#[cfg(feature = "datom")]
protos::variants!(Refused { InvalidValue Unwritable } { UnknownBackend });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Remember {
    #[rkyv(omit_bounds)] pub moment: super::listener::Moment,
    #[rkyv(omit_bounds)] pub text: super::listener::Text,
}
#[cfg(feature = "datom")]
protos::sculpted!(Remember { moment text } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Remembered(#[rkyv(omit_bounds)] pub super::listener::JobId);
#[cfg(feature = "datom")]
protos::wrapped!(Remembered);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RemoveBackend(#[rkyv(omit_bounds)] pub super::listener::BackendName);
#[cfg(feature = "datom")]
protos::wrapped!(RemoveBackend);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RemoveTerm(#[rkyv(omit_bounds)] pub super::listener::Term);
#[cfg(feature = "datom")]
protos::wrapped!(RemoveTerm);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Set {
    Backend(#[rkyv(omit_bounds)] super::listener::Backend),
    RemoveBackend(#[rkyv(omit_bounds)] RemoveBackend),
    Order(#[rkyv(omit_bounds)] super::listener::Order),
    Delivery(#[rkyv(omit_bounds)] super::listener::Delivery),
    RetranscriptionDelivery(#[rkyv(omit_bounds)] super::listener::RetranscriptionDelivery),
    Sequence(#[rkyv(omit_bounds)] super::listener::Sequence),
    AudioKept(#[rkyv(omit_bounds)] super::listener::AudioKept),
    TextKept(#[rkyv(omit_bounds)] super::listener::TextKept),
    Term(#[rkyv(omit_bounds)] super::listener::Term),
    RemoveTerm(#[rkyv(omit_bounds)] RemoveTerm),
    Kilobits(#[rkyv(omit_bounds)] super::listener::Kilobits),
    Source(#[rkyv(omit_bounds)] super::listener::Source),
    HistoryLength(#[rkyv(omit_bounds)] super::listener::HistoryLength),
    AudioDirectory(#[rkyv(omit_bounds)] super::listener::AudioDirectory),
    Stall(#[rkyv(omit_bounds)] super::listener::Stall),
    StartDeadline(#[rkyv(omit_bounds)] super::listener::StartDeadline),
    DesktopDeadline(#[rkyv(omit_bounds)] super::listener::DesktopDeadline),
    PublicationCapacity(#[rkyv(omit_bounds)] super::listener::PublicationCapacity),
    RecordingSettings(#[rkyv(omit_bounds)] super::listener::RecordingSettings),
}
#[cfg(feature = "datom")]
protos::variants!(Set {} { Backend RemoveBackend Order Delivery RetranscriptionDelivery Sequence AudioKept TextKept Term RemoveTerm Kilobits Source HistoryLength AudioDirectory Stall StartDeadline DesktopDeadline PublicationCapacity RecordingSettings });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(serialize_bounds(__S: rkyv::ser::Writer + rkyv::ser::Allocator, __S::Error: rkyv::rancor::Source), deserialize_bounds(__D::Error: rkyv::rancor::Source), bytecheck(bounds(__C: rkyv::validation::ArchiveContext, __C::Error: rkyv::rancor::Source)))]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Subscribed(#[rkyv(omit_bounds)] pub super::listener::Configuration);
#[cfg(feature = "datom")]
protos::wrapped!(Subscribed);
