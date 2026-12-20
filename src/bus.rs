use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Core event types for the message bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventType {
    TranscriptionStarted,
    TranscriptionProgress,
    TranscriptionCompleted,
    TranscriptionFailed,
    BatchStarted,
    BatchProgress,
    BatchCompleted,
    ModelLoaded,
    ModelUnloaded,
    ConfigReloaded,
    Error,
}

/// Lightweight event container.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub event_type: EventType,
    pub source: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub data: HashMap<String, String>,
}

impl Event {
    pub fn new(event_type: EventType, source: Option<&str>) -> Self {
        Self {
            event_type,
            source: source.map(|s| s.to_string()),
            timestamp: Utc::now(),
            data: HashMap::new(),
        }
    }

    pub fn with_data(mut self, key: &str, value: &str) -> Self {
        self.data.insert(key.to_string(), value.to_string());
        self
    }
}

pub type EventHandler = Arc<dyn Fn(&Event) + Send + Sync + 'static>;

/// Thread-safe publish/subscribe message bus for inter-component communication.
#[derive(Clone)]
pub struct MessageBus {
    subscribers: Arc<Mutex<HashMap<EventType, Vec<EventHandler>>>>,
    global_subscribers: Arc<Mutex<Vec<EventHandler>>>,
}

impl MessageBus {
    pub fn new() -> Self {
        Self {
            subscribers: Arc::new(Mutex::new(HashMap::new())),
            global_subscribers: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Subscribe to a specific event type.
    pub fn subscribe<F>(&self, event_type: EventType, handler: F)
    where
        F: Fn(&Event) + Send + Sync + 'static,
    {
        let mut subs = self.subscribers.lock().unwrap();
        subs.entry(event_type).or_default().push(Arc::new(handler));
    }

    /// Subscribe to all events.
    pub fn subscribe_all<F>(&self, handler: F)
    where
        F: Fn(&Event) + Send + Sync + 'static,
    {
        let mut globals = self.global_subscribers.lock().unwrap();
        globals.push(Arc::new(handler));
    }

    /// Fire-and-forget event dispatch to all relevant subscribers.
    pub fn publish(&self, event: &Event) {
        // Collect handlers to call outside locks
        let mut handlers = Vec::new();

        if let Ok(globals) = self.global_subscribers.lock() {
            handlers.extend(globals.iter().cloned());
        }

        if let Ok(subs) = self.subscribers.lock() {
            if let Some(list) = subs.get(&event.event_type) {
                handlers.extend(list.iter().cloned());
            }
        }

        for handler in handlers {
            handler(event);
        }
    }
}

impl Default for MessageBus {
    fn default() -> Self {
        Self::new()
    }
}
