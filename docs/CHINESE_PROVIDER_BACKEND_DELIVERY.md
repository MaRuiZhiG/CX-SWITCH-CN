# Chinese Provider Backend Delivery Summary

Date: 2026-05-25

## Completed Backend Capabilities

- Imported the cc-switch backend baseline and kept the original Claude/Codex proxy paths intact.
- Added Chinese Provider CRUD with separate secret storage. Plaintext API keys and secret keys are not stored in the ordinary `chinese_providers` row.
- Added real lightweight connectivity testing for six OpenAI-compatible Chinese providers: `deepseek`, `moonshot`, `zhipu`, `baichuan`, `minimax`, and `tongyi`.
- Added bridge sync from Chinese Provider records into cc-switch proxy providers for `claude` and `codex`.
- Added activation commands that sync, switch current provider, start/confirm local proxy service, and use the existing takeover path to point Claude/Codex live config at the local proxy.
- Added failover queue wrappers that reuse the existing cc-switch failover queue without enabling auto failover automatically.
- Added local proxy smoke tests proving Claude Messages and Codex Chat Completions requests can traverse the bridge to a mock OpenAI-compatible upstream.
- Added the frontend-facing backend API contract in `docs/CHINESE_PROVIDER_BACKEND_API.md`.

## Frontend Command Surface

CRUD and connectivity:

- `add_chinese_provider(config)`
- `get_chinese_provider(providerId)`
- `update_chinese_provider(providerId, config)`
- `delete_chinese_provider(providerId)`
- `list_chinese_providers()`
- `test_chinese_provider(providerId)`

Proxy bridge:

- `sync_chinese_provider_to_proxy(providerId, appType)`
- `unsync_chinese_provider_from_proxy(providerId, appType)`
- `list_chinese_provider_proxy_bindings(providerId?)`

Activation:

- `activate_chinese_provider_proxy(providerId, appType)`
- `deactivate_chinese_provider_proxy(providerId, appType)`
- `get_chinese_provider_activation_status(providerId, appType)`

Failover:

- `add_chinese_provider_to_failover(providerId, appType)`
- `remove_chinese_provider_from_failover(providerId, appType)`
- `list_chinese_provider_failover_bindings(providerId?)`

Supported `appType` values are `claude` and `codex`.

## Stable Error Codes

- `VALIDATION_ERROR`
- `PROVIDER_NOT_FOUND`
- `PROVIDER_AUTH_FAILED`
- `PROVIDER_TIMEOUT`
- `PROVIDER_RATE_LIMITED`
- `PROVIDER_TEST_FAILED`
- `PROVIDER_TEST_UNSUPPORTED`
- `PROXY_BINDING_UNSUPPORTED`
- `INTERNAL_ERROR`

## Security And Compatibility Notes

- Ordinary `chinese_providers` rows do not contain plaintext credentials.
- Bridge providers contain the credentials needed by the local proxy path, but Claude/Codex live config written by takeover uses `PROXY_MANAGED`.
- `sync_chinese_provider_to_proxy` does not switch the current provider.
- `activate_chinese_provider_proxy` does not add the provider to failover.
- `add_chinese_provider_to_failover` does not enable `auto_failover_enabled`.
- Existing cc-switch provider routing, takeover, proxy, and failover mechanisms are reused instead of replaced.

## Currently Unsupported

- `gemini` as a proxy target.
- `baidu_ernie` OAuth and non-OpenAI-compatible adapter flow.
- `iflytek_spark` special protocol adapter flow.
- Automatic failover queue changes during activation.
- Frontend UI.

## Regression Commands

Run from `D:\CX-SWITCH-CN` with the local Rust toolchain environment configured:

```powershell
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --lib chinese_provider
cargo test --manifest-path src-tauri/Cargo.toml --lib chinese_provider_proxy_smoke
cargo test --manifest-path src-tauri/Cargo.toml --lib provider_router
cargo check --manifest-path src-tauri/Cargo.toml
```

Latest completed targeted regression before this delivery summary:

- `cargo test --manifest-path src-tauri/Cargo.toml --lib chinese_provider`: 28 passed.
- `cargo test --manifest-path src-tauri/Cargo.toml --lib chinese_provider_proxy_smoke`: 3 passed.
- `cargo test --manifest-path src-tauri/Cargo.toml --lib provider_router`: 7 passed.
- `cargo check --manifest-path src-tauri/Cargo.toml`: passed with existing upstream unused/dead_code warnings in `settings.rs` and `commands/misc.rs`.

## Commit Readiness

Suggested commit message:

```text
feat: add Chinese provider backend integration
```

Current workspace note: `D:\CX-SWITCH-CN` has been initialized as a local git repository. No remote repository has been configured yet.
