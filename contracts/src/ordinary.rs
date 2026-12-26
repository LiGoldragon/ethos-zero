//! The module `ordinary`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct BeginCustom(pub super::listener::Options);
protos::wrapped!(BeginCustom);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Beginning {
    JobId(super::listener::JobId),
    Unchanged,
}
protos::variants!(Beginning { Unchanged } { JobId });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Begun(pub Beginning);
protos::wrapped!(Begun);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Cancelled(pub super::listener::JobId);
protos::wrapped!(Cancelled);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct CustomBegun(pub Beginning);
protos::wrapped!(CustomBegun);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Ended(pub Ending);
protos::wrapped!(Ended);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Ending {
    JobId(super::listener::JobId),
    Unchanged,
}
protos::variants!(Ending { Unchanged } { JobId });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Forgotten(pub super::listener::JobId);
protos::wrapped!(Forgotten);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Handed {
    pub text: super::listener::Text,
    pub handing: super::listener::Handing,
}
protos::sculpted!(Handed { text handing } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HistoryListed(pub Vec<super::listener::Past>);
protos::held!(HistoryListed Vec<super::listener::Past>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Input {
    Begin,
    BeginCustom(BeginCustom),
    End,
    Cancel,
    Recall,
    RecallJob(RecallJob),
    Retranscribe(Retranscribe),
    Jobs,
    History,
    Subscribe,
    Levels,
}
protos::variants!(Input { Begin End Cancel Recall Jobs History Subscribe Levels } { BeginCustom RecallJob Retranscribe });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum JobChange {
    JobState(super::listener::JobState),
    Forgotten(Forgotten),
}
protos::variants!(JobChange {} { JobState Forgotten });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct JobRecalled(pub Handed);
protos::wrapped!(JobRecalled);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct JobsListed(pub Vec<super::listener::JobState>);
protos::held!(JobsListed Vec<super::listener::JobState>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Level(pub i64);
protos::wrapped!(Level);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct NoAudio(pub super::listener::JobId);
protos::wrapped!(NoAudio);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct NoSuchJob(pub super::listener::JobId);
protos::wrapped!(NoSuchJob);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Output {
    Begun(Begun),
    CustomBegun(CustomBegun),
    Ended(Ended),
    Cancelled(Cancelled),
    Recalled(Recalled),
    JobRecalled(JobRecalled),
    Retranscribed(Retranscribed),
    JobsListed(JobsListed),
    HistoryListed(HistoryListed),
    Subscribed(Subscribed),
    Level(Level),
    JobChange(JobChange),
    Refused(Refused),
}
protos::variants!(Output {} { Begun CustomBegun Ended Cancelled Recalled JobRecalled Retranscribed JobsListed HistoryListed Subscribed Level JobChange Refused });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RecallJob(pub super::listener::JobId);
protos::wrapped!(RecallJob);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Recalled(pub Handed);
protos::wrapped!(Recalled);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Refused {
    NothingRecording,
    NothingKept,
    NoBackend,
    UnknownBackend(super::listener::UnknownBackend),
    NoSuchJob(NoSuchJob),
    NoAudio(NoAudio),
    JobState(super::listener::JobState),
    NoMicrophone,
    StartDeadline(super::listener::StartDeadline),
    Unwritable,
}
protos::variants!(Refused { NothingRecording NothingKept NoBackend NoMicrophone Unwritable } { UnknownBackend NoSuchJob NoAudio JobState StartDeadline });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Retranscribe(pub super::listener::JobId);
protos::wrapped!(Retranscribe);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Retranscribed(pub Retranscription);
protos::wrapped!(Retranscribed);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Retranscription {
    Handed(Handed),
    Untranscribed(Untranscribed),
}
protos::variants!(Retranscription {} { Handed Untranscribed });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Subscribed(pub Vec<super::listener::JobState>);
protos::held!(Subscribed Vec<super::listener::JobState>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Untranscribed(pub Vec<super::listener::Try>);
protos::held!(Untranscribed Vec<super::listener::Try>);
