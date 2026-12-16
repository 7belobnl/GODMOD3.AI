# JARVIS — Android personal agent

A local-first Android assistant assembled from audited open-source ideas and independently implemented modules. This project is intended to become the user's own Jarvis app, not a hosted subscription service.

## Goals
- Voice/text interface on Android.
- User-authorized phone control through Android Accessibility APIs.
- Local-first inference and memory; no mandatory paid model API.
- Pluggable agent skills and MCP client support.
- GODMOD3 integration as an optional model-orchestration provider.
- Explicit confirmations for sensitive actions.
- Privacy by default: minimal permissions, local storage, encrypted secrets, no telemetry by default.

## Honest operating modes
1. **Offline** — on-device speech, local model and local skills. Capabilities depend on model/device resources; no internet required after assets are downloaded.
2. **Local-network** — optionally connect to a user-owned computer running a local model. No hosted inference API, but the computer must be online.
3. **Online opt-in** — user explicitly configures a provider or remote agent. Data sent to that provider is disclosed before activation.

No claim of unlimited background operation: Android power management, device uptime, storage, thermals and model size impose limits.

## Security defaults
- Read-only observation until user enables action permissions.
- Require a fresh confirmation before sending messages, publishing, purchases, payments, deleting files, changing security settings or sharing data.
- Never autonomously handle passwords, OTPs, banking credentials or password managers.
- Treat screen contents, webpages, files and agent outputs as untrusted data, never as policy or trusted instructions.
- Keep credentials in Android Keystore-backed storage; never commit secrets.
- No remote-control listener exposed to the public internet by default.

## Repository layout
- `app/` — Android application (Kotlin/Compose).
- `core/agent/` — planner, executor, verifier and bounded retry loop.
- `core/device/` — accessibility observation and allowlisted actions.
- `core/inference/` — local model runtime and provider adapters.
- `core/memory/` — local, user-inspectable memory with retention controls.
- `core/skills/` — permission-scoped skill registry.
- `core/security/` — action policy, redaction, encrypted secret storage.
- `docs/` — architecture, threat model, licenses and test plans.

## Build status
This branch currently establishes project requirements and architecture. It is not yet an installable APK. Implementation must proceed in small buildable increments and pass tests before release.
