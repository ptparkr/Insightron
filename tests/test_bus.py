import pytest
from insightron.core.bus import MessageBus, EventType, Event


@pytest.mark.unit
def test_message_bus_pub_sub():
    bus = MessageBus()
    received = []

    def handler(event: Event):
        received.append(event)

    unsub = bus.subscribe(handler, EventType.CONFIG_RELOADED)
    bus.publish(Event(type=EventType.CONFIG_RELOADED, data={"status": "ok"}))

    assert len(received) == 1
    assert received[0].data["status"] == "ok"

    unsub()
    bus.publish(Event(type=EventType.CONFIG_RELOADED, data={"status": "second"}))
    assert len(received) == 1  # Unsubscribed, so not received
