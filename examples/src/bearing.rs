//! What a generated trait does is written here, by hand.

use crate::clock::{Elapsing, Milliseconds, Timer};
use crate::sink::{Fillable, Sink, SinkError, Summarizable};

impl Elapsing for Timer {
    fn remaining(&self) -> Milliseconds {
        self.milliseconds.clone()
    }

    fn spend(&mut self, milliseconds: Milliseconds) -> bool {
        self.milliseconds.0 -= milliseconds.0;
        self.milliseconds.0 > 0
    }

    fn follow(&mut self, elapsing: impl Elapsing) {
        self.milliseconds = elapsing.remaining();
    }

    fn started(timer: Timer) -> Self {
        timer
    }
}

impl Summarizable for String {
    fn summarize(&self) -> String {
        self.clone()
    }
}

impl Summarizable for Sink {
    fn summarize(&self) -> String {
        format!("{}: {}", self.label.0, self.held.0.len())
    }
}

impl Fillable for Sink {
    type Item = String;
    const CAPACITY: i64 = 2;

    fn push(&mut self, summarizable: impl Summarizable) -> Result<i64, SinkError> {
        let held = self.held.0.len() as i64;
        if held == Self::CAPACITY {
            return Err(SinkError::Full);
        }
        self.held.0.push(summarizable.summarize());
        Ok(held + 1)
    }

    fn take(&mut self, item: String) {
        self.held.0.push(item);
    }

    fn drain(&mut self) -> Vec<String> {
        std::mem::take(&mut self.held.0)
    }

    fn create() -> Self {
        Self {
            label: crate::sink::Label("sink".to_owned()),
            held: crate::sink::Held(Vec::new()),
        }
    }
}
