---
type: report
name: night-w-ethos-used
version: 0.1.0
status: whole
description: "The contracts of maker and of the Listener, in the new Ethos beside the old."
---

# The new Ethos, used

Each new block below is read by the new Ethos out of this very page: a block that is called `maker.Signal` is that file. All of them were taken as written, their Rust compiles, and what is said to each program was read and written in Datom. Field by field they say what the old ones say, but for what is named below. Nothing runs on them.

## Where his concepts are

| | see |
|---|---|
| a module is several files, and each sees the names of the others | maker: its signal, its emission and what it holds |
| only root types at the root, the others where they are used | maker, what it is asked: it needs no types apart |
| all the types of a module at once: `listener.All` | the settings of the Listener: 23 names in the old |
| optional fields end a struct, and are left out | `Programs` of maker's translator, `Options` of the Listener |
| a block for each part of the types, a line of text above it | the types of the Listener |

Names to read, comments left out: maker 71, now 58; the Listener 477, now 356.

## What is said to maker's translator

| | the old | the new |
|---|---|---|
| no generator is set | `{ None }` | `{}` |
| one is set | `{ Some.{ ethos [] } }` | `{ { ethos [] } }` |

## For his word

1. **Does a variant that carries something make a type?** Here it does: `Made.CodeDirectory.String` makes `Made`, which holds a `CodeDirectory`. In the old it made none. maker has 20 types in Rust, now 27; the Listener 99, now 124, and nearly all of the new ones are of that kind.
2. **A type used in two places: where does it stand?** In maker it stands at its first use, and `DesignDirectory` has to be looked for; in the Listener it stands at the root.
3. **An input called by the name of a type carries that type.** So the Listener's question `Configuration`, which carries nothing, had to become `Read`.
4. **There is no `Stream`.** `Subscribed` answers what there is, and each change after it is an output of its own. That the one follows the other only a comment says.
5. **How is an import written?** Here it is `listener.All` and `nexus.[ Unobserved ]`; he has not said. And no module can import the `Input` of two others, for the one name would stand twice: a Nexus with settings of its own needs both.
6. **What is empty has to be written.** maker's emission has a `⦃ ⦄` at both ends: it imports nothing, and has no type apart.

3 and 4 change what the Listener is asked and answers; they are mine. So is `Argument` for the old `Word`, which is now a type that every module has. The Listener's `Streaming` is gone: the name of its variant says it.

# maker

## What it is asked and answers

The old:

```ethos
Signal
[ :nexus:[ Unobserved ] ]
[ Make.{ NexusName DesignDirectory } ]
[ Made.CodeDirectory
  Unmade
  Unobserved ]
[ NexusName.String
  DesignDirectory.String
  CodeDirectory.String
  Unmade.[ DesignNotFound DesignRefused ] ]
```

The new:

```maker.Signal
⦃ nexus.[ Unobserved ] ⦄

[ Make.{ NexusName.String DesignDirectory.String } ]

[ Made.CodeDirectory.String
  Unmade.[ DesignNotFound DesignRefused ]
  Unobserved ]

⦃ ⦄
```

## What it emits

The old:

```ethos
Emission
[ maker:[ DesignDirectory CodeDirectory Unmade ] ]
[ Generate.DesignDirectory ]
[ Generation.[ CodeDirectory Unmade ] ]
[]
```

The new imports nothing: it is a file of the same module.

```maker.Emission
⦃ ⦄

[ Generate.DesignDirectory ]

[ Generation.[ CodeDirectory Unmade ] ]

⦃ ⦄
```

## What it holds

The old:

```ethos
Matrix
[ maker:[ NexusName DesignDirectory CodeDirectory ]
  meta:[ MakingsKept ] ]
[ Maker ]
[]
[]
[ Maker.{ MakingsKept ⟦Making⟧ }
  Making.{ NexusName DesignDirectory CodeDirectory } ]
```

The new: the one type at the root is what is held.

