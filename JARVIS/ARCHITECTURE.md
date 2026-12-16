# Jarvis architecture

## Execution location

The executable runs on the target device. GitHub is only a source repository and optional release distribution channel. A local binary does not send code or memory to GitHub at runtime. Network access is disabled by default at the core layer; optional connectors must be explicit.

## Layers

1. **Boot and platform adapter** — starts as a normal process on Android/Windows/Linux/macOS initially. Hardware access is mediated by the host OS. A custom kernel/bootable OS is a separate future target, not a prerequisite for a useful native runtime.
2. **Native core** — task lifecycle, scheduler, event bus, policy checks, capability registry and audit log.
3. **JVL** — Jarvis Virtual Language: private domain-specific language for describing workflows and agent plans. It compiles/interprets to a typed internal instruction representation. It is not a replacement for machine code, C, Rust or Assembly.
4. **Agent runtime** — isolated workers with narrow capability grants, budgets, deadlines and reproducible inputs.
5. **Knowledge and memory** — local indexed knowledge with source provenance, versioning, encrypted sensitive records and explicit retention rules.
6. **Inference adapters** — optional local models, classical algorithms and specialist engines. No single AI provider is mandatory.
7. **Device adapters** — Android accessibility/NDK, desktop automation, files, media, compiler toolchains and authorized lab interfaces.

## JVL direction

JVL 0.1 supports literals, integer arithmetic and output only. Planned language features: typed values, functions, modules, capability declarations, task graphs, agent delegation, structured errors, deterministic tests and signed packages. External side effects will never be implicit language operations.

## Privacy and security

- Default deny for network and device capabilities.
- Explicit allowlist per agent and task.
- Secret material held in OS-backed keystore where available; never in source or logs.
- Authenticated encryption for Jarvis-managed sensitive data.
- Sandboxed builds and untrusted repository inspection.
- Human approval for destructive, financial, publishing and external security actions.
- Signed updates, rollback, integrity verification and software bill of materials.
- Language obfuscation is not a security boundary; cryptography and access control are.

## Current implementation status

Implemented in this first milestone: Rust CLI, minimal JVL parser/interpreter, status command, example program and unit tests.
Not implemented yet: agent execution, persistent memory, model inference, Android integration, device control, custom kernel, autonomous self-modification or production security hardening.
