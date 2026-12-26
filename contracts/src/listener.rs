//! The module `listener`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum AudioBandwidth {
    Automatic,
    Narrowband,
    Mediumband,
    Wideband,
    Superwideband,
    Fullband,
}
protos::variants!(AudioBandwidth { Automatic Narrowband Mediumband Wideband Superwideband Fullband } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct AudioDirectory(pub Directory);
protos::wrapped!(AudioDirectory);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum AudioDurability {
    SyncEachPage,
    SyncAtStop,
}
protos::variants!(AudioDurability { SyncEachPage SyncAtStop } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct AudioKept(pub Retention);
protos::wrapped!(AudioKept);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct AudioLocation {
    pub directory: Directory,
    pub job_id: JobId,
}
protos::sculpted!(AudioLocation { directory job_id } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct AudioServerAddress(pub String);
protos::wrapped!(AudioServerAddress);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum AudioSignal {
    Automatic,
    Voice,
    Music,
}
protos::variants!(AudioSignal { Automatic Voice Music } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Backend {
    pub backend_name: BackendName,
    pub protocol: Protocol,
    pub service_address: ServiceAddress,
    pub model_name: ModelName,
    pub secret_entry: SecretEntry,
    pub language: Language,
    pub instruction: Instruction,
    pub timeout: Timeout,
}
protos::sculpted!(Backend { backend_name protocol service_address model_name secret_entry language instruction timeout } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct BackendName(pub String);
protos::wrapped!(BackendName);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum BitrateControl {
    Constant,
    Variable,
    ConstrainedVariable,
}
protos::variants!(BitrateControl { Constant Variable ConstrainedVariable } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct CaptureBufferBytes(pub i64);
protos::wrapped!(CaptureBufferBytes);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct CaptureFragmentBytes(pub i64);
protos::wrapped!(CaptureFragmentBytes);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Channels {
    Mono,
    Stereo,
}
protos::variants!(Channels { Mono Stereo } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Chunk(pub Milliseconds);
protos::wrapped!(Chunk);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Configuration {
    pub backend_vector: Vec<Backend>,
    pub order: Order,
    pub delivery: Delivery,
    pub retranscription_delivery: RetranscriptionDelivery,
    pub sequence: Sequence,
    pub audio_kept: AudioKept,
    pub text_kept: TextKept,
    pub term_vector: Vec<Term>,
    pub kilobits: Kilobits,
    pub source: Source,
    pub history_length: HistoryLength,
    pub audio_directory: AudioDirectory,
    pub stall: Stall,
    pub start_deadline: StartDeadline,
    pub desktop_deadline: DesktopDeadline,
    pub publication_capacity: PublicationCapacity,
    pub recording_settings: RecordingSettings,
}
protos::sculpted!(Configuration { backend_vector order delivery retranscription_delivery sequence audio_kept text_kept term_vector kilobits source history_length audio_directory stall start_deadline desktop_deadline publication_capacity recording_settings } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum CopyCallEnd {
    Untuned,
    Unstarted(super::translator::Unstarted),
    Stopped(super::translator::Stopped),
    TextNotTakenWhole,
    CopyExit(CopyExit),
    ProcessSignal(super::translator::ProcessSignal),
}
protos::variants!(CopyCallEnd { Untuned TextNotTakenWhole } { Unstarted Stopped CopyExit ProcessSignal });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum CopyExit {
    Copied,
    FailedTool(FailedTool),
}
protos::variants!(CopyExit { Copied } { FailedTool });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Days(pub i64);
protos::wrapped!(Days);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Delivery {
    Pasted,
    Copied,
    Kept,
}
protos::variants!(Delivery { Pasted Copied Kept } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct DesktopDeadline(pub Seconds);
protos::wrapped!(DesktopDeadline);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Detail(pub String);
protos::wrapped!(Detail);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Directory(pub String);
protos::wrapped!(Directory);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum DiscontinuousTransmission {
    Enabled,
    Disabled,
}
protos::variants!(DiscontinuousTransmission { Enabled Disabled } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct EncodingComplexity(pub i64);
protos::wrapped!(EncodingComplexity);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Exhausted(pub Vec<Try>);
protos::held!(Exhausted Vec<Try>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ExpectedPacketLoss(pub i64);
protos::wrapped!(ExpectedPacketLoss);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FailedTool {
    pub exit_code: super::translator::ExitCode,
    pub standard_error: super::translator::StandardError,
}
protos::sculpted!(FailedTool { exit_code standard_error } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Failing {
    Failure(Failure),
    Unobserved(super::nexus::Unobserved),
}
protos::variants!(Failing {} { Failure Unobserved });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Failure {
    KeyUnsupplied(KeyUnsupplied),
    AudioUnreadable,
    StreamStalled,
    DeadlineReached,
    AddressRefused,
    Network(Network),
    Service(Service),
    ServiceClosed(ServiceClosed),
    ResponseMalformed,
    NothingHeard,
    RuntimeUnbuilt(RuntimeUnbuilt),
}
protos::variants!(Failure { AudioUnreadable StreamStalled DeadlineReached AddressRefused ResponseMalformed NothingHeard } { KeyUnsupplied Network Service ServiceClosed RuntimeUnbuilt });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum ForwardErrorCorrection {
    Enabled,
    Disabled,
}
protos::variants!(ForwardErrorCorrection { Enabled Disabled } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum GapHandling {
    Silence,
    Interrupt,
}
protos::variants!(GapHandling { Silence Interrupt } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Handing {
    Pasted,
    Copied,
    Kept,
    NotPasted(NotPasted),
    NotCopied(NotCopied),
}
protos::variants!(Handing { Pasted Copied Kept } { NotPasted NotCopied });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Hearing {
    Transcript(Transcript),
    Exhausted(Exhausted),
}
protos::variants!(Hearing {} { Transcript Exhausted });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HistoryLength(pub i64);
protos::wrapped!(HistoryLength);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Instruction(pub String);
protos::wrapped!(Instruction);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct JobId(pub String);
protos::wrapped!(JobId);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct JobState {
    pub job_id: JobId,
    pub state: State,
}
protos::sculpted!(JobState { job_id state } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum KeyUnsupplied {
    Untuned,
    Unstarted(super::translator::Unstarted),
    Stopped(super::translator::Stopped),
    NoKey,
    FailedTool(FailedTool),
    ProcessSignal(super::translator::ProcessSignal),
}
protos::variants!(KeyUnsupplied { Untuned NoKey } { Unstarted Stopped FailedTool ProcessSignal });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Kilobits(pub i64);
protos::wrapped!(Kilobits);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Language(pub String);
protos::wrapped!(Language);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct LevelInterval(pub Milliseconds);
protos::wrapped!(LevelInterval);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Milliseconds(pub i64);
protos::wrapped!(Milliseconds);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ModelName(pub String);
protos::wrapped!(ModelName);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Moment(pub i64);
protos::wrapped!(Moment);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Network(pub Detail);
protos::wrapped!(Network);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum NotCopied {
    CopyCallEnd(CopyCallEnd),
    Unobserved(super::nexus::Unobserved),
}
protos::variants!(NotCopied {} { CopyCallEnd Unobserved });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum NotPasted {
    PasteCallEnd(PasteCallEnd),
    Unobserved(super::nexus::Unobserved),
}
protos::variants!(NotPasted {} { PasteCallEnd Unobserved });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct OpenAiRealtimeTranscription {
    pub sample_rate: SampleRate,
    pub chunk: Chunk,
    pub shortest: Shortest,
}
protos::sculpted!(OpenAiRealtimeTranscription { sample_rate chunk shortest } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Options {
    pub delivery_option: Option<Delivery>,
    pub backend_name_vector_option: Option<Vec<BackendName>>,
}
protos::sculpted!(Options {} { delivery_option backend_name_vector_option });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum OpusApplication {
    Voice,
    Audio,
    RestrictedLowDelay,
}
protos::variants!(OpusApplication { Voice Audio RestrictedLowDelay } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum OpusFrameDuration {
    TwoAndHalfMilliseconds,
    FiveMilliseconds,
    TenMilliseconds,
    TwentyMilliseconds,
    FortyMilliseconds,
    SixtyMilliseconds,
}
protos::variants!(OpusFrameDuration { TwoAndHalfMilliseconds FiveMilliseconds TenMilliseconds TwentyMilliseconds FortyMilliseconds SixtyMilliseconds } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Order(pub Vec<BackendName>);
protos::held!(Order Vec<BackendName>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct PagePackets(pub i64);
protos::wrapped!(PagePackets);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Past {
    pub job_id: JobId,
    pub moment: Moment,
    pub text: Text,
}
protos::sculpted!(Past { job_id moment text } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum PasteCallEnd {
    Untuned,
    Unstarted(super::translator::Unstarted),
    Stopped(super::translator::Stopped),
    TextNotTakenWhole,
    PasteExit(PasteExit),
    ProcessSignal(super::translator::ProcessSignal),
}
protos::variants!(PasteCallEnd { Untuned TextNotTakenWhole } { Unstarted Stopped PasteExit ProcessSignal });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum PasteExit {
    Delivered,
    WrongArguments,
    NoFocusedWindow,
    FocusUnknown,
    FocusMoved,
    FailedTool(FailedTool),
}
protos::variants!(PasteExit { Delivered WrongArguments NoFocusedWindow FocusUnknown FocusMoved } { FailedTool });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct PendingPcmFrames(pub i64);
protos::wrapped!(PendingPcmFrames);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Protocol {
    OpenAiTranscription,
    OpenAiRealtimeTranscription(OpenAiRealtimeTranscription),
}
protos::variants!(Protocol { OpenAiTranscription } { OpenAiRealtimeTranscription });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct PublicationCapacity(pub i64);
protos::wrapped!(PublicationCapacity);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct PulseApplicationName(pub String);
protos::wrapped!(PulseApplicationName);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum PulseServer {
    Default,
    AudioServerAddress(AudioServerAddress),
}
protos::variants!(PulseServer { Default } { AudioServerAddress });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Ready {
    pub job_id: JobId,
    pub text: Text,
    pub delivery: Delivery,
}
protos::sculpted!(Ready { job_id text delivery } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RecordingSettings {
    pub pulse_server: PulseServer,
    pub pulse_application_name: PulseApplicationName,
    pub sample_rate: SampleRate,
    pub channels: Channels,
    pub capture_fragment_bytes: CaptureFragmentBytes,
    pub capture_buffer_bytes: CaptureBufferBytes,
    pub pending_pcm_frames: PendingPcmFrames,
    pub opus_frame_duration: OpusFrameDuration,
    pub opus_application: OpusApplication,
    pub bitrate_control: BitrateControl,
    pub encoding_complexity: EncodingComplexity,
    pub audio_signal: AudioSignal,
    pub audio_bandwidth: AudioBandwidth,
    pub discontinuous_transmission: DiscontinuousTransmission,
    pub forward_error_correction: ForwardErrorCorrection,
    pub expected_packet_loss: ExpectedPacketLoss,
    pub page_packets: PagePackets,
    pub audio_durability: AudioDurability,
    pub gap_handling: GapHandling,
    pub level_interval: LevelInterval,
}
protos::sculpted!(RecordingSettings { pulse_server pulse_application_name sample_rate channels capture_fragment_bytes capture_buffer_bytes pending_pcm_frames opus_frame_duration opus_application bitrate_control encoding_complexity audio_signal audio_bandwidth discontinuous_transmission forward_error_correction expected_packet_loss page_packets audio_durability gap_handling level_interval } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Retention {
    Forever,
    Days(Days),
}
protos::variants!(Retention { Forever } { Days });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RetranscriptionDelivery(pub Delivery);
protos::wrapped!(RetranscriptionDelivery);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RuntimeUnbuilt(pub Detail);
protos::wrapped!(RuntimeUnbuilt);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SampleRate(pub i64);
protos::wrapped!(SampleRate);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Seconds(pub i64);
protos::wrapped!(Seconds);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SecretEntry(pub String);
protos::wrapped!(SecretEntry);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Sequence {
    AsRecorded,
    AsReady,
}
protos::variants!(Sequence { AsRecorded AsReady } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Service(pub Detail);
protos::wrapped!(Service);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ServiceAddress(pub String);
protos::wrapped!(ServiceAddress);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ServiceClosed(pub Detail);
protos::wrapped!(ServiceClosed);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Shortest(pub Milliseconds);
protos::wrapped!(Shortest);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Source {
    Default,
    SourceName(SourceName),
}
protos::variants!(Source { Default } { SourceName });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SourceName(pub String);
protos::wrapped!(SourceName);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Stall(pub Seconds);
protos::wrapped!(Stall);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct StartDeadline(pub Seconds);
protos::wrapped!(StartDeadline);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum State {
    Recording,
    Transcribing,
    Waiting,
    Delivered,
    Failed,
    Cancelled,
}
protos::variants!(State { Recording Transcribing Waiting Delivered Failed Cancelled } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Term(pub String);
protos::wrapped!(Term);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Text(pub String);
protos::wrapped!(Text);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct TextKept(pub Retention);
protos::wrapped!(TextKept);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Timeout(pub Seconds);
protos::wrapped!(Timeout);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Transcript {
    pub backend_name: BackendName,
    pub text: Text,
}
protos::sculpted!(Transcript { backend_name text } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Try {
    pub backend_name: BackendName,
    pub failing: Failing,
}
protos::sculpted!(Try { backend_name failing } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct UnknownBackend(pub BackendName);
protos::wrapped!(UnknownBackend);