```maker.Matrix
⦃ maker_meta.[ MakingsKept ] ⦄

⦃ Maker.{
    MakingsKept
    Makings.⟦Making.{ NexusName DesignDirectory CodeDirectory }⟧ } ⦄
```

## Its settings

The old:

```ethos
Signal
[]
[ Configure.MakingsKept ]
[ Configured
  Unkept ]            ; the number, or the Matrix, could not be written
[ MakingsKept.Integer ]
```

The new:

```maker_meta.Signal
⦃ ⦄

[ Configure.MakingsKept.Integer ]

[ Configured
  Unkept ]            ; the number, or the Matrix, could not be written

⦃ ⦄
```

## Its translator

The old:

```ethos
; The translator's own: what its tuning socket sets, and its call to the generator.
Library
[ maker:[ CodeDirectory ]
  :translator_contract:[ Program ProcessCallable ProcessCallEnd StandardOutput ] ]
[ Programs.{ Generator.Option<Program> }
  GeneratorCall.{ ⟦DesignFile.String⟧ CodeDirectory }
  GeneratorCallEnd.[
    Untuned                      ; no generator is set
    Generated                    ; 0
    Rejected.StandardOutput      ; 1, and it says so, and why
    Unread.ProcessCallEnd ] ]    ; any other
[]
[ GeneratorCall.[ ProcessCallable ] ]
```

The new, three files of one module:

```maker_translator.Imports
maker.[ CodeDirectory ]
translator.[ Program ProcessCallable ProcessCallEnd StandardOutput ]
```

```maker_translator.Types
; What its tuning socket sets.
Programs.{ Option<Generator.Program> }

; Its call to the generator.
GeneratorCall.{
  DesignFiles.⟦DesignFile.String⟧
  CodeDirectory }

GeneratorCallEnd.[
  Untuned                      ; no generator is set
  Generated                    ; 0
  Rejected.StandardOutput      ; 1, and it says so, and why
  Unread.ProcessCallEnd ]      ; any other
```

```maker_translator.Implementations
GeneratorCall.[ ProcessCallable ]
```

# The Listener

## What it is asked and answers

The old:

```ethos
Signal
[ :listener_library:JobId :listener_library:Text :listener_library:Options
  :listener_library:JobState :listener_library:Past :listener_library:UnknownBackend
  :listener_library:Level :listener_library:Handing :listener_library:Try
  :listener_library:StartDeadline ]
[ Begin BeginCustom.Options End Cancel Recall RecallJob.JobId Retranscribe.JobId
  Jobs History Subscribe Levels ]
[ Begun.Beginning CustomBegun.Beginning Ended.Ending Cancelled.JobId Recalled.Handed
  JobRecalled.Handed Retranscribed.Retranscription JobsListed.⟦JobState⟧
  HistoryListed.⟦Past⟧ Subscribed.Stream<⟦JobState⟧ JobChange> Level.Stream<Level Level>
  Refused.[ NothingRecording NothingKept NoBackend UnknownBackend NoSuchJob NoAudio JobState NoMicrophone StartDeadline Unwritable ] ]
[ JobChange.[ JobState Forgotten.JobId ]
  Beginning.[ JobId Unchanged ] Ending.[ JobId Unchanged ]
  NoSuchJob.JobId NoAudio.JobId
  Handed.{ Text Handing } Retranscription.[ Handed Untranscribed.⟦Try⟧ ] ]
```

The new:

```ordinary.Signal
⦃ listener.All ⦄

[ Begin BeginCustom.Options End Cancel
  Recall RecallJob.JobId Retranscribe.JobId
  Jobs History Subscribe Levels ]

[ Begun.Beginning CustomBegun.Beginning Ended.Ending.[ JobId Unchanged ] Cancelled.JobId
  Recalled.Handed JobRecalled.Handed
  Retranscribed.Retranscription.[ Handed Untranscribed.⟦Try⟧ ]
  JobsListed.⟦JobState⟧ HistoryListed.⟦Past⟧
  Subscribed.⟦JobState⟧                          ; then each JobChange, as it comes
  Level.Integer                                  ; one after another
  JobChange.[ JobState Forgotten.JobId ]
  Refused.[
    NothingRecording NothingKept NoBackend UnknownBackend NoSuchJob.JobId NoAudio.JobId
    JobState NoMicrophone StartDeadline Unwritable ] ]

⦃ Beginning.[ JobId Unchanged ]

  Handed.{ Text Handing } ⦄
```

