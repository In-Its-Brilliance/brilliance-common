use std::collections::{HashMap, VecDeque};
use std::time::Duration;

#[derive(Default)]
pub struct Entry {
    pub total: Duration,
    pub count: u32,
    pub last: Duration,
    pub max: Duration,
}
pub type SpansType = HashMap<&'static str, Entry>;

#[derive(Default)]
struct Frame {
    spans: SpansType,
    total: Duration,
}

pub struct RuntimeStorage {
    current: Frame,
    frames: VecDeque<Frame>,
}

impl RuntimeStorage {
    pub fn new() -> Self {
        Self {
            current: Frame::default(),
            frames: VecDeque::new(),
        }
    }

    pub fn push(&mut self, name: &'static str, elapsed: Duration) {
        self.push_span(name, elapsed, !name.contains("::"));
    }

    pub fn push_span(&mut self, name: &'static str, elapsed: Duration, top_level: bool) {
        let entry = self.current.spans.entry(name).or_default();
        entry.total += elapsed;
        entry.count += 1;
        entry.last = elapsed;
        entry.max = entry.max.max(elapsed);

        if top_level {
            self.current.total += elapsed;
        }
    }

    pub fn finish_frame(&mut self, history_limit: usize) {
        assert!(history_limit > 0, "frame history limit must be positive");
        while self.frames.len() >= history_limit {
            self.frames.pop_front();
        }
        self.frames.push_back(std::mem::take(&mut self.current));
    }

    pub fn frame_summary(&self) -> (SpansType, Entry) {
        let mut spans = SpansType::new();
        let mut totals = Entry::default();
        for frame in &self.frames {
            for (&name, sample) in &frame.spans {
                let entry = spans.entry(name).or_default();
                entry.total += sample.total;
                entry.count += sample.count;
                entry.last = sample.last;
            }
            totals.total += frame.total;
            totals.count += 1;
            totals.last = frame.total;
        }

        if let Some(frame) = self.frames.iter().max_by_key(|frame| frame.total) {
            totals.max = frame.total;
            for (&name, sample) in &frame.spans {
                spans.get_mut(name).expect("Missing span from the slowest frame").max = sample.total;
            }
        }

        (spans, totals)
    }

    pub fn get_spans(&self) -> &SpansType {
        &self.current.spans
    }

    pub fn clear(&mut self) {
        self.current = Frame::default();
        self.frames.clear();
    }
}
