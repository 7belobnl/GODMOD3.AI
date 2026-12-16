# Open-source component selection

Selection is based on fit, inspectability and license compatibility, not star count alone. A popular repository is not automatically secure or production-ready.

## Candidates reviewed

### tokenarc/open-jarvis — MIT
https://github.com/tokenarc/open-jarvis
Relevant ideas: Android accessibility automation, voice, local model option, skill/MCP concepts, risk confirmations. README claims offline local inference and encrypted preferences. These claims still require source and runtime verification. MIT is comparatively compatible with a future proprietary distribution, subject to preserving notices and reviewing dependencies.

### judejulius/jarvis — GPL-3.0-only for current versions
https://github.com/judejulius/jarvis
Relevant ideas: wake-word and speech pipeline, accessibility-driven observe/act loop, explicit user review before sending. README says on-screen app text and optional screenshots may be sent to the selected model provider in online modes. Current GPL-3.0-only code cannot simply be copied into a closed-source commercial app; obtain separate permission or keep a GPL-compliant distribution. Historical MIT versions are limited to commits identified by the upstream NOTICE.

### ansaribilal14/jarvis — MIT
https://github.com/ansaribilal14/jarvis
Relevant ideas: local-first planner/executor/verifier/replanner, accessibility, local llama.cpp, memory, voice, security documentation. Small project (8 stars at time of research); inspect implementation and dependency health carefully before reuse.

### open-jarvis/OpenJarvis — Apache-2.0
https://github.com/open-jarvis/OpenJarvis
Relevant ideas: personal AI on personal devices and local inference research. Large project with 22.1k stars at time of research, but not a ready-made Android phone-control app. Reuse only relevant compatible components after reviewing dependencies and scope.

## Integration rule
Prefer implementing clean interfaces inspired by documented behavior over copying large code blocks. Before copying any code, verify the exact file's license and preserve required notices. Maintain THIRD_PARTY_NOTICES.md and an SBOM before distributing APKs.

## Initial decision
Build an independent Kotlin Android app with modular interfaces. Prototype against MIT-licensed candidates first. Do not incorporate GPL-3.0-only code into a closed-source product unless the distribution is intentionally GPL-compliant or separate commercial permission is obtained.
