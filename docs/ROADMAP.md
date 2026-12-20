# Roadmap

## P0 — Foundation
- [x] Architecture and security baseline.
- [x] Initial versioned protocol envelope.
- [ ] Compilable Rust desktop workspace and CI.
- [ ] Android Kotlin/Compose project and CI.
- [ ] Protocol validation tests.

## P1 — Linux Wi-Fi MVP
- [ ] Desktop companion with explicit pairing approval.
- [ ] Secure LAN WebSocket transport.
- [ ] Phone discovery and pairing.
- [ ] Touchpad pointer movement, tap, click, and scroll.
- [ ] Connection-loss cleanup and held-input release.
- [ ] Validate on target Linux distribution and display server.

## P2 — Daily-use controls
- [ ] Keyboard text and shortcuts.
- [ ] Media playback and volume.
- [ ] Presentation navigation.
- [ ] Reconnect and device management.

## P3 — Bluetooth
- [ ] Evaluate Android Bluetooth HID support across target Android versions.
- [ ] Implement optional Bluetooth keyboard/mouse mode.
- [ ] Document host compatibility and pairing limitations.

## P4 — Other desktop platforms
- [ ] Windows input adapter and installer.
- [ ] macOS input adapter, permission flow, and signed app packaging.

A platform is not marked supported until build, automated tests, and a real-device end-to-end test pass.
