//! The module `translator`, generated from Ethos. Not written by hand.

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Argument(pub String);
protos::wrapped!(Argument);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Arguments(pub Vec<Argument>);
protos::held!(Arguments Vec<Argument>);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Ending {
    ExitCode(ExitCode),
    ProcessSignal(ProcessSignal),
}
protos::variants!(Ending {} { ExitCode ProcessSignal });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ExitCode(pub i64);
protos::wrapped!(ExitCode);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum InputTaken {
    Whole,
    Partly,
}
protos::variants!(InputTaken { Whole Partly } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Milliseconds(pub i64);
protos::wrapped!(Milliseconds);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Path(pub String);
protos::wrapped!(Path);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum ProcessCallEnd {
    Unstarted(Unstarted),
    Stopped(Stopped),
    ProcessReturn(ProcessReturn),
}
protos::variants!(ProcessCallEnd {} { Unstarted Stopped ProcessReturn });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ProcessReturn {
    pub ending: Ending,
    pub input_taken: InputTaken,
    pub standard_output: StandardOutput,
    pub standard_error: StandardError,
}
protos::sculpted!(ProcessReturn { ending input_taken standard_output standard_error } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum ProcessSignal {
    Hangup,
    Interrupt,
    Quit,
    Terminate,
    Kill,
    Abort,
    Trap,
    IllegalInstruction,
    ArithmeticFault,
    SegmentationFault,
    BusFault,
    StackFault,
    BadSystemCall,
    BrokenPipe,
    InputPossible,
    PowerFailure,
    Alarm,
    VirtualAlarm,
    ProfilingAlarm,
    ProcessorTimeExceeded,
    FileSizeExceeded,
    UserFirst,
    UserSecond,
    RealTimeSignal(RealTimeSignal),
}
protos::variants!(ProcessSignal { Hangup Interrupt Quit Terminate Kill Abort Trap IllegalInstruction ArithmeticFault SegmentationFault BusFault StackFault BadSystemCall BrokenPipe InputPossible PowerFailure Alarm VirtualAlarm ProfilingAlarm ProcessorTimeExceeded FileSizeExceeded UserFirst UserSecond } { RealTimeSignal });

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Program {
    pub path: Path,
    pub arguments: Arguments,
}
protos::sculpted!(Program { path arguments } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct RealTimeSignal(pub i64);
protos::wrapped!(RealTimeSignal);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct StandardError(pub String);
protos::wrapped!(StandardError);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct StandardOutput(pub String);
protos::wrapped!(StandardOutput);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Stopped {
    TimedOut,
    OutputTooLarge,
    Lost,
}
protos::variants!(Stopped { TimedOut OutputTooLarge Lost } {});

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Timeout(pub Milliseconds);
protos::wrapped!(Timeout);

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub enum Unstarted {
    NotFound,
    NotPermitted,
    NotRunnable,
    BeingWritten,
    Unreadable,
    ArgumentsTooLarge,
    OutOfMemory,
    TooManyProcesses,
    TooManyOpenFiles,
}
protos::variants!(Unstarted { NotFound NotPermitted NotRunnable BeingWritten Unreadable ArgumentsTooLarge OutOfMemory TooManyProcesses TooManyOpenFiles } {});

pub trait Emittable {
    type Outcome;
    fn emit(&self) -> Result<Self::Outcome, super::nexus::Unobserved>;
}

pub trait ProcessCallable {
    type End;
    fn run(&self) -> Self::End;
}
