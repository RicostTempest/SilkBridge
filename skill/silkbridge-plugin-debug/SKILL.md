---
name: silkbridge-plugin-debug
description: Develop, import, and debug SilkBridge local JS plugin tools and authenticator parameter profiles, including two-step SSO fixtures and result.xxx flow references. Use for plugin injection and parameter tests, not cloud authentication changes.
---

# SilkBridge plugin debugging

Locate the SilkBridge repository from the current workspace or a user-provided path. Read `local/docs/plugin-tools.md` for the versioned contract; use `local/plugins/sso-two-step.js` as the first authenticator sample and `local/plugins/data-process.js` for non-network processing.

Create self-contained UTF-8 JS declaring `globalThis.plugin` with `apiVersion: 1`, stable id, name, version, parameter declarations, and `execute({input, params, http})`. Return a plain object; the engine supplies the single `result` envelope. Authentication returns `token` (optionally tokenHeader/name) within that object. Flow expressions are `${nodes.<nodeId>.result.<field>}`. Preserve user-selected parameter values and legacy SSO fields; never hardcode real credentials in examples.

Keep protocol mechanics out of scheme forms. Parameters with `configurable: false` require a default and cannot be overridden by a scheme. The SSO sample exposes only sessionUrl, tokenUrl and appId for editing; its six protocol constants stay fixed. Test both hidden-form behavior and API override rejection when changing these declarations.

Declare external invocation values separately in `inputs` using key, label, type, required, default and description. SSO account is required input.account, not a stored parameter. Check that selecting a profile shows the required call fields and that missing or mistyped input fails before execution. Keep secret call inputs transient. Plugins without inputs retain raw JSON input compatibility.

Prefer the isolated smoke runner bundled with this skill:

```powershell
python <skill>/scripts/smoke_plugin.py --repo <repository>
python <skill>/scripts/smoke_plugin.py --repo <repository> --plugin <file.js> --params <params.json> --input <input.json>
```

Without custom files it runs mock SSO, two parameter profiles, hot replacement, role authentication without environment bindings, and a TOOL → ASSERT flow. The runner builds the current Rust CLI, creates a temporary database, uses random loopback ports, and cleans its own processes and temporary profiles. Custom plugin tests can make real network calls specified by their parameters; use the user's chosen endpoints only when the request covers those tests. Real configuration files and logs belong outside Git or in ignored task scratch directories. Report only result paths / pass status by default, not token or password values.

For interactive injection, use project settings → 认证器管理: import JS or paste code, create named profiles, run with JSON input, then add a project role in 授权认证, select its plugin / profile and enter declared invocation inputs. Saved roles must appear immediately in the top-bar list and keep their selection when switching environments. Modifying live scheme values or running against a real SSO requires that scope to come from the user; the default smoke run does not mutate live data. New desktop roles resolve tokens with `{profileId, input, tokenHeader}`, without sourceId. Legacy source bindings and `SSO_TWO_STEP` remain readable for compatibility until the settings migration copies roles and detaches bindings. Check migration preserves old role keys, tokens and scheme values; an empty new role list must not resurrect deleted legacy roles. Declared non-secret role inputs may be saved, while secret and raw JSON invocation values remain transient.

Check invalid syntax/schema, required and typed parameters, multiple profiles for the same plugin, code hot replacement, disabled-plugin rejection, and nested result references when those paths are changed. For backend changes run `cargo test --manifest-path local/Cargo.toml --locked`; for Vue changes run the desktop UI build. After a schema or dependency change compile the Tauri app and restart development mode so the UI and backend match.

Do not retry authentication indefinitely: one run is bounded by the runtime. Inspect failing response field paths and parameter declarations, correct the cause, then rerun. JS errors are intentionally sanitized, so test independently using mock responses when raw server details are needed. The existing v1 project backup excludes plugins and profiles; never assume numeric scheme IDs can be rebound across databases. Keep parameter secrets in the existing OS credential store.
