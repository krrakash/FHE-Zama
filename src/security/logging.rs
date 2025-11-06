use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityEvent {
    pub event_type: String,
    pub message: String,
    pub timestamp_ms: u128,
}

#[derive(Debug)]
pub struct SecurityLogger {
    events: Vec<SecurityEvent>,
    capacity: usize,
}

impl Default for SecurityLogger {
    fn default() -> Self {
        Self { events: Vec::new(), capacity: 10_000 }
    }
}

impl SecurityLogger {
    pub fn new() -> Self { Self::default() }

    pub fn with_capacity(capacity: usize) -> Self {
        let cap = if capacity == 0 { 1 } else { capacity.min(1_000_000) };
        Self { events: Vec::with_capacity(cap), capacity: cap }
    }

    pub fn log(&mut self, event_type: &str, message: &str) {
        self.push_event(SecurityEvent {
            event_type: event_type.to_string(),
            message: message.to_string(),
            timestamp_ms: now_ms(),
        });
    }

    pub fn log_with_ts(&mut self, event_type: &str, message: &str, timestamp_ms: u128) {
        self.push_event(SecurityEvent {
            event_type: event_type.to_string(),
            message: message.to_string(),
            timestamp_ms,
        });
    }

    pub fn all(&self) -> &[SecurityEvent] { &self.events }

    pub fn len(&self) -> usize { self.events.len() }

    pub fn is_empty(&self) -> bool { self.events.is_empty() }

    pub fn clear(&mut self) { self.events.clear() }

    pub fn drain(self) -> Vec<SecurityEvent> { self.events }

    fn push_event(&mut self, event: SecurityEvent) {
        if self.events.len() == self.capacity {
            let drop_count = self.capacity / 10 + 1; // drop ~10% oldest to make room
            self.events.drain(0..drop_count.min(self.events.len()));
        }
        self.events.push(event);
    }
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
}