## Its settings

The old:

```ethos
Signal
[ :listener_library:Backend :listener_library:BackendName :listener_library:UnknownBackend :listener_library:Delivery
  :listener_library:Sequence :listener_library:Term
  :listener_library:Kilobits :listener_library:Source :listener_library:HistoryLength :listener_library:PublicationCapacity
  :listener_library:ConfigurationValue.Configuration
  :listener_library:RecordingSettings :listener_library:JobId :listener_library:Moment :listener_library:Text
  :listener_library:Seconds :listener_library:Stall :listener_library:StartDeadline :listener_library:DesktopDeadline
  :listener_library:[ RetranscriptionDelivery AudioKept TextKept AudioDirectory ] ]
[ Configure.Set Configuration Remember.{ Moment Text } Subscribe ]
[ Configured.Set Configuration.ConfigurationValue Remembered.JobId Subscribed.Stream<ConfigurationValue Set>
  Refused.[ UnknownBackend InvalidValue Unwritable ] ]
[ Set.[ Backend RemoveBackend.BackendName Order.⟦BackendName⟧ Delivery
    RetranscriptionDelivery Sequence
    AudioKept TextKept Term RemoveTerm.Term Kilobits Source
    HistoryLength AudioDirectory Stall StartDeadline DesktopDeadline PublicationCapacity
    RecordingSettings ] ]
```

The new:

```listener_meta.Signal
⦃ listener.All ⦄

[ Configure.Set Read Remember.{ Moment Text } Subscribe ]

[ Configured.Set Configuration Remembered.JobId
  Subscribed.Configuration                       ; then each Changed, as it comes
  Changed.Set
  Refused.[ UnknownBackend InvalidValue Unwritable ] ]

⦃ Set.[
    Backend RemoveBackend.BackendName Order Delivery RetranscriptionDelivery Sequence
    AudioKept TextKept Term RemoveTerm.Term Kilobits Source HistoryLength AudioDirectory
    Stall StartDeadline DesktopDeadline PublicationCapacity RecordingSettings ] ⦄
```

## Its types

The old:

