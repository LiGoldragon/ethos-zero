//! The module `listener_meta`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Changed(pub Set);
protos::wrapped!(Changed);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Configure(pub Set);
protos::wrapped!(Configure);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Configured(pub Set);
protos::wrapped!(Configured);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Input {
    Configure(Configure),
    Read,
    Remember(Remember),
    Subscribe,
}
protos::variants!(Input { Read Subscribe } { Configure Remember });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Output {
    Configured(Configured),
    Configuration(super::listener::Configuration),
    Remembered(Remembered),
    Subscribed(Subscribed),
    Changed(Changed),
    Refused(Refused),
}
protos::variants!(Output {} { Configured Configuration Remembered Subscribed Changed Refused });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Refused {
    UnknownBackend(super::listener::UnknownBackend),
    InvalidValue,
    Unwritable,
}
protos::variants!(Refused { InvalidValue Unwritable } { UnknownBackend });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Remember {
    pub moment: super::listener::Moment,
    pub text: super::listener::Text,
}
protos::sculpted!(Remember { moment text } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Remembered(pub super::listener::JobId);
protos::wrapped!(Remembered);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RemoveBackend(pub super::listener::BackendName);
protos::wrapped!(RemoveBackend);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RemoveTerm(pub super::listener::Term);
protos::wrapped!(RemoveTerm);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Set {
    Backend(super::listener::Backend),
    RemoveBackend(RemoveBackend),
    Order(super::listener::Order),
    Delivery(super::listener::Delivery),
    RetranscriptionDelivery(super::listener::RetranscriptionDelivery),
    Sequence(super::listener::Sequence),
    AudioKept(super::listener::AudioKept),
    TextKept(super::listener::TextKept),
    Term(super::listener::Term),
    RemoveTerm(RemoveTerm),
    Kilobits(super::listener::Kilobits),
    Source(super::listener::Source),
    HistoryLength(super::listener::HistoryLength),
    AudioDirectory(super::listener::AudioDirectory),
    Stall(super::listener::Stall),
    StartDeadline(super::listener::StartDeadline),
    DesktopDeadline(super::listener::DesktopDeadline),
    PublicationCapacity(super::listener::PublicationCapacity),
    RecordingSettings(super::listener::RecordingSettings),
}
protos::variants!(Set {} { Backend RemoveBackend Order Delivery RetranscriptionDelivery Sequence AudioKept TextKept Term RemoveTerm Kilobits Source HistoryLength AudioDirectory Stall StartDeadline DesktopDeadline PublicationCapacity RecordingSettings });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Subscribed(pub super::listener::Configuration);
protos::wrapped!(Subscribed);
