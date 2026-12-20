# Security baseline

ZLink controls a user's computer. Treat every network message as untrusted.

## Pairing and identity
- Pairing requires explicit local approval on the desktop.
- Pairing codes are short-lived, single-use, and rate-limited.
- Persist a distinct identity/credential for each paired phone.
- Provide a way to revoke a paired device.
- Never ship a shared default password or private key.

## Network
- Bind to loopback or the selected private LAN interface only; never bind publicly by default.
- Use TLS with authenticated peers after pairing.
- Being on the same Wi-Fi network is not authorization.
- Reject unexpected origins, protocol versions, oversized payloads, and malformed messages.
- Apply per-device and per-message rate limits.

## Input safety
- Allow only explicitly supported event types.
- Track held keys and buttons per session.
- Release all held input when a session ends or becomes unhealthy.
- Never execute shell commands or arbitrary scripts from control messages.
- Keep system-level actions disabled unless explicitly implemented, authorized, and confirmed.

## Privacy
- No cloud relay or telemetry is required for the initial design.
- Keep device names and pairing data local.
- Do not log typed text, key contents, or pairing secrets.
