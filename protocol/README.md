# Protocol v1

Every message is a JSON object matching `schema.json`.

Example:

```json
{
  "protocol": 1,
  "session_id": "0123456789abcdef",
  "sequence": 42,
  "type": "mouse.move",
  "payload": { "dx": 4.5, "dy": -2.0 }
}
```

The envelope is not authorization. Messages are accepted only after authenticated pairing and desktop authorization. Event payload schemas, limits, and semantics must be specified before an event is implemented. Unknown event types are rejected.