```ethos
Library
[ :nexus:Unobserved
  :translator_contract:[ ExitCode StandardError Unstarted Stopped ProcessSignal ] ]
[ JobId.String Text.String Moment.Integer BackendName.String ModelName.String
  Milliseconds.Integer Stall.Seconds StartDeadline.Seconds DesktopDeadline.Seconds
  ServiceAddress.String SecretEntry.String Language.String Instruction.String
  Term.String Detail.String SourceName.String
  Seconds.Integer Days.Integer Kilobits.Integer HistoryLength.Integer
  PublicationCapacity.Integer
  UnknownBackend.BackendName
  Directory.String AudioLocation.{ Directory JobId }
  Streaming.{ SampleRate Chunk.Milliseconds Shortest.Milliseconds }
  FailedTool.{ ExitCode StandardError }
  KeyUnsupplied.[ Untuned Unstarted Stopped NoKey FailedTool ProcessSignal ]
  Failure.[
    KeyUnsupplied AudioUnreadable StreamStalled DeadlineReached AddressRefused
    Network.Detail Service.Detail ServiceClosed.Detail ResponseMalformed NothingHeard
    RuntimeUnbuilt.Detail ]
  AudioServerAddress.String PulseApplicationName.String SampleRate.Integer
  CaptureFragmentBytes.Integer CaptureBufferBytes.Integer PendingPcmFrames.Integer
  EncodingComplexity.Integer ExpectedPacketLoss.Integer PagePackets.Integer
  PulseServer.[ Default AudioServerAddress ]
  Channels.[ Mono Stereo ]
  OpusFrameDuration.[ TwoAndHalfMilliseconds FiveMilliseconds TenMilliseconds
    TwentyMilliseconds FortyMilliseconds SixtyMilliseconds ]
  OpusApplication.[ Voice Audio RestrictedLowDelay ]
  BitrateControl.[ Constant Variable ConstrainedVariable ]
  AudioSignal.[ Automatic Voice Music ]
  AudioBandwidth.[ Automatic Narrowband Mediumband Wideband Superwideband Fullband ]
  DiscontinuousTransmission.[ Enabled Disabled ]
  ForwardErrorCorrection.[ Enabled Disabled ]
  AudioDurability.[ SyncEachPage SyncAtStop ]
  GapHandling.[ Silence Interrupt ]
  RecordingSettings.{ PulseServer PulseApplicationName SampleRate Channels
    CaptureFragmentBytes CaptureBufferBytes PendingPcmFrames OpusFrameDuration
    OpusApplication BitrateControl EncodingComplexity AudioSignal AudioBandwidth
    DiscontinuousTransmission ForwardErrorCorrection ExpectedPacketLoss PagePackets
    AudioDurability GapHandling LevelInterval.Milliseconds }
  Level.Integer
  Protocol.[ OpenAiTranscription OpenAiRealtimeTranscription.Streaming ]
  Backend.{ BackendName Protocol ServiceAddress ModelName SecretEntry Language Instruction Timeout.Seconds }
  Delivery.[ Pasted Copied Kept ]
  Options.{ Option<Delivery> Option<⟦BackendName⟧> }
  Sequence.[ AsRecorded AsReady ] Retention.[ Forever Days ]
  Source.[ Default SourceName ]
  Failing.[ Failure Unobserved ] Try.{ BackendName Failing }
  Transcript.{ BackendName Text }
  State.[ Recording Transcribing Waiting Delivered Failed Cancelled ]
  JobState.{ JobId State } Ready.{ JobId Text Delivery } Past.{ JobId Moment Text }
  Hearing.[ Transcript Exhausted.⟦Try⟧ ]
  ; how the call to each program can end
  PasteExit.[ Delivered WrongArguments NoFocusedWindow FocusUnknown FocusMoved FailedTool ]
  PasteCallEnd.[ Untuned Unstarted Stopped TextNotTakenWhole PasteExit ProcessSignal ]
  CopyExit.[ Copied FailedTool ]
  CopyCallEnd.[ Untuned Unstarted Stopped TextNotTakenWhole CopyExit ProcessSignal ]
  NotPasted.[ PasteCallEnd Unobserved ] NotCopied.[ CopyCallEnd Unobserved ]
  Handing.[ Pasted Copied Kept NotPasted NotCopied ]
  Configuration.{ ⟦Backend⟧ Order.⟦BackendName⟧ Delivery
    RetranscriptionDelivery.Delivery Sequence
    AudioKept.Retention TextKept.Retention ⟦Term⟧ Kilobits Source HistoryLength
    AudioDirectory.Directory Stall
    StartDeadline DesktopDeadline PublicationCapacity RecordingSettings } ]
[]
[]
```

The new. A type used in more than one place stands at the root, the others where they are used.

```listener.Imports
nexus.[ Unobserved ]
translator.[ ExitCode StandardError Unstarted Stopped ProcessSignal ]
```

```listener.Types
JobId.String

Text.String

Moment.Integer

Milliseconds.Integer

Seconds.Integer

SampleRate.Integer

Directory.String

Detail.String

BackendName.String

UnknownBackend.BackendName

Delivery.[ Pasted Copied Kept ]

Retention.[ Forever Days.Integer ]
```

A job, and what becomes of it:

