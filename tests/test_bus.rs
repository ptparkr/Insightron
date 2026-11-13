use insightron::bus::{Event, EventType, MessageBus};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn test_message_bus_subscription() {
    let bus = MessageBus::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    bus.subscribe(EventType::TranscriptionCompleted, move |_evt| {
        c.fetch_add(1, Ordering::SeqCst);
    });

    let evt = Event::new(EventType::TranscriptionCompleted, Some("test"))
        .with_data("filename", "sample.wav");
    bus.publish(&evt);

    // Unrelated event should not increment
    let un_evt = Event::new(EventType::Error, Some("test"));
    bus.publish(&un_evt);

    assert_eq!(counter.load(Ordering::SeqCst), 1);
}

#[test]
fn test_message_bus_subscribe_all() {
    let bus = MessageBus::new();
    let counter = Arc::new(AtomicUsize::new(0));
    let c = counter.clone();

    bus.subscribe_all(move |_evt| {
        c.fetch_add(1, Ordering::SeqCst);
    });

    bus.publish(&Event::new(EventType::TranscriptionStarted, None));
    bus.publish(&Event::new(EventType::TranscriptionCompleted, None));
    bus.publish(&Event::new(EventType::BatchCompleted, None));

    assert_eq!(counter.load(Ordering::SeqCst), 3);
}
