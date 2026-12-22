# Lumenion native editor (preview)

Windows, Rust, Dioxus 0.7 Web/WASM and Tauri 2. Configuration follows UmbrellA-Aplication/Aplication-Core-UI (Cargo.toml, Dioxus.toml and src-tauri/tauri.conf.json inspected 2026-12-22). No Node runtime is needed for the editor UI; extension runtime remains separate.

Install Rust stable, MSVC C++ build tools, WebView2, and:
```powershell
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version "^0.7" --locked
cargo install tauri-cli --version "^2" --locked
cd editor
cargo tauri dev
```

Browser preview: dx serve --port 1420 --interactive false.
Desktop build: cargo tauri build --no-bundle.
The host registers only a read-only ABI version command. The preview does not yet call it. No filesystem, shell or extension permissions added. Installer, application icon, IPC UI integration and project migration remain pending. Cargo.lock must be generated and committed after a successful dependency resolution.

References: https://github.com/User82bit/UmbrellA-Aplication/tree/main/Aplication-Core-UI ; https://v2.tauri.app/ ; https://dioxuslabs.com/ .

## Home migration
The preview now ports the legacy header, toggleable sidebar and project area. Import, creation and extension management are explicitly disabled until real services are migrated. No project data is read or written. Run `cargo test -p lumenion-editor-ui` for panel-state tests. Visual parity, resizable panels and project routes remain pending.

## Project discovery
Desktop reads legacy project.manifest summaries from Documents/Lumenion Projects/CSharp and LumenScript. Refresh is read-only; duplicate IDs are excluded, malformed summaries reported. Browser preview reports unavailable IPC. Full schema validation, cache reconciliation, writes and opening projects are pending. Existing projects are not converted.