```listener.Types
Options.{ Option<Delivery> Option<⟦BackendName⟧> }

AudioLocation.{ Directory JobId }

JobState.{
  JobId
  State.[ Recording Transcribing Waiting Delivered Failed Cancelled ] }

Ready.{ JobId Text Delivery }

Past.{ JobId Moment Text }

Hearing.[
  Transcript.{ BackendName Text }
  Exhausted.⟦Try⟧ ]

Try.{
  BackendName
  Failing.[
    Failure.[
      KeyUnsupplied.[ Untuned Unstarted Stopped NoKey FailedTool ProcessSignal ]
      AudioUnreadable StreamStalled DeadlineReached AddressRefused
      Network.Detail Service.Detail ServiceClosed.Detail
      ResponseMalformed NothingHeard RuntimeUnbuilt.Detail ]
    Unobserved ] }

FailedTool.{ ExitCode StandardError }

Handing.[
  Pasted
  Copied
  Kept
  NotPasted.[
    PasteCallEnd.[
      Untuned Unstarted Stopped TextNotTakenWhole
      PasteExit.[ Delivered WrongArguments NoFocusedWindow FocusUnknown FocusMoved FailedTool ]
      ProcessSignal ]
    Unobserved ]
  NotCopied.[
    CopyCallEnd.[
      Untuned Unstarted Stopped TextNotTakenWhole
      CopyExit.[ Copied FailedTool ]
      ProcessSignal ]
    Unobserved ] ]
```

What it is set to:

```listener.Types
Configuration.{
  ⟦Backend⟧
  Order.⟦BackendName⟧
  Delivery
  RetranscriptionDelivery.Delivery
  Sequence.[ AsRecorded AsReady ]
  AudioKept.Retention
  TextKept.Retention
  ⟦Term.String⟧
  Kilobits.Integer
  Source.[ Default SourceName.String ]
  HistoryLength.Integer
  AudioDirectory.Directory
  Stall.Seconds
  StartDeadline.Seconds
  DesktopDeadline.Seconds
  PublicationCapacity.Integer
  RecordingSettings }

Backend.{
  BackendName
  Protocol.[
    OpenAiTranscription
    OpenAiRealtimeTranscription.{ SampleRate Chunk.Milliseconds Shortest.Milliseconds } ]
  ServiceAddress.String
  ModelName.String
  SecretEntry.String
  Language.String
  Instruction.String
  Timeout.Seconds }

RecordingSettings.{
  PulseServer.[ Default AudioServerAddress.String ]
  PulseApplicationName.String
  SampleRate
  Channels.[ Mono Stereo ]
  CaptureFragmentBytes.Integer
  CaptureBufferBytes.Integer
  PendingPcmFrames.Integer
  OpusFrameDuration.[
    TwoAndHalfMilliseconds FiveMilliseconds TenMilliseconds
    TwentyMilliseconds FortyMilliseconds SixtyMilliseconds ]
  OpusApplication.[ Voice Audio RestrictedLowDelay ]
  BitrateControl.[ Constant Variable ConstrainedVariable ]
  EncodingComplexity.Integer
  AudioSignal.[ Automatic Voice Music ]
  AudioBandwidth.[ Automatic Narrowband Mediumband Wideband Superwideband Fullband ]
  DiscontinuousTransmission.[ Enabled Disabled ]
  ForwardErrorCorrection.[ Enabled Disabled ]
  ExpectedPacketLoss.Integer
  PagePackets.Integer
  AudioDurability.[ SyncEachPage SyncAtStop ]
  GapHandling.[ Silence Interrupt ]
  LevelInterval.Milliseconds }
```

# Where it is

`LiGoldragon/ethos-zero`, branch `night/ethos-used`, in `contracts/`: this page, the Rust that comes of it, and what was said to the programs, `tests/values.rs`. `./regenerate.sh` generates it again, `./try.sh cargo test` tries it, both on Prometheus. `nexus` and `translator`, on which both programs stand, are there in files, in `shared/`.

The old is that of the night: maker of `night/translator-chosen`, 1bfe083; the Listener's three contracts of `night/l1-…`, cb0c7b0, 2ca9d50 and bc0fb06.

One thing keeps the new from being put in the place of the old: each type it makes can always read text, and a Nexus is to hold none. In the old that is a choice of who builds it.
