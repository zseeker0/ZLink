# ZLink

**Turn your Android phone into a secure controller for your computer.**

ZLink is a cross-platform phone-to-desktop remote-control project. Linux is the first target; Windows and macOS follow.

## Planned capabilities

- Touchpad with pointer movement, tap, drag, and scroll
- Phone keyboard for desktop text input and shortcuts
- Media controls and volume
- Presentation controls
- Wi-Fi pairing and control through a desktop companion
- Optional Bluetooth HID mode where Android and host hardware support it

## Status

**Early development — foundation only.** This repository currently defines architecture, security principles, and a versioned protocol. It is not yet an installable or usable remote-control application. Platform input integration, Android UI, pairing, and end-to-end tests remain to be implemented.

## Architecture

- Android: Kotlin + Jetpack Compose
- Desktop: Rust core; Tauri UI shell planned
- Wi-Fi: authenticated WebSocket over TLS on the local network
- Discovery: mDNS/DNS-SD, with QR/PIN pairing fallback
- Protocol: versioned JSON envelope in `protocol/schema.json`

See [Architecture](docs/ARCHITECTURE.md), [Security](docs/SECURITY.md), and [Roadmap](docs/ROADMAP.md).

## Linux-first development

Linux input integration depends on the active display server. X11 and Wayland require different approaches. Wayland support must use supported RemoteDesktop portal/input facilities; universal global input injection cannot be assumed.

## Security

- Explicit approval on the computer before pairing
- LAN-only by default; no unauthenticated public control server
- Authenticated encrypted sessions
- Strict message validation and rate limiting
- Release held keys/buttons on disconnect
- No remote shell-command execution

## License

No license has been selected yet. Standard copyright applies until one is added.
