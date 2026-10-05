# SilkBridge repository

- Treat this directory as the new product repository. The source projects outside it are migration references; do not edit them while working here.
- `cloud/`, `local/`, and `services/document-agent/` have independent runtimes and builds. Do not add Java/MySQL/Python dependencies to the desktop installer.
- Consult `docs/architecture.md` before implementing cross-component features. Cloud publishing, local synchronization, and result upload are planned, not implemented.
- Preserve legacy Java/Rust identifiers, desktop application identifier, credential keys, and backup formats until a deliberate compatibility migration is designed.
- Keep actual credentials, databases, reference dumps, dependency directories, and build artifacts out of Git.
- Run existing relevant checks after source changes: Maven tests for cloud backend, frontend builds for changed Vue code, `cargo test --locked` for local engine, Python unittest for document-agent.
- Maintain `README.md` and `contracts/README.md` when boundaries or published contracts change.
