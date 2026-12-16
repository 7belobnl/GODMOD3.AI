# JARVIS — Native Core

This directory begins the independent, local-first Jarvis system. GitHub stores source and review history; it is not a runtime dependency. The target runtime is the user's own Android/desktop device.

## Current milestone

A small native Rust executable and the first version of the private Jarvis instruction language (JVL). This is a foundation, not a claim that the complete autonomous assistant is finished.

## Build and test (development host)

Requires Rust stable and Cargo on the development machine:

```sh
cargo test --manifest-path JARVIS/runtime/Cargo.toml
cargo run --manifest-path JARVIS/runtime/Cargo.toml -- status
cargo run --manifest-path JARVIS/runtime/Cargo.toml -- run JARVIS/examples/hello.jvl
```

No Python, Termux, cloud inference API, or Jarvis-owned server is required by this core.

## Design constraints

- Local-first: task data and memory remain on the device unless the operator explicitly enables an external connector.
- No mandatory model/API subscription.
- Native runtime; OS and hardware interfaces are isolated behind adapters.
- Agents are capability-limited workers coordinated by the core, not unrestricted processes.
- Tool calls require declared capabilities; destructive, financial, publishing, and security-sensitive operations require explicit policy approval.
- Imported repositories, models, prompts, and files are untrusted inputs.
- Encryption and access control—not obscurity of syntax—protect private data.
- Every capability reports whether it is implemented, unavailable, or requires an adapter.

## Roadmap

1. Native core + JVL interpreter (this commit).
2. Capability registry, permission broker, audit log, encrypted local vault.
3. Agent scheduler, task graph, bounded worker processes and test harness.
4. Persistent relational knowledge/memory with provenance.
5. Local model adapter and inference backends (optional, replaceable).
6. Android adapter (Kotlin/JNI or NDK) and desktop adapters.
7. Device automation, coding/build agents, media pipeline and authorized security lab.
8. Self-update with signatures, rollback, SBOM and reproducible builds.

A separate bootable operating system is a later, distinct engineering project. The initial runtime uses the host OS to access hardware safely; it does not pretend that an application can replace firmware or kernel facilities.
