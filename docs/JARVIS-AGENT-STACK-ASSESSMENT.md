# OpenJarvis + Android Jarvis integration assessment

Research date: 2026-12-16

## User's target

Build a Jarvis-style assistant installed on Android that accepts natural-language/voice requests, uses specialized agents and skills, and can operate the phone with explicit permission. Prefer open-source, no recurring subscription, and local/private execution wherever feasible.

## Key distinction: two different "Jarvis" projects

### OpenJarvis — open-jarvis/OpenJarvis
Repository: https://github.com/open-jarvis/OpenJarvis
Observed GitHub stats during research: about 22.1k stars, 5.5k forks.
License: Apache-2.0.
Role: strongest candidate as the agent framework / orchestration and local-first AI research foundation.
README documents:
- shared primitives for on-device agents;
- efficiency evaluations (energy, FLOPs, latency, dollar cost, accuracy);
- learning loop from local trace data;
- skills catalog, skills import from Hermes Agent and OpenClaw;
- eight built-in agents: morning_digest, deep_research, monitor_operative, orchestrator, native_react, operative, native_openhands, simple;
- scheduled, continuous, and on-demand execution modes.
Important limitation: repository README does not document an Android app or Android AccessibilityService phone-control capability. Do not treat it as a ready-made Android phone controller. Use it as a possible brain/agent framework, subject to checking supported runtimes and mobile deployment constraints.

### Android Jarvis — judejulius/jarvis
Repository: https://github.com/judejulius/jarvis
Observed GitHub stats during research: about 41 stars, 84 forks.
License: GPL-3.0.
Role: Android voice + accessibility interface candidate.
README documents:
- Android voice assistant controlling apps through natural language;
- Android AccessibilityService for reading UI and performing actions;
- local/offline speech recognition option and cloud/local LLM options;
- app launch, taps, text entry, scroll, swipe and navigation;
- safety confirmation for high-impact actions.
Security/privacy review required: when using online models, app text and optionally screenshots may be sent to the configured model provider. Offline speech does not guarantee offline reasoning. GPL-3.0 obligations apply to distributed modified versions.

### Android JARVIS via Termux — suyogpawate-lab/jarvis
Repository: https://github.com/suyogpawate-lab/jarvis
Observed GitHub stats during research: 7 stars.
License: MIT.
Role: feature-rich Android/Termux automation candidate, not selected as the primary without deeper audit.
README documents:
- Android actions and Termux:API;
- shell commands, background jobs, persistent memory and RAG;
- multi-agent discussion and task planning;
- skills, web/deep research, WhatsApp/Gmail integrations;
- task event journal and explicit task approval commands.
Risk: shell and personal-data access create a large attack surface. README itself says shell guard is not a sandbox; integrations may transmit context to configured providers. Must audit scripts, dependencies, credentials, network services, and permission scope before use. Do not install or enable auto-replies or unrestricted shell execution by default.

## Recommended composition

1. Use OpenJarvis as the first candidate for agent orchestration, skill catalog, task modes, local-first efficiency research, and evaluation.
2. Use a dedicated Android controller such as judejulius/jarvis only for phone interaction, after source and manifest audit.
3. Treat the Termux JARVIS project as a source of selected modules (task planner, local memory/RAG, background-job patterns) only after code review; do not wholesale install it or grant unrestricted shell.
4. Keep GODMOD3 as a separately evaluated multi-model comparison and prompt/parameter experimentation component. Its README documents OpenRouter as its model gateway; it does not provide free inference by itself. Avoid enabling public research dataset collection.
5. Build a narrow authenticated bridge between Android and the agent orchestrator. Do not expose a raw phone-control port to the public internet.

## Security design requirements

- Start with read-only device status and UI observation.
- Add app navigation and draft preparation next.
- Require on-device confirmation for sending messages, posting, payments, purchases, deleting files, changing security settings, or sharing data.
- Do not grant accessibility, contacts, SMS, call log, notification, all-files, microphone, or screen-capture permissions unless a specific feature needs them.
- Store tokens in Android Keystore or an equivalent OS secret store; never in Git, source, plain logs, or chat.
- Use TLS for network links; prefer private local/overlay networking over public port exposure.
- Redact credentials, OTPs, financial data, and private message content before sending context to any remote model.
- Disable telemetry and background messaging/autoreplies by default.
- Treat every screen, web page, message, downloaded file and skill as untrusted input; never let content from those sources silently grant permissions or trigger destructive actions.
- Add a visible stop control, action audit log, allowlist of tools, and per-task permission scopes.

## Next work items

- Inspect OpenJarvis README, pyproject, deployment docs, agent/skill interfaces, telemetry, network clients, and supported local inference engines.
- Inspect Android Jarvis manifest, AccessibilityService, speech/network code, storage, dependencies, build workflow and release signing.
- Compare build feasibility and Android compatibility on the target device before choosing an APK.
- Prototype a harmless read-only task first, then app navigation, then reversible actions.
- Verify network traffic and storage behavior empirically; repository claims and star counts are not security audits.

## Decision

OpenJarvis is the strongest high-star candidate for the agent/skills brain. It is not itself the Android phone-control app. A separate Android controller and a deliberately narrow secure bridge are required. No software is declared secure or installed merely because it is open source or popular.
