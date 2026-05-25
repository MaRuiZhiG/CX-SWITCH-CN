# Chinese Provider Backend API Contract

This document freezes the backend command contract for the Chinese Provider
work before frontend integration. The scope is backend only.

## Support Matrix

Supported Chinese provider types:

- `deepseek`
- `moonshot`
- `zhipu`
- `baichuan`
- `minimax`
- `tongyi`

Supported proxy app targets:

- `claude`
- `codex`

Currently unsupported:

- `gemini`
- `baidu_ernie` OAuth flow
- `iflytek_spark` special protocol

## Common Types

All Tauri command arguments use camelCase.

`ChineseProviderConfig`

```ts
{
  name: string
  type: "deepseek" | "moonshot" | "zhipu" | "baichuan" | "minimax" | "tongyi" | "baidu_ernie" | "iflytek_spark"
  apiKey: string
  secretKey?: string
  baseUrl: string
  models: string[]
  defaultModel: string
  region?: string
}
```

`ChineseProvider`

```ts
{
  id: string
  name: string
  type: ChineseProviderConfig["type"]
  baseUrl: string
  models: string[]
  defaultModel: string
  region?: string
  status: "active" | "inactive" | "error" | "untested"
  isEnabled: boolean
  priority: number
  createdAt: string
  updatedAt: string
  lastTestedAt?: string
  lastTestLatencyMs?: number
}
```

`TestResult`

```ts
{
  success: boolean
  latencyMs: number
  model: string
  error?: string
}
```

`ChineseProviderProxyBinding`

```ts
{
  providerId: string
  appType: "claude" | "codex"
  proxyProviderId: string
  proxyProviderName: string
  syncedAt: string
}
```

`ChineseProviderActivationStatus`

```ts
{
  providerId: string
  appType: "claude" | "codex"
  proxyProviderId: string
  proxyProviderName?: string
  isSynced: boolean
  isCurrent: boolean
  isProxyRunning: boolean
  isTakeoverEnabled: boolean
  activated: boolean
}
```

`ChineseProviderFailoverBinding`

```ts
{
  providerId: string
  appType: "claude" | "codex"
  proxyProviderId: string
  proxyProviderName: string
  inFailoverQueue: boolean
  autoFailoverEnabled: boolean
}
```

`CommandError`

```ts
{
  code: string
  message: string
  details?: unknown
}
```

Stable error codes:

- `VALIDATION_ERROR`
- `PROVIDER_NOT_FOUND`
- `PROVIDER_AUTH_FAILED`
- `PROVIDER_TIMEOUT`
- `PROVIDER_RATE_LIMITED`
- `PROVIDER_TEST_FAILED`
- `PROVIDER_TEST_UNSUPPORTED`
- `PROXY_BINDING_UNSUPPORTED`
- `INTERNAL_ERROR`

## CRUD And Connectivity Commands

`add_chinese_provider(config)`

- Params: `config: ChineseProviderConfig`
- Returns: `ChineseProvider`
- Notes: stores API credentials in the Chinese Provider secret store, not in
  the ordinary `chinese_providers` row.

`get_chinese_provider(providerId)`

- Params: `providerId: string`
- Returns: `ChineseProvider`
- Errors: `PROVIDER_NOT_FOUND`

`update_chinese_provider(providerId, config)`

- Params: `providerId: string`, `config: ChineseProviderConfig`
- Returns: `ChineseProvider`
- Notes: replaces the secret-store credentials while keeping plaintext secrets
  out of the ordinary `chinese_providers` row.

`delete_chinese_provider(providerId)`

- Params: `providerId: string`
- Returns: `void`
- Errors: `PROVIDER_NOT_FOUND`

`list_chinese_providers()`

- Params: none
- Returns: `ChineseProvider[]`
- Ordering: `priority ASC`, then `createdAt ASC`, then `id ASC`.

`test_chinese_provider(providerId)`

- Params: `providerId: string`
- Returns: `TestResult`
- Behavior: for the six OpenAI-compatible provider types, performs a lightweight
  `/models` probe with bearer auth. Success updates `status=active`,
  `lastTestedAt`, and `lastTestLatencyMs`. Failure updates only the tested
  provider to `status=error` and redacts secrets from errors.
