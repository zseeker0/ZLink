# ZLink architecture

## Goals
Provide a responsive, secure control channel from an Android phone to a desktop computer. Linux is the first supported host; Windows and macOS are planned.

## Components

### Android
- Kotlin and Jetpack Compose.
- Features: pairing, touchpad, keyboard, media, presentation, settings.
- Shared connection layer owns discovery, pairing, transport, reconnect, and heartbeat.
- Bluetooth HID is an optional separate mode, not a substitute for Wi-Fi features.

### Desktop
- Rust owns networking, protocol validation, pairing, permissions, and platform input adapters.
- UI shell may use Tauri.
- Platform-specific adapters isolate OS input and media APIs.

### Transport
- WebSocket over TLS on the LAN.
- mDNS/DNS-SD discovery; QR code or short-lived pairing code as fallback.
- Desktop approval establishes a device identity and session credential.
- Bluetooth Classic HID may provide basic keyboard/mouse control on compatible devices.

## Platform input
- **Linux/X11:** X11-specific adapter.
- **Linux/Wayland:** use supported RemoteDesktop portal/input facilities. Support varies by compositor; universal injection is not guaranteed.
- **Windows:** planned adapter using supported Windows input APIs.
- **macOS:** planned CoreGraphics adapter with required Accessibility permission.

## Message flow
1. Desktop companion starts LAN-only.
2. Phone discovers the companion or scans its QR code.
3. User approves pairing on the desktop.
4. Both sides establish an authenticated encrypted session.
5. Phone sends versioned control events.
6. Desktop validates authorization, schema, sequence, and rate limits before dispatch.
7. Disconnect triggers release of all held keys and buttons.

## Reliability
- Heartbeat and connection timeout.
- Sequence numbers for ordered control events.
- Bounded message sizes and rate limits.
- Reconnect must not replay stale key-down events.
- On disconnect, timeout, app suspension, or protocol error, release held input state.
