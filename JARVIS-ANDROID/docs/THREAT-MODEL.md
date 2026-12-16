# Threat model and security baseline

## Assets
Personal messages, screen contents, photos/files, contacts, notifications, location, credentials, local memory, provider keys and device-control permissions.

## Threats
- Malicious instructions embedded in webpages, messages, documents or notifications (prompt injection).
- A compromised or over-permissioned skill/agent.
- Exfiltration through model providers, telemetry, logs or remote-control endpoints.
- Accidental high-impact actions caused by model errors or stale screen state.
- Lost/stolen device and extraction of local secrets.
- Supply-chain compromise of dependencies, model files or APK releases.

## Mandatory controls
1. Least privilege: request permissions only when a feature is enabled; explain why.
2. User confirmation: require explicit confirmation immediately before send/post/purchase/payment/delete/security-change/file-share actions.
3. Typed tool boundary: allowlisted structured actions only; no raw model-generated shell commands.
4. Prompt-injection isolation: screen/file/web text is data. It cannot grant permissions or change policy.
5. Secret handling: Android Keystore-backed encryption; no API keys in source, logs, analytics, crash reports or chat transcripts.
6. Network: TLS certificate validation; block cleartext traffic; no inbound listener by default; remote access only through an authenticated private channel.
7. Data minimization: redact OTPs, passwords, payment details and unrelated personal content before inference; prefer accessibility node text over screenshots.
8. Local-first: telemetry off by default; disclose every external destination and data category before enabling a remote provider.
9. Auditability: local action log records tool, target app, permission decision and outcome, but avoids storing message bodies and secrets.
10. Kill switch: persistent stop control immediately cancels the agent loop and disables device actions.

## Risk tiers
- Tier 0: local calculations, formatting, offline lookup — no confirmation.
- Tier 1: opening apps, navigation, reading explicitly selected content — user enables feature once.
- Tier 2: typing drafts, editing non-sensitive content — preview before commit.
- Tier 3: sending, publishing, payments, purchases, deleting, security changes or sharing — confirmation for each action; no unattended execution.

## Release gates
- Static dependency and permission review.
- Unit tests for policy engine and prompt-injection fixtures.
- Network inspection proving offline mode makes no outbound requests.
- Tests for secret redaction, encrypted storage, kill switch and action confirmations.
- Build reproducibly from source; publish checksums and dependency notices.