- Errors: `PROVIDER_NOT_FOUND`, `PROVIDER_AUTH_FAILED`, `PROVIDER_TIMEOUT`,
  `PROVIDER_RATE_LIMITED`, `PROVIDER_TEST_FAILED`,
  `PROVIDER_TEST_UNSUPPORTED`

## Proxy Bridge Commands

`sync_chinese_provider_to_proxy(providerId, appType)`

- Params: `providerId: string`, `appType: "claude" | "codex"`
- Returns: `ChineseProviderProxyBinding`
- Behavior: upserts a cc-switch proxy provider with id
  `cn-{appType}-{providerId}`.
- Invariant: does not switch the current provider and does not add the bridge to
  failover.
- Errors: `PROVIDER_NOT_FOUND`, `PROVIDER_TEST_UNSUPPORTED`,
  `PROXY_BINDING_UNSUPPORTED`

`unsync_chinese_provider_from_proxy(providerId, appType)`

- Params: `providerId: string`, `appType: "claude" | "codex"`
- Returns: `void`
- Behavior: removes only the bridge provider. It does not delete the Chinese
  Provider.

`list_chinese_provider_proxy_bindings(providerId?)`

- Params: `providerId?: string`
- Returns: `ChineseProviderProxyBinding[]`
- Behavior: lists existing Chinese Provider bridge providers for `claude` and
  `codex`, optionally filtered by source provider id.

## Activation Commands

`activate_chinese_provider_proxy(providerId, appType)`

- Params: `providerId: string`, `appType: "claude" | "codex"`
- Returns: `ChineseProviderActivationStatus`
- Behavior: validates support, syncs the bridge provider, enables takeover for
  the app, hot-switches the app to the bridge provider, and ensures the local
  proxy service is running.
- Invariant: does not add the provider to failover.
- Security: live app config is pointed at the local proxy and uses
  `PROXY_MANAGED`; real upstream credentials stay in backend provider config and
  are not written to live app config.

`deactivate_chinese_provider_proxy(providerId, appType)`

- Params: `providerId: string`, `appType: "claude" | "codex"`
- Returns: `ChineseProviderActivationStatus`
- Behavior: disables takeover for the app. It does not delete the Chinese
  Provider or its bridge provider.

`get_chinese_provider_activation_status(providerId, appType)`

- Params: `providerId: string`, `appType: "claude" | "codex"`
- Returns: `ChineseProviderActivationStatus`

## Failover Commands

`add_chinese_provider_to_failover(providerId, appType)`

- Params: `providerId: string`, `appType: "claude" | "codex"`
- Returns: `ChineseProviderFailoverBinding`
- Behavior: validates support, upserts the bridge provider, then calls the
  existing cc-switch failover queue API.
- Invariant: does not enable `autoFailoverEnabled`; the existing cc-switch
  command remains the only switch for auto failover.

`remove_chinese_provider_from_failover(providerId, appType)`

- Params: `providerId: string`, `appType: "claude" | "codex"`
- Returns: `ChineseProviderFailoverBinding`
- Behavior: removes the bridge provider from the queue only. It does not delete
  the Chinese Provider, bridge provider, live config, or proxy state.

`list_chinese_provider_failover_bindings(providerId?)`

- Params: `providerId?: string`
- Returns: `ChineseProviderFailoverBinding[]`
- Behavior: lists bridge-provider failover state for `claude` and `codex`,
  optionally filtered by source provider id.

## Behavioral Invariants

- Ordinary `chinese_providers` rows never contain plaintext API keys or secret
  keys.
- Bridge providers may hold credentials needed by the local proxy path, but live
  Claude/Codex config written by takeover uses `PROXY_MANAGED`.
- `sync_chinese_provider_to_proxy` does not change the current provider.
- `activate_chinese_provider_proxy` does not add the provider to failover.
- `add_chinese_provider_to_failover` does not enable auto failover.
- Unsupported provider protocols and unsupported app targets return stable error
  codes instead of silently falling back.
