use std::collections::HashMap;
use std::time::Duration;

#[derive(Default)]
pub struct Entry {
    pub total: Duration,
    pub count: u32,
    pub last: Duration,
    pub max: Duration,
}
pub type SpansType = HashMap<&'static str, Entry>;

pub struct RuntimeStorage {
    spans: SpansType,
}

impl RuntimeStorage {
    pub fn new() -> Self {
        Self { spans: HashMap::new() }
    }

    pub fn push(&mut self, name: &'static str, elapsed: Duration) {
        let entry = self.spans.entry(name).or_default();
        entry.total += elapsed;
        entry.count += 1;
        entry.last = elapsed;
        entry.max = entry.max.max(elapsed);
    }

    pub fn get_spans(&self) -> &SpansType {
        &self.spans
    }

    pub fn clear(&mut self) {
        self.spans.clear();
    }
}
