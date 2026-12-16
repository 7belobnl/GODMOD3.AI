# Architecture

## Runtime loop
User request -> intent classifier -> task planner -> permission/policy gate -> skill/tool call -> observe result -> verifier -> concise report.

The agent must use bounded steps, deadlines, and retry budgets. It must stop and ask when the screen state is ambiguous, the requested action exceeds granted scope, or verification fails.

## Components
### Android shell
Kotlin + Jetpack Compose. Foreground service only for user-visible ongoing tasks and voice interaction. Android AccessibilityService is used only after explicit user activation and clear disclosure.

### Device adapter
Expose a narrow set of typed actions: list visible controls, tap a visible control ID, enter text into a selected field, scroll, navigate Back/Home, and launch an explicitly named app. No arbitrary shell execution in the default build.

### Agent engine
Separate planner, executor, verifier and replanner. The model proposes structured actions; deterministic code validates schema, target, permissions and risk before execution. Model output never directly invokes Android APIs.

### Inference
Provider interface with:
- on-device GGUF inference (llama.cpp or compatible runtime);
- optional local-network OpenAI-compatible endpoint;
- optional user-configured remote provider;
- optional GODMOD3 adapter when the user deploys/authorizes it.

Local inference is the default. Cloud/remote providers are disabled until the user opts in and sees what data will leave the device.

### Skills and agents
Skills declare name, purpose, input schema, required permissions, data destinations, and risk class. Skills are disabled by default until installed and reviewed. Agent-to-agent delegation passes only task-scoped data and has a bounded depth/timeout.

### Memory
Local database, user-visible entries, per-category retention, delete/export controls, and redaction of credentials and sensitive screen content. No automatic training upload.

### GODMOD3
Treat GODMOD3 as an optional external orchestration engine, not as a trusted authority. Use only a documented, authenticated interface. Never embed its keys in the APK or Git repository. If no free local/self-hosted endpoint exists, GODMOD3 integration is unavailable in offline mode rather than silently switching to a paid API.

## Background execution
Use WorkManager for deferrable jobs and a foreground service for ongoing user-visible work where Android policy permits. Reboot resumption is opt-in and must display status. No guarantee of perpetual execution.
