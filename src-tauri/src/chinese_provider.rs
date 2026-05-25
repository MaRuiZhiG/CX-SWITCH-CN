use crate::database::{lock_conn, Database};
use crate::error::AppError;
use crate::provider::{Provider, ProviderMeta};
use crate::store::AppState;
use base64::Engine;
use reqwest::StatusCode;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChineseProviderType {
    Deepseek,
    Moonshot,
    Zhipu,
    Baichuan,
    Minimax,
    Tongyi,
    BaiduErnie,
    IflytekSpark,
}

impl ChineseProviderType {
    fn from_db(value: &str) -> Result<Self, AppError> {
        match value {
            "deepseek" => Ok(Self::Deepseek),
            "moonshot" => Ok(Self::Moonshot),
            "zhipu" => Ok(Self::Zhipu),
            "baichuan" => Ok(Self::Baichuan),
            "minimax" => Ok(Self::Minimax),
            "tongyi" => Ok(Self::Tongyi),
            "baidu_ernie" => Ok(Self::BaiduErnie),
            "iflytek_spark" => Ok(Self::IflytekSpark),
            other => Err(AppError::Database(format!(
                "unknown provider type: {other}"
            ))),
        }
    }

    fn as_db(&self) -> &'static str {
        match self {
            Self::Deepseek => "deepseek",
            Self::Moonshot => "moonshot",
            Self::Zhipu => "zhipu",
            Self::Baichuan => "baichuan",
            Self::Minimax => "minimax",
            Self::Tongyi => "tongyi",
            Self::BaiduErnie => "baidu_ernie",
            Self::IflytekSpark => "iflytek_spark",
        }
    }

    fn is_openai_compatible(&self) -> bool {
        matches!(
            self,
            Self::Deepseek
                | Self::Moonshot
                | Self::Zhipu
                | Self::Baichuan
                | Self::Minimax
                | Self::Tongyi
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProviderStatus {
    Active,
    Inactive,
    Error,
    Untested,
}

impl ProviderStatus {
    fn from_db(value: &str) -> Result<Self, AppError> {
        match value {
            "active" => Ok(Self::Active),
            "inactive" => Ok(Self::Inactive),
            "error" => Ok(Self::Error),
            "untested" => Ok(Self::Untested),
            other => Err(AppError::Database(format!(
                "unknown provider status: {other}"
            ))),
        }
    }

    fn as_db(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
            Self::Error => "error",
            Self::Untested => "untested",
        }
    }
}

impl Default for ProviderStatus {
    fn default() -> Self {
        Self::Untested
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChineseProviderConfig {
    pub name: String,
    #[serde(rename = "type")]
    pub provider_type: ChineseProviderType,
    pub api_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret_key: Option<String>,
    pub base_url: String,
    pub models: Vec<String>,
    pub default_model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChineseProvider {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub provider_type: ChineseProviderType,
    pub base_url: String,
    pub models: Vec<String>,
    pub default_model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    pub status: ProviderStatus,
    pub is_enabled: bool,
    pub priority: i64,
    pub created_at: String,
    pub updated_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_tested_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_test_latency_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestResult {
    pub success: bool,
    pub latency_ms: i64,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChineseProviderProxyBinding {
    pub provider_id: String,
    pub app_type: String,
    pub proxy_provider_id: String,
    pub proxy_provider_name: String,
    pub synced_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChineseProviderActivationStatus {
    pub provider_id: String,
    pub app_type: String,
    pub proxy_provider_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_provider_name: Option<String>,
    pub is_synced: bool,
    pub is_current: bool,
    pub is_proxy_running: bool,
    pub is_takeover_enabled: bool,
    pub activated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChineseProviderFailoverBinding {
    pub provider_id: String,
    pub app_type: String,
    pub proxy_provider_id: String,
    pub proxy_provider_name: String,
    pub in_failover_queue: bool,
    pub auto_failover_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandError {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl CommandError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            details: None,
        }
    }

    pub fn internal(err: impl std::fmt::Display) -> Self {
        Self::new("INTERNAL_ERROR", format!("internal error: {err}"))
    }
}

impl From<AppError> for CommandError {
    fn from(value: AppError) -> Self {
        Self::internal(value)
    }
}

#[derive(Debug)]
struct ChineseProviderRow {
    id: String,
    name: String,
    provider_type: String,
    base_url: String,
    models_json: String,
    default_model: String,
    region: Option<String>,
    status: String,
    is_enabled: bool,
    priority: i64,
    created_at: String,
    updated_at: String,
    last_tested_at: Option<String>,
    last_test_latency_ms: Option<i64>,
}

#[derive(Debug, Clone)]
struct ChineseProviderSecret {
    api_key: String,
    secret_key: Option<String>,
}

impl TryFrom<ChineseProviderRow> for ChineseProvider {
    type Error = AppError;

    fn try_from(row: ChineseProviderRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            name: row.name,
            provider_type: ChineseProviderType::from_db(&row.provider_type)?,
            base_url: row.base_url,
            models: serde_json::from_str(&row.models_json)
                .map_err(|e| AppError::Database(format!("failed to parse models JSON: {e}")))?,
            default_model: row.default_model,
            region: row.region,
            status: ProviderStatus::from_db(&row.status)?,
            is_enabled: row.is_enabled,
            priority: row.priority,
            created_at: row.created_at,
            updated_at: row.updated_at,
            last_tested_at: row.last_tested_at,
            last_test_latency_ms: row.last_test_latency_ms,
        })
    }
}

fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339()
}

fn secret_hash(value: &str) -> String {
    let digest = Sha256::digest(value.as_bytes());
    base64::engine::general_purpose::STANDARD.encode(digest)
}

fn normalize_base_url(base_url: &str) -> String {
    base_url.trim().trim_end_matches('/').to_string()
}

fn provider_models_url(base_url: &str) -> String {
    format!("{}/models", normalize_base_url(base_url))
}

fn proxy_app_type(app_type: &str) -> Result<&'static str, CommandError> {
    match app_type.trim().to_ascii_lowercase().as_str() {
        "claude" => Ok("claude"),
        "codex" => Ok("codex"),
        _ => Err(CommandError::new(
            "PROXY_BINDING_UNSUPPORTED",
            "only claude and codex proxy bindings are supported",
        )),
    }
}

fn proxy_provider_id(provider_id: &str, app_type: &str) -> String {
    format!("cn-{app_type}-{provider_id}")
}

fn provider_id_from_proxy_id(proxy_provider_id: &str, app_type: &str) -> Option<String> {
    proxy_provider_id
        .strip_prefix(&format!("cn-{app_type}-"))
        .map(ToString::to_string)
}

fn activation_takeover_enabled(
    status: &crate::proxy::types::ProxyTakeoverStatus,
    app_type: &str,
) -> bool {
    match app_type {
        "claude" => status.claude,
        "codex" => status.codex,
        _ => false,
    }
}

fn millis_to_iso(millis: Option<i64>) -> String {
    millis
        .and_then(chrono::DateTime::<chrono::Utc>::from_timestamp_millis)
        .map(|value| value.to_rfc3339())
        .unwrap_or_else(now_iso)
}

fn redact_secret_from_message(
    message: impl Into<String>,
    secret: &ChineseProviderSecret,
) -> String {
    let mut output = message.into();
    if !secret.api_key.is_empty() {
        output = output.replace(&secret.api_key, "[redacted]");
    }
    if let Some(secret_key) = secret.secret_key.as_ref() {
        if !secret_key.is_empty() {
            output = output.replace(secret_key, "[redacted]");
        }
    }
    output
}

fn command_error_for_status(status: StatusCode, body: &str) -> CommandError {
    let code = match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => "PROVIDER_AUTH_FAILED",
        StatusCode::REQUEST_TIMEOUT | StatusCode::GATEWAY_TIMEOUT => "PROVIDER_TIMEOUT",
        StatusCode::TOO_MANY_REQUESTS => "PROVIDER_RATE_LIMITED",
        _ => "PROVIDER_TEST_FAILED",
    };
    let body_summary = body.trim();
    let message = if body_summary.is_empty() {
        format!("provider test failed with HTTP {}", status.as_u16())
    } else {
        format!(
            "provider test failed with HTTP {}: {}",
            status.as_u16(),
            body_summary.chars().take(300).collect::<String>()
        )
    };
    CommandError::new(code, message)
}

fn command_error_for_reqwest(err: reqwest::Error) -> CommandError {
    if err.is_timeout() {
        CommandError::new("PROVIDER_TIMEOUT", "provider test request timed out")
    } else {
        CommandError::new(
            "PROVIDER_TEST_FAILED",
            format!("provider test request failed: {err}"),
        )
    }
}

async fn probe_openai_compatible_provider(
    provider: &ChineseProvider,
    secret: &ChineseProviderSecret,
) -> Result<TestResult, CommandError> {
    if !provider.provider_type.is_openai_compatible() {
        return Err(CommandError::new(
            "PROVIDER_TEST_UNSUPPORTED",
            "provider test is not implemented for this provider type",
        ));
    }

    let started = Instant::now();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(CommandError::internal)?;
    let response = client
        .get(provider_models_url(&provider.base_url))
        .bearer_auth(secret.api_key.trim())
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(command_error_for_reqwest)?;

    let latency_ms = started.elapsed().as_millis().min(i64::MAX as u128) as i64;
    let status = response.status();
    let body = response.text().await.map_err(command_error_for_reqwest)?;
    if !status.is_success() {
        let err = command_error_for_status(status, &body);
        return Err(CommandError {
            message: redact_secret_from_message(err.message, secret),
            ..err
        });
    }

    Ok(TestResult {
        success: true,
        latency_ms,
        model: provider.default_model.clone(),
        error: None,
    })
}

fn build_chinese_proxy_provider(
    provider: &ChineseProvider,
    secret: &ChineseProviderSecret,
    app_type: &str,
) -> Result<Provider, CommandError> {
    if !provider.provider_type.is_openai_compatible() {
        return Err(CommandError::new(
            "PROVIDER_TEST_UNSUPPORTED",
            "only OpenAI-compatible Chinese providers can be synced to proxy",
        ));
    }

    let app_type = proxy_app_type(app_type)?;
    let proxy_id = proxy_provider_id(&provider.id, app_type);
    let name = format!("{} CN Proxy", provider.name);
    let base_url = normalize_base_url(&provider.base_url);
    let model = provider.default_model.trim().to_string();
    let now_millis = chrono::Utc::now().timestamp_millis();

    let (settings_config, meta) = match app_type {
        "claude" => {
            let settings_config = json!({
                "env": {
                    "ANTHROPIC_BASE_URL": base_url,
                    "ANTHROPIC_AUTH_TOKEN": secret.api_key,
                    "ANTHROPIC_MODEL": model,
                    "ANTHROPIC_DEFAULT_HAIKU_MODEL": model,
                    "ANTHROPIC_DEFAULT_SONNET_MODEL": model,
                    "ANTHROPIC_DEFAULT_OPUS_MODEL": model,
                    "AUTH_MODE": "bearer_only"
                },
                "auth_mode": "bearer_only"
            });
            let meta = ProviderMeta {
                api_format: Some("openai_chat".to_string()),
                provider_type: Some("chinese_provider".to_string()),
                api_key_field: Some("ANTHROPIC_AUTH_TOKEN".to_string()),
                ..ProviderMeta::default()
            };
            (settings_config, meta)
        }
        "codex" => {
            let model_provider_key =
                format!("cn_{}", provider.id.replace('-', "_").replace(':', "_"));
            let config_toml = format!(
                r#"model_provider = "{model_provider_key}"
model = "{model}"
disable_response_storage = true

[model_providers.{model_provider_key}]
name = "{name}"
base_url = "{base_url}"
wire_api = "chat"
requires_openai_auth = true"#
            );
            let settings_config = json!({
                "auth": {
                    "OPENAI_API_KEY": secret.api_key
                },
                "config": config_toml,
                "base_url": base_url
            });
            let meta = ProviderMeta {
                provider_type: Some("chinese_provider".to_string()),
                ..ProviderMeta::default()
            };
            (settings_config, meta)
        }
        _ => unreachable!("validated app type"),
    };

    Ok(Provider {
        id: proxy_id,
        name,
        settings_config,
        website_url: None,
        category: Some("chinese_provider".to_string()),
        created_at: Some(now_millis),
        sort_index: Some(provider.priority.max(0) as usize),
        notes: Some(format!("Synced from Chinese provider {}", provider.id)),
        meta: Some(meta),
        icon: Some(provider.provider_type.as_db().to_string()),
        icon_color: None,
        in_failover_queue: false,
    })
}

fn validate_config(config: &ChineseProviderConfig) -> Result<(), CommandError> {
    if config.name.trim().is_empty() {
        return Err(CommandError::new(
            "VALIDATION_ERROR",
            "provider name cannot be empty",
        ));
    }
    if config.api_key.trim().is_empty() {
        return Err(CommandError::new(
            "PROVIDER_AUTH_FAILED",
            "api key cannot be empty",
        ));
    }
    if config.base_url.trim().is_empty() {
        return Err(CommandError::new(
            "VALIDATION_ERROR",
            "base url cannot be empty",
        ));
    }
    if config.models.is_empty() {
        return Err(CommandError::new(
            "VALIDATION_ERROR",
            "models cannot be empty",
        ));
    }
    if config.default_model.trim().is_empty() {
        return Err(CommandError::new(
            "VALIDATION_ERROR",
            "default model cannot be empty",
        ));
    }
    if !config
        .models
        .iter()
        .any(|model| model == &config.default_model)
    {
        return Err(CommandError::new(
            "VALIDATION_ERROR",
            "default model must exist in models",
        ));
    }
    Ok(())
}

impl Database {
    pub fn add_chinese_provider(
        &self,
        config: ChineseProviderConfig,
    ) -> Result<ChineseProvider, CommandError> {
        validate_config(&config)?;

        let id = Uuid::new_v4().to_string();
        let secret_ref = format!("chinese-provider:{id}");
        let now = now_iso();
        let api_key_hash = secret_hash(config.api_key.trim());
        let secret_key_hash = config
            .secret_key
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(secret_hash);

        let mut conn = lock_conn!(self.conn);
        let tx = conn
            .transaction()
            .map_err(|e| AppError::Database(e.to_string()))?;
        let priority: i64 = tx
            .query_row(
                "SELECT COALESCE(MAX(priority), -1) + 1 FROM chinese_providers",
                [],
                |row| row.get(0),
            )
            .map_err(|e| AppError::Database(e.to_string()))?;

        tx.execute(
            "INSERT INTO chinese_provider_secrets (
                secret_ref, api_key, secret_key, api_key_hash, secret_key_hash, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                secret_ref,
                config.api_key.trim(),
                config.secret_key.as_deref().map(str::trim),
                api_key_hash,
                secret_key_hash,
                now
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        tx.execute(
            "INSERT INTO chinese_providers (
                id, name, provider_type, base_url, models_json, default_model, region,
                status, is_enabled, priority, secret_ref, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1, ?9, ?10, ?11, ?12)",
            params![
                id,
                config.name.trim(),
                config.provider_type.as_db(),
                config.base_url.trim(),
                serde_json::to_string(&config.models)
                    .map_err(|e| AppError::Database(format!("failed to serialize models: {e}")))?,
                config.default_model.trim(),
                config.region,
                ProviderStatus::Untested.as_db(),
                priority,
                secret_ref,
                now,
                now,
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        tx.commit().map_err(|e| AppError::Database(e.to_string()))?;
        drop(conn);

        self.get_chinese_provider(&id)?
            .ok_or_else(|| CommandError::new("INTERNAL_ERROR", "provider could not be read back"))
    }

    pub fn get_chinese_provider(
        &self,
        provider_id: &str,
    ) -> Result<Option<ChineseProvider>, AppError> {
        let conn = lock_conn!(self.conn);
        let row = conn
            .query_row(
                "SELECT id, name, provider_type, base_url, models_json, default_model, region,
                    status, is_enabled, priority, created_at, updated_at,
                    last_tested_at, last_test_latency_ms
                 FROM chinese_providers WHERE id = ?1",
                params![provider_id],
                |row| {
                    Ok(ChineseProviderRow {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        provider_type: row.get(2)?,
                        base_url: row.get(3)?,
                        models_json: row.get(4)?,
                        default_model: row.get(5)?,
                        region: row.get(6)?,
                        status: row.get(7)?,
                        is_enabled: row.get(8)?,
                        priority: row.get(9)?,
                        created_at: row.get(10)?,
                        updated_at: row.get(11)?,
                        last_tested_at: row.get(12)?,
                        last_test_latency_ms: row.get(13)?,
                    })
                },
            )
            .optional()
            .map_err(|e| AppError::Database(e.to_string()))?;

        row.map(ChineseProvider::try_from).transpose()
    }

    pub fn list_chinese_providers(&self) -> Result<Vec<ChineseProvider>, AppError> {
        let conn = lock_conn!(self.conn);
        let mut stmt = conn
            .prepare(
                "SELECT id, name, provider_type, base_url, models_json, default_model, region,
                    status, is_enabled, priority, created_at, updated_at,
                    last_tested_at, last_test_latency_ms
                 FROM chinese_providers
                 ORDER BY priority ASC, created_at ASC, id ASC",
            )
            .map_err(|e| AppError::Database(e.to_string()))?;

        let rows = stmt
            .query_map([], |row| {
                Ok(ChineseProviderRow {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    provider_type: row.get(2)?,
                    base_url: row.get(3)?,
                    models_json: row.get(4)?,
                    default_model: row.get(5)?,
                    region: row.get(6)?,
                    status: row.get(7)?,
                    is_enabled: row.get(8)?,
                    priority: row.get(9)?,
                    created_at: row.get(10)?,
                    updated_at: row.get(11)?,
                    last_tested_at: row.get(12)?,
                    last_test_latency_ms: row.get(13)?,
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;

        let mut providers = Vec::new();
        for row in rows {
            providers.push(ChineseProvider::try_from(
                row.map_err(|e| AppError::Database(e.to_string()))?,
            )?);
        }
        Ok(providers)
    }

    pub fn update_chinese_provider(
        &self,
        provider_id: &str,
        config: ChineseProviderConfig,
    ) -> Result<ChineseProvider, CommandError> {
        validate_config(&config)?;

        let secret_ref = self
            .chinese_provider_secret_ref(provider_id)?
            .ok_or_else(|| CommandError::new("PROVIDER_NOT_FOUND", "provider not found"))?;

        let now = now_iso();
        let api_key_hash = secret_hash(config.api_key.trim());
        let secret_key_hash = config
            .secret_key
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(secret_hash);

        let mut conn = lock_conn!(self.conn);
        let tx = conn
            .transaction()
            .map_err(|e| AppError::Database(e.to_string()))?;
        tx.execute(
            "UPDATE chinese_provider_secrets
             SET api_key = ?1, secret_key = ?2, api_key_hash = ?3, secret_key_hash = ?4,
                 updated_at = ?5
             WHERE secret_ref = ?6",
            params![
                config.api_key.trim(),
                config.secret_key.as_deref().map(str::trim),
                api_key_hash,
                secret_key_hash,
                now,
                secret_ref
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        tx.execute(
            "UPDATE chinese_providers
             SET name = ?1, provider_type = ?2, base_url = ?3, models_json = ?4,
                 default_model = ?5, region = ?6, updated_at = ?7
             WHERE id = ?8",
            params![
                config.name.trim(),
                config.provider_type.as_db(),
                config.base_url.trim(),
                serde_json::to_string(&config.models)
                    .map_err(|e| AppError::Database(format!("failed to serialize models: {e}")))?,
                config.default_model.trim(),
                config.region,
                now,
                provider_id,
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        tx.commit().map_err(|e| AppError::Database(e.to_string()))?;
        drop(conn);

        self.get_chinese_provider(provider_id)?
            .ok_or_else(|| CommandError::new("PROVIDER_NOT_FOUND", "provider not found"))
    }

    pub fn delete_chinese_provider(&self, provider_id: &str) -> Result<(), CommandError> {
        let secret_ref = self
            .chinese_provider_secret_ref(provider_id)?
            .ok_or_else(|| CommandError::new("PROVIDER_NOT_FOUND", "provider not found"))?;

        let mut conn = lock_conn!(self.conn);
        let tx = conn
            .transaction()
            .map_err(|e| AppError::Database(e.to_string()))?;
        tx.execute(
            "DELETE FROM chinese_providers WHERE id = ?1",
            params![provider_id],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        tx.execute(
            "DELETE FROM chinese_provider_secrets WHERE secret_ref = ?1",
            params![secret_ref],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        tx.commit().map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn test_chinese_provider(
        &self,
        provider_id: &str,
    ) -> Result<TestResult, CommandError> {
        let provider = self
            .get_chinese_provider(provider_id)?
            .ok_or_else(|| CommandError::new("PROVIDER_NOT_FOUND", "provider not found"))?;
        let secret_ref = self
            .chinese_provider_secret_ref(provider_id)?
            .ok_or_else(|| CommandError::new("PROVIDER_AUTH_FAILED", "api key unavailable"))?;
        let secret = self
            .get_chinese_provider_secret(&secret_ref)?
            .ok_or_else(|| CommandError::new("PROVIDER_AUTH_FAILED", "api key unavailable"))?;

        let started = Instant::now();
        match probe_openai_compatible_provider(&provider, &secret).await {
            Ok(result) => {
                self.record_chinese_provider_test_result(
                    provider_id,
                    ProviderStatus::Active,
                    result.latency_ms,
                )?;
                Ok(result)
            }
            Err(err) => {
                let latency_ms = started.elapsed().as_millis().min(i64::MAX as u128) as i64;
                let _ = self.record_chinese_provider_test_result(
                    provider_id,
                    ProviderStatus::Error,
                    latency_ms,
                );
                Err(err)
            }
        }
    }

    pub fn sync_chinese_provider_to_proxy(
        &self,
        provider_id: &str,
        app_type: &str,
    ) -> Result<ChineseProviderProxyBinding, CommandError> {
        let app_type = proxy_app_type(app_type)?;
        let provider = self
            .get_chinese_provider(provider_id)?
            .ok_or_else(|| CommandError::new("PROVIDER_NOT_FOUND", "provider not found"))?;
        let secret_ref = self
            .chinese_provider_secret_ref(provider_id)?
            .ok_or_else(|| CommandError::new("PROVIDER_AUTH_FAILED", "api key unavailable"))?;
        let secret = self
            .get_chinese_provider_secret(&secret_ref)?
            .ok_or_else(|| CommandError::new("PROVIDER_AUTH_FAILED", "api key unavailable"))?;

        let proxy_provider = build_chinese_proxy_provider(&provider, &secret, app_type)?;
        self.save_provider(app_type, &proxy_provider)
            .map_err(CommandError::from)?;

        Ok(ChineseProviderProxyBinding {
            provider_id: provider.id,
            app_type: app_type.to_string(),
            proxy_provider_id: proxy_provider.id,
            proxy_provider_name: proxy_provider.name,
            synced_at: millis_to_iso(proxy_provider.created_at),
        })
    }

    pub fn unsync_chinese_provider_from_proxy(
        &self,
        provider_id: &str,
        app_type: &str,
    ) -> Result<(), CommandError> {
        let app_type = proxy_app_type(app_type)?;
        if self.get_chinese_provider(provider_id)?.is_none() {
            return Err(CommandError::new(
                "PROVIDER_NOT_FOUND",
                "provider not found",
            ));
        }

        self.delete_provider(app_type, &proxy_provider_id(provider_id, app_type))
            .map_err(CommandError::from)
    }

    pub fn list_chinese_provider_proxy_bindings(
        &self,
        provider_id: Option<&str>,
    ) -> Result<Vec<ChineseProviderProxyBinding>, CommandError> {
        let mut bindings = Vec::new();
        for app_type in ["claude", "codex"] {
            let providers = self
                .get_all_providers(app_type)
                .map_err(CommandError::from)?;
            for provider in providers.values() {
                if provider.category.as_deref() != Some("chinese_provider") {
                    continue;
                }
                let Some(source_provider_id) = provider_id_from_proxy_id(&provider.id, app_type)
                else {
                    continue;
                };
                if provider_id.is_some_and(|expected| expected != source_provider_id) {
                    continue;
                }
                bindings.push(ChineseProviderProxyBinding {
                    provider_id: source_provider_id,
                    app_type: app_type.to_string(),
                    proxy_provider_id: provider.id.clone(),
                    proxy_provider_name: provider.name.clone(),
                    synced_at: millis_to_iso(provider.created_at),
                });
            }
        }

        bindings.sort_by(|a, b| {
            a.provider_id
                .cmp(&b.provider_id)
                .then_with(|| a.app_type.cmp(&b.app_type))
        });
        Ok(bindings)
    }

    pub async fn chinese_provider_activation_status(
        state: &AppState,
        provider_id: &str,
        app_type: &str,
    ) -> Result<ChineseProviderActivationStatus, CommandError> {
        let app_type = proxy_app_type(app_type)?;
        if state.db.get_chinese_provider(provider_id)?.is_none() {
            return Err(CommandError::new(
                "PROVIDER_NOT_FOUND",
                "provider not found",
            ));
        }

        let proxy_provider_id = proxy_provider_id(provider_id, app_type);
        let proxy_provider = state
            .db
            .get_provider_by_id(&proxy_provider_id, app_type)
            .map_err(CommandError::from)?;
        let current_provider = state
            .db
            .get_current_provider(app_type)
            .map_err(CommandError::from)?;
        let takeover_status = state
            .proxy_service
            .get_takeover_status()
            .await
            .map_err(CommandError::internal)?;
        let is_proxy_running = state.proxy_service.is_running().await;
        let is_takeover_enabled = activation_takeover_enabled(&takeover_status, app_type);
        let is_synced = proxy_provider.is_some();
        let is_current = current_provider.as_deref() == Some(proxy_provider_id.as_str());

        Ok(ChineseProviderActivationStatus {
            provider_id: provider_id.to_string(),
            app_type: app_type.to_string(),
            proxy_provider_id,
            proxy_provider_name: proxy_provider
                .as_ref()
                .map(|provider| provider.name.clone()),
            is_synced,
            is_current,
            is_proxy_running,
            is_takeover_enabled,
            activated: is_synced && is_current && is_proxy_running && is_takeover_enabled,
        })
    }

    pub async fn activate_chinese_provider_proxy(
        state: &AppState,
        provider_id: &str,
        app_type: &str,
    ) -> Result<ChineseProviderActivationStatus, CommandError> {
        let app_type = proxy_app_type(app_type)?;
        let provider = state
            .db
            .get_chinese_provider(provider_id)?
            .ok_or_else(|| CommandError::new("PROVIDER_NOT_FOUND", "provider not found"))?;
        if !provider.provider_type.is_openai_compatible() {
            return Err(CommandError::new(
                "PROVIDER_TEST_UNSUPPORTED",
                "only OpenAI-compatible Chinese providers can be activated for proxy",
            ));
        }

        let binding = state
            .db
            .sync_chinese_provider_to_proxy(provider_id, app_type)?;

        state
            .proxy_service
            .set_takeover_for_app(app_type, true)
            .await
            .map_err(CommandError::internal)?;
        state
            .proxy_service
            .hot_switch_provider(app_type, &binding.proxy_provider_id)
            .await
            .map_err(CommandError::internal)?;

        Self::chinese_provider_activation_status(state, provider_id, app_type).await
    }

    pub async fn deactivate_chinese_provider_proxy(
        state: &AppState,
        provider_id: &str,
        app_type: &str,
    ) -> Result<ChineseProviderActivationStatus, CommandError> {
        let app_type = proxy_app_type(app_type)?;
        if state.db.get_chinese_provider(provider_id)?.is_none() {
            return Err(CommandError::new(
                "PROVIDER_NOT_FOUND",
                "provider not found",
            ));
        }

        state
            .proxy_service
            .set_takeover_for_app(app_type, false)
            .await
            .map_err(CommandError::internal)?;

        Self::chinese_provider_activation_status(state, provider_id, app_type).await
    }

    pub async fn add_chinese_provider_to_failover(
        &self,
        provider_id: &str,
        app_type: &str,
    ) -> Result<ChineseProviderFailoverBinding, CommandError> {
        let app_type = proxy_app_type(app_type)?;
        let provider = self
            .get_chinese_provider(provider_id)?
            .ok_or_else(|| CommandError::new("PROVIDER_NOT_FOUND", "provider not found"))?;
        if !provider.provider_type.is_openai_compatible() {
            return Err(CommandError::new(
                "PROVIDER_TEST_UNSUPPORTED",
                "only OpenAI-compatible Chinese providers can be added to failover",
            ));
        }

        let binding = self.sync_chinese_provider_to_proxy(provider_id, app_type)?;
        self.add_to_failover_queue(app_type, &binding.proxy_provider_id)
            .map_err(CommandError::from)?;

        self.chinese_provider_failover_binding(provider_id, app_type)
            .await
    }

    pub async fn remove_chinese_provider_from_failover(
        &self,
        provider_id: &str,
        app_type: &str,
    ) -> Result<ChineseProviderFailoverBinding, CommandError> {
        let app_type = proxy_app_type(app_type)?;
        if self.get_chinese_provider(provider_id)?.is_none() {
            return Err(CommandError::new(
                "PROVIDER_NOT_FOUND",
                "provider not found",
            ));
        }

        let proxy_provider_id = proxy_provider_id(provider_id, app_type);
        if self
            .get_provider_by_id(&proxy_provider_id, app_type)
            .map_err(CommandError::from)?
            .is_some()
        {
            self.remove_from_failover_queue(app_type, &proxy_provider_id)
                .map_err(CommandError::from)?;
        }

        self.chinese_provider_failover_binding(provider_id, app_type)
            .await
    }

    pub async fn list_chinese_provider_failover_bindings(
        &self,
        provider_id: Option<&str>,
    ) -> Result<Vec<ChineseProviderFailoverBinding>, CommandError> {
        let mut bindings = Vec::new();
        for app_type in ["claude", "codex"] {
            let providers = self
                .get_all_providers(app_type)
                .map_err(CommandError::from)?;
            let auto_failover_enabled = self
                .get_proxy_config_for_app(app_type)
                .await
                .map(|config| config.auto_failover_enabled)
                .map_err(CommandError::from)?;

            for provider in providers.values() {
                if provider.category.as_deref() != Some("chinese_provider") {
                    continue;
                }
                let Some(source_provider_id) = provider_id_from_proxy_id(&provider.id, app_type)
                else {
                    continue;
                };
                if provider_id.is_some_and(|expected| expected != source_provider_id) {
                    continue;
                }

                bindings.push(ChineseProviderFailoverBinding {
                    provider_id: source_provider_id,
                    app_type: app_type.to_string(),
                    proxy_provider_id: provider.id.clone(),
                    proxy_provider_name: provider.name.clone(),
                    in_failover_queue: provider.in_failover_queue,
                    auto_failover_enabled,
                });
            }
        }

        bindings.sort_by(|a, b| {
            a.provider_id
                .cmp(&b.provider_id)
                .then_with(|| a.app_type.cmp(&b.app_type))
        });
        Ok(bindings)
    }

    async fn chinese_provider_failover_binding(
        &self,
        provider_id: &str,
        app_type: &str,
    ) -> Result<ChineseProviderFailoverBinding, CommandError> {
        let proxy_provider_id = proxy_provider_id(provider_id, app_type);
        let proxy_provider = self
            .get_provider_by_id(&proxy_provider_id, app_type)
            .map_err(CommandError::from)?;
        let auto_failover_enabled = self
            .get_proxy_config_for_app(app_type)
            .await
            .map(|config| config.auto_failover_enabled)
            .map_err(CommandError::from)?;

        Ok(ChineseProviderFailoverBinding {
            provider_id: provider_id.to_string(),
            app_type: app_type.to_string(),
            proxy_provider_id,
            proxy_provider_name: proxy_provider
                .as_ref()
                .map(|provider| provider.name.clone())
                .unwrap_or_default(),
            in_failover_queue: proxy_provider
                .as_ref()
                .map(|provider| provider.in_failover_queue)
                .unwrap_or(false),
            auto_failover_enabled,
        })
    }

    fn chinese_provider_secret_ref(&self, provider_id: &str) -> Result<Option<String>, AppError> {
        let conn = lock_conn!(self.conn);
        conn.query_row(
            "SELECT secret_ref FROM chinese_providers WHERE id = ?1",
            params![provider_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| AppError::Database(e.to_string()))
    }

    fn get_chinese_provider_secret(
        &self,
        secret_ref: &str,
    ) -> Result<Option<ChineseProviderSecret>, AppError> {
        let conn = lock_conn!(self.conn);
        conn.query_row(
            "SELECT api_key, secret_key FROM chinese_provider_secrets WHERE secret_ref = ?1",
            params![secret_ref],
            |row| {
                Ok(ChineseProviderSecret {
                    api_key: row.get::<_, String>(0)?.trim().to_string(),
                    secret_key: row
                        .get::<_, Option<String>>(1)?
                        .map(|value| value.trim().to_string())
                        .filter(|value| !value.is_empty()),
                })
            },
        )
        .optional()
        .map(|secret| secret.filter(|value| !value.api_key.is_empty()))
        .map_err(|e| AppError::Database(e.to_string()))
    }

    fn record_chinese_provider_test_result(
        &self,
        provider_id: &str,
        status: ProviderStatus,
        latency_ms: i64,
    ) -> Result<(), AppError> {
        let now = now_iso();
        let conn = lock_conn!(self.conn);
        conn.execute(
            "UPDATE chinese_providers
             SET status = ?1, last_tested_at = ?2, last_test_latency_ms = ?3, updated_at = ?2
             WHERE id = ?4",
            params![status.as_db(), now, latency_ms, provider_id],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use std::env;
    use std::fs;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc::{self, Receiver};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration as StdDuration;
    use tempfile::TempDir;

    fn config(name: &str, api_key: &str) -> ChineseProviderConfig {
        ChineseProviderConfig {
            name: name.to_string(),
            provider_type: ChineseProviderType::Deepseek,
            api_key: api_key.to_string(),
            secret_key: None,
            base_url: "https://api.deepseek.com".to_string(),
            models: vec!["deepseek-chat".to_string()],
            default_model: "deepseek-chat".to_string(),
            region: None,
        }
    }

    fn config_with_type(
        name: &str,
        api_key: &str,
        provider_type: ChineseProviderType,
    ) -> ChineseProviderConfig {
        ChineseProviderConfig {
            provider_type,
            ..config(name, api_key)
        }
    }

    fn config_with_base_url(name: &str, api_key: &str, base_url: String) -> ChineseProviderConfig {
        ChineseProviderConfig {
            base_url,
            ..config(name, api_key)
        }
    }

    fn provider_for_probe(provider_type: ChineseProviderType, base_url: String) -> ChineseProvider {
        ChineseProvider {
            id: "probe".to_string(),
            name: "Probe".to_string(),
            provider_type,
            base_url,
            models: vec!["model-a".to_string()],
            default_model: "model-a".to_string(),
            region: None,
            status: ProviderStatus::Untested,
            is_enabled: true,
            priority: 0,
            created_at: now_iso(),
            updated_at: now_iso(),
            last_tested_at: None,
            last_test_latency_ms: None,
        }
    }

    fn spawn_models_server(status: &'static str, body: &'static str) -> (String, Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind test server");
        let address = listener.local_addr().expect("local addr");
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept request");
            let mut buffer = [0_u8; 4096];
            let read = stream.read(&mut buffer).expect("read request");
            let request = String::from_utf8_lossy(&buffer[..read]).to_string();
            tx.send(request).expect("send request");

            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream
                .write_all(response.as_bytes())
                .expect("write response");
        });
        (format!("http://{address}"), rx)
    }

    struct TempHome {
        #[allow(dead_code)]
        dir: TempDir,
        original_home: Option<String>,
        original_userprofile: Option<String>,
        original_test_home: Option<String>,
    }

    impl TempHome {
        fn new() -> Self {
            let dir = TempDir::new().expect("create temp home");
            let original_home = env::var("HOME").ok();
            let original_userprofile = env::var("USERPROFILE").ok();
            let original_test_home = env::var("CC_SWITCH_TEST_HOME").ok();

            env::set_var("HOME", dir.path());
            env::set_var("USERPROFILE", dir.path());
            env::set_var("CC_SWITCH_TEST_HOME", dir.path());

            Self {
                dir,
                original_home,
                original_userprofile,
                original_test_home,
            }
        }
    }

    impl Drop for TempHome {
        fn drop(&mut self) {
            match &self.original_home {
                Some(value) => env::set_var("HOME", value),
                None => env::remove_var("HOME"),
            }
            match &self.original_userprofile {
                Some(value) => env::set_var("USERPROFILE", value),
                None => env::remove_var("USERPROFILE"),
            }
            match &self.original_test_home {
                Some(value) => env::set_var("CC_SWITCH_TEST_HOME", value),
                None => env::remove_var("CC_SWITCH_TEST_HOME"),
            }
        }
    }

    fn app_state() -> AppState {
        AppState::new(Arc::new(Database::memory().expect("memory db")))
    }

    fn seed_claude_live() {
        let path = crate::config::get_claude_settings_path();
        fs::create_dir_all(path.parent().expect("claude settings parent"))
            .expect("create claude settings dir");
        crate::config::write_json_file(
            &path,
            &json!({
                "env": {
                    "ANTHROPIC_AUTH_TOKEN": "old-live-token",
                    "ANTHROPIC_BASE_URL": "https://api.anthropic.com"
                }
            }),
        )
        .expect("write claude live");
    }

    fn seed_codex_live() {
        let auth_path = crate::codex_config::get_codex_auth_path();
        fs::create_dir_all(auth_path.parent().expect("codex auth parent"))
            .expect("create codex dir");
        crate::config::write_json_file(
            &auth_path,
            &json!({
                "OPENAI_API_KEY": "old-live-key"
            }),
        )
        .expect("write codex auth");
        crate::config::write_text_file(
            &crate::codex_config::get_codex_config_path(),
            r#"model_provider = "openai"
model = "gpt-5"

[model_providers.openai]
name = "OpenAI"
base_url = "https://api.openai.com/v1"
wire_api = "responses"
requires_openai_auth = true
"#,
        )
        .expect("write codex config");
    }

    #[test]
    fn round_trip_hides_api_key_from_provider_table() {
        let db = Database::memory().expect("memory db");
        let provider = db
            .add_chinese_provider(config("DeepSeek", "sk-secret"))
            .expect("add");

        assert_eq!(provider.name, "DeepSeek");
        assert_eq!(provider.priority, 0);

        let conn = db.conn.lock().expect("db lock");
        let secret_ref: String = conn
            .query_row(
                "SELECT secret_ref FROM chinese_providers WHERE id = ?1",
                params![provider.id],
                |row| row.get(0),
            )
            .expect("provider secret ref");
        let api_key_hash: String = conn
            .query_row(
                "SELECT api_key_hash FROM chinese_provider_secrets WHERE secret_ref = ?1",
                params![&secret_ref],
                |row| row.get(0),
            )
            .expect("secret row");
        let api_key: String = conn
            .query_row(
                "SELECT api_key FROM chinese_provider_secrets WHERE secret_ref = ?1",
                params![&secret_ref],
                |row| row.get(0),
            )
            .expect("secret payload row");
        let stored_config: String = conn
            .query_row(
                "SELECT models_json FROM chinese_providers WHERE id = ?1",
                params![provider.id],
                |row| row.get(0),
            )
            .expect("provider row");
        assert!(!stored_config.contains("sk-secret"));
        assert_ne!(api_key_hash, "sk-secret");
        assert!(!api_key_hash.contains("sk-secret"));
        assert_eq!(api_key, "sk-secret");
    }

    #[test]
    fn update_replaces_secret_without_leaking_to_provider_table() {
        let db = Database::memory().expect("memory db");
        let provider = db
            .add_chinese_provider(config("DeepSeek", "sk-old"))
            .expect("add");
        let mut updated_config = config("DeepSeek Updated", "sk-new");
        updated_config.secret_key = Some("secondary-new".to_string());

        let updated = db
            .update_chinese_provider(&provider.id, updated_config)
            .expect("update");

        assert_eq!(updated.id, provider.id);
        assert_chinese_provider_row_excludes_secret(&db, &provider.id, "sk-old");
        assert_chinese_provider_row_excludes_secret(&db, &provider.id, "sk-new");
        assert_chinese_provider_row_excludes_secret(&db, &provider.id, "secondary-new");

        let conn = db.conn.lock().expect("db lock");
        let (api_key, secret_key, api_key_hash, secret_key_hash): (
            String,
            Option<String>,
            String,
            Option<String>,
        ) = conn
            .query_row(
                "SELECT s.api_key, s.secret_key, s.api_key_hash, s.secret_key_hash
                 FROM chinese_provider_secrets s
                 JOIN chinese_providers p ON p.secret_ref = s.secret_ref
                 WHERE p.id = ?1",
                params![provider.id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .expect("secret row");

        assert_eq!(api_key, "sk-new");
        assert_eq!(secret_key.as_deref(), Some("secondary-new"));
        assert_ne!(api_key_hash, "sk-new");
        assert!(!api_key_hash.contains("sk-new"));
        assert!(secret_key_hash
            .as_deref()
            .is_some_and(|hash| !hash.contains("secondary-new")));
    }

    #[test]
    fn list_is_priority_ordered() {
        let db = Database::memory().expect("memory db");
        let first = db
            .add_chinese_provider(config("First", "sk-1"))
            .expect("first");
        let second = db
            .add_chinese_provider(config("Second", "sk-2"))
            .expect("second");

        let providers = db.list_chinese_providers().expect("list");
        assert_eq!(providers[0].id, first.id);
        assert_eq!(providers[1].id, second.id);
    }

    #[test]
    fn delete_missing_returns_not_found() {
        let db = Database::memory().expect("memory db");
        let err = db
            .delete_chinese_provider("missing")
            .expect_err("missing should error");
        assert_eq!(err.code, "PROVIDER_NOT_FOUND");
    }

    #[tokio::test]
    async fn openai_compatible_probe_uses_models_endpoint_and_bearer_auth() {
        for provider_type in [
            ChineseProviderType::Deepseek,
            ChineseProviderType::Moonshot,
            ChineseProviderType::Zhipu,
            ChineseProviderType::Baichuan,
            ChineseProviderType::Minimax,
            ChineseProviderType::Tongyi,
        ] {
            let (base_url, request_rx) =
                spawn_models_server("200 OK", r#"{"data":[{"id":"model-a"}]}"#);
            let provider = provider_for_probe(provider_type, base_url);
            let secret = ChineseProviderSecret {
                api_key: "sk-secret".to_string(),
                secret_key: None,
            };

            let result = probe_openai_compatible_provider(&provider, &secret)
                .await
                .expect("probe succeeds");
            let request = request_rx
                .recv_timeout(StdDuration::from_secs(2))
                .expect("request captured");

            assert!(result.success);
            assert_eq!(result.model, "model-a");
            assert!(request.starts_with("GET /models HTTP/1.1"));
            assert!(request
                .to_ascii_lowercase()
                .contains("authorization: bearer sk-secret"));
        }
    }

    #[tokio::test]
    async fn test_chinese_provider_success_updates_status() {
        let db = Database::memory().expect("memory db");
        let (base_url, _request_rx) =
            spawn_models_server("200 OK", r#"{"data":[{"id":"deepseek-chat"}]}"#);
        let provider = db
            .add_chinese_provider(config_with_base_url("DeepSeek", "sk-secret", base_url))
            .expect("add");

        let result = db
            .test_chinese_provider(&provider.id)
            .await
            .expect("test provider");
        let updated = db
            .get_chinese_provider(&provider.id)
            .expect("get provider")
            .expect("provider exists");

        assert!(result.success);
        assert_eq!(updated.status, ProviderStatus::Active);
        assert!(updated.last_tested_at.is_some());
        assert!(updated.last_test_latency_ms.is_some());
    }

    #[tokio::test]
    async fn test_chinese_provider_auth_failure_updates_only_target() {
        let db = Database::memory().expect("memory db");
        let (base_url, _request_rx) =
            spawn_models_server("401 Unauthorized", r#"{"error":"bad sk-secret"}"#);
        let failed = db
            .add_chinese_provider(config_with_base_url("DeepSeek", "sk-secret", base_url))
            .expect("add failed target");
        let untouched = db
            .add_chinese_provider(config("Moonshot", "sk-other"))
            .expect("add untouched target");

        let err = db
            .test_chinese_provider(&failed.id)
            .await
            .expect_err("auth should fail");
        let failed_after = db
            .get_chinese_provider(&failed.id)
            .expect("get failed")
            .expect("failed provider exists");
        let untouched_after = db
            .get_chinese_provider(&untouched.id)
            .expect("get untouched")
            .expect("untouched provider exists");

        assert_eq!(err.code, "PROVIDER_AUTH_FAILED");
        assert!(!err.message.contains("sk-secret"));
        assert_eq!(failed_after.status, ProviderStatus::Error);
        assert_eq!(untouched_after.status, ProviderStatus::Untested);
    }

    #[test]
    fn sync_openai_compatible_providers_to_claude_proxy() {
        for provider_type in [
            ChineseProviderType::Deepseek,
            ChineseProviderType::Moonshot,
            ChineseProviderType::Zhipu,
            ChineseProviderType::Baichuan,
            ChineseProviderType::Minimax,
            ChineseProviderType::Tongyi,
        ] {
            let db = Database::memory().expect("memory db");
            let provider = db
                .add_chinese_provider(config_with_type(
                    "CN Provider",
                    "sk-secret",
                    provider_type.clone(),
                ))
                .expect("add");

            let binding = db
                .sync_chinese_provider_to_proxy(&provider.id, "claude")
                .expect("sync claude");
            let proxy = db
                .get_provider_by_id(&binding.proxy_provider_id, "claude")
                .expect("query proxy")
                .expect("proxy provider exists");

            assert_eq!(binding.provider_id, provider.id);
            assert_eq!(binding.app_type, "claude");
            assert_eq!(proxy.category.as_deref(), Some("chinese_provider"));
            assert_eq!(
                proxy
                    .settings_config
                    .pointer("/env/ANTHROPIC_AUTH_TOKEN")
                    .and_then(|value| value.as_str()),
                Some("sk-secret")
            );
            assert_eq!(
                proxy
                    .settings_config
                    .pointer("/env/ANTHROPIC_BASE_URL")
                    .and_then(|value| value.as_str()),
                Some("https://api.deepseek.com")
            );
            assert_eq!(
                proxy
                    .settings_config
                    .pointer("/env/ANTHROPIC_MODEL")
                    .and_then(|value| value.as_str()),
                Some("deepseek-chat")
            );
            assert_eq!(
                proxy
                    .meta
                    .as_ref()
                    .and_then(|meta| meta.api_format.as_deref()),
                Some("openai_chat")
            );
            assert_eq!(
                proxy
                    .meta
                    .as_ref()
                    .and_then(|meta| meta.provider_type.as_deref()),
                Some("chinese_provider")
            );
            assert!(db
                .get_current_provider("claude")
                .expect("current")
                .is_none());
        }
    }

    #[test]
    fn sync_openai_compatible_providers_to_codex_proxy() {
        for provider_type in [
            ChineseProviderType::Deepseek,
            ChineseProviderType::Moonshot,
            ChineseProviderType::Zhipu,
            ChineseProviderType::Baichuan,
            ChineseProviderType::Minimax,
            ChineseProviderType::Tongyi,
        ] {
            let db = Database::memory().expect("memory db");
            let provider = db
                .add_chinese_provider(config_with_type("CN Provider", "sk-secret", provider_type))
                .expect("add");

            let binding = db
                .sync_chinese_provider_to_proxy(&provider.id, "codex")
                .expect("sync codex");
            let proxy = db
                .get_provider_by_id(&binding.proxy_provider_id, "codex")
                .expect("query proxy")
                .expect("proxy provider exists");
            let config_toml = proxy
                .settings_config
                .get("config")
                .and_then(|value| value.as_str())
                .expect("codex config");

            assert_eq!(binding.provider_id, provider.id);
            assert_eq!(binding.app_type, "codex");
            assert_eq!(
                proxy
                    .settings_config
                    .pointer("/auth/OPENAI_API_KEY")
                    .and_then(|value| value.as_str()),
                Some("sk-secret")
            );
            assert!(config_toml.contains("wire_api = \"chat\""));
            assert!(config_toml.contains("base_url = \"https://api.deepseek.com\""));
            assert!(db.get_current_provider("codex").expect("current").is_none());
        }
    }

    #[test]
    fn repeated_sync_upserts_single_proxy_provider() {
        let db = Database::memory().expect("memory db");
        let provider = db
            .add_chinese_provider(config("DeepSeek", "sk-secret"))
            .expect("add");

        let first = db
            .sync_chinese_provider_to_proxy(&provider.id, "claude")
            .expect("first sync");
        let second = db
            .sync_chinese_provider_to_proxy(&provider.id, "claude")
            .expect("second sync");
        let all = db.get_all_providers("claude").expect("all providers");

        assert_eq!(first.proxy_provider_id, second.proxy_provider_id);
        assert_eq!(all.len(), 1);
    }

    #[test]
    fn sync_does_not_switch_current_provider_or_join_failover() {
        for app_type in ["claude", "codex"] {
            let db = Database::memory().expect("memory db");
            let provider = db
                .add_chinese_provider(config("DeepSeek", "sk-secret"))
                .expect("add");

            let binding = db
                .sync_chinese_provider_to_proxy(&provider.id, app_type)
                .expect("sync");
            let proxy = db
                .get_provider_by_id(&binding.proxy_provider_id, app_type)
                .expect("query proxy")
                .expect("proxy provider exists");
            let queue = db.get_failover_queue(app_type).expect("queue");

            assert!(db
                .get_current_provider(app_type)
                .expect("current")
                .is_none());
            assert!(!proxy.in_failover_queue);
            assert!(queue.is_empty());
        }
    }

    #[test]
    fn unsync_removes_only_proxy_provider() {
        let db = Database::memory().expect("memory db");
        let provider = db
            .add_chinese_provider(config("DeepSeek", "sk-secret"))
            .expect("add");
        let binding = db
            .sync_chinese_provider_to_proxy(&provider.id, "codex")
            .expect("sync");

        db.unsync_chinese_provider_from_proxy(&provider.id, "codex")
            .expect("unsync");

        assert!(db
            .get_provider_by_id(&binding.proxy_provider_id, "codex")
            .expect("query proxy")
            .is_none());
        assert!(db
            .get_chinese_provider(&provider.id)
            .expect("query chinese")
            .is_some());
    }

    #[test]
    fn list_proxy_bindings_filters_by_provider_id() {
        let db = Database::memory().expect("memory db");
        let first = db
            .add_chinese_provider(config("First", "sk-1"))
            .expect("first");
        let second = db
            .add_chinese_provider(config("Second", "sk-2"))
            .expect("second");
        db.sync_chinese_provider_to_proxy(&first.id, "claude")
            .expect("sync first claude");
        db.sync_chinese_provider_to_proxy(&first.id, "codex")
            .expect("sync first codex");
        db.sync_chinese_provider_to_proxy(&second.id, "claude")
            .expect("sync second claude");

        let first_bindings = db
            .list_chinese_provider_proxy_bindings(Some(&first.id))
            .expect("list first");
        let all_bindings = db
            .list_chinese_provider_proxy_bindings(None)
            .expect("list all");

        assert_eq!(first_bindings.len(), 2);
        assert!(first_bindings
            .iter()
            .all(|binding| binding.provider_id == first.id));
        assert_eq!(all_bindings.len(), 3);
    }

    #[tokio::test]
    async fn add_openai_compatible_providers_to_claude_failover() {
        for provider_type in [
            ChineseProviderType::Deepseek,
            ChineseProviderType::Moonshot,
            ChineseProviderType::Zhipu,
            ChineseProviderType::Baichuan,
            ChineseProviderType::Minimax,
            ChineseProviderType::Tongyi,
        ] {
            let db = Database::memory().expect("memory db");
            let provider = db
                .add_chinese_provider(config_with_type("CN Provider", "sk-secret", provider_type))
                .expect("add");

            let binding = db
                .add_chinese_provider_to_failover(&provider.id, "claude")
                .await
                .expect("add failover");
            let queue = db.get_failover_queue("claude").expect("failover queue");

            assert_eq!(binding.provider_id, provider.id);
            assert_eq!(binding.app_type, "claude");
            assert!(binding.in_failover_queue);
            assert!(!binding.auto_failover_enabled);
            assert_eq!(queue.len(), 1);
            assert_eq!(queue[0].provider_id, binding.proxy_provider_id);
        }
    }

    #[tokio::test]
    async fn add_openai_compatible_providers_to_codex_failover() {
        for provider_type in [
            ChineseProviderType::Deepseek,
            ChineseProviderType::Moonshot,
            ChineseProviderType::Zhipu,
            ChineseProviderType::Baichuan,
            ChineseProviderType::Minimax,
            ChineseProviderType::Tongyi,
        ] {
            let db = Database::memory().expect("memory db");
            let provider = db
                .add_chinese_provider(config_with_type("CN Provider", "sk-secret", provider_type))
                .expect("add");

            let binding = db
                .add_chinese_provider_to_failover(&provider.id, "codex")
                .await
                .expect("add failover");
            let queue = db.get_failover_queue("codex").expect("failover queue");

            assert_eq!(binding.provider_id, provider.id);
            assert_eq!(binding.app_type, "codex");
            assert!(binding.in_failover_queue);
            assert_eq!(queue.len(), 1);
            assert_eq!(queue[0].provider_id, binding.proxy_provider_id);
        }
    }

    #[tokio::test]
    async fn repeated_failover_add_upserts_single_proxy_and_preserves_queue() {
        let db = Database::memory().expect("memory db");
        let provider = db
            .add_chinese_provider(config("DeepSeek", "sk-secret"))
            .expect("add");

        let first = db
            .add_chinese_provider_to_failover(&provider.id, "claude")
            .await
            .expect("first add");
        let second = db
            .add_chinese_provider_to_failover(&provider.id, "claude")
            .await
            .expect("second add");
        let all = db.get_all_providers("claude").expect("all providers");
        let queue = db.get_failover_queue("claude").expect("queue");

        assert_eq!(first.proxy_provider_id, second.proxy_provider_id);
        assert_eq!(all.len(), 1);
        assert_eq!(queue.len(), 1);
        assert_eq!(queue[0].provider_id, first.proxy_provider_id);
    }

    #[tokio::test]
    async fn remove_failover_keeps_chinese_and_proxy_providers() {
        let db = Database::memory().expect("memory db");
        let provider = db
            .add_chinese_provider(config("DeepSeek", "sk-secret"))
            .expect("add");
        let added = db
            .add_chinese_provider_to_failover(&provider.id, "codex")
            .await
            .expect("add failover");

        let removed = db
            .remove_chinese_provider_from_failover(&provider.id, "codex")
            .await
            .expect("remove failover");
        let queue = db.get_failover_queue("codex").expect("queue");

        assert!(!removed.in_failover_queue);
        assert!(queue.is_empty());
        assert!(db
            .get_chinese_provider(&provider.id)
            .expect("query chinese")
            .is_some());
        assert!(db
            .get_provider_by_id(&added.proxy_provider_id, "codex")
            .expect("query proxy")
            .is_some());
    }

    #[tokio::test]
    async fn list_failover_bindings_reports_queue_and_auto_failover_state() {
        let db = Database::memory().expect("memory db");
        let first = db
            .add_chinese_provider(config("First", "sk-1"))
            .expect("first");
        let second = db
            .add_chinese_provider(config("Second", "sk-2"))
            .expect("second");
        db.add_chinese_provider_to_failover(&first.id, "claude")
            .await
            .expect("first claude failover");
        db.sync_chinese_provider_to_proxy(&first.id, "codex")
            .expect("first codex sync");
        db.add_chinese_provider_to_failover(&second.id, "claude")
            .await
            .expect("second claude failover");

        let mut config = db
            .get_proxy_config_for_app("claude")
            .await
            .expect("proxy config");
        config.auto_failover_enabled = true;
        db.update_proxy_config_for_app(config)
            .await
            .expect("enable auto failover");

        let first_bindings = db
            .list_chinese_provider_failover_bindings(Some(&first.id))
            .await
            .expect("list first");
        let all_bindings = db
            .list_chinese_provider_failover_bindings(None)
            .await
            .expect("list all");

        assert_eq!(first_bindings.len(), 2);
        assert!(first_bindings.iter().any(|binding| {
            binding.app_type == "claude"
                && binding.in_failover_queue
                && binding.auto_failover_enabled
        }));
        assert!(first_bindings.iter().any(|binding| {
            binding.app_type == "codex"
                && !binding.in_failover_queue
                && !binding.auto_failover_enabled
        }));
        assert_eq!(all_bindings.len(), 3);
    }

    #[tokio::test]
    async fn unsupported_failover_binding_returns_stable_errors() {
        let db = Database::memory().expect("memory db");
        let baidu = db
            .add_chinese_provider(config_with_type(
                "Baidu",
                "sk-baidu",
                ChineseProviderType::BaiduErnie,
            ))
            .expect("add baidu");
        let spark = db
            .add_chinese_provider(config_with_type(
                "Spark",
                "sk-spark",
                ChineseProviderType::IflytekSpark,
            ))
            .expect("add spark");
        let deepseek = db
            .add_chinese_provider(config("DeepSeek", "sk-secret"))
            .expect("add deepseek");

        let unsupported_baidu = db
            .add_chinese_provider_to_failover(&baidu.id, "claude")
            .await
            .expect_err("baidu unsupported");
        let unsupported_spark = db
            .add_chinese_provider_to_failover(&spark.id, "codex")
            .await
            .expect_err("spark unsupported");
        let unsupported_app = db
            .add_chinese_provider_to_failover(&deepseek.id, "gemini")
            .await
            .expect_err("gemini unsupported");

        assert_eq!(unsupported_baidu.code, "PROVIDER_TEST_UNSUPPORTED");
        assert_eq!(unsupported_spark.code, "PROVIDER_TEST_UNSUPPORTED");
        assert_eq!(unsupported_app.code, "PROXY_BINDING_UNSUPPORTED");
    }

    #[test]
    fn unsupported_proxy_binding_returns_stable_errors() {
        let db = Database::memory().expect("memory db");
        let baidu = db
            .add_chinese_provider(config_with_type(
                "Baidu",
                "sk-baidu",
                ChineseProviderType::BaiduErnie,
            ))
            .expect("add baidu");
        let deepseek = db
            .add_chinese_provider(config("DeepSeek", "sk-secret"))
            .expect("add deepseek");

        let unsupported_provider = db
            .sync_chinese_provider_to_proxy(&baidu.id, "claude")
            .expect_err("baidu unsupported");
        let unsupported_app = db
            .sync_chinese_provider_to_proxy(&deepseek.id, "gemini")
            .expect_err("gemini unsupported");

        assert_eq!(unsupported_provider.code, "PROVIDER_TEST_UNSUPPORTED");
        assert_eq!(unsupported_app.code, "PROXY_BINDING_UNSUPPORTED");
    }

    #[tokio::test]
    #[serial]
    async fn activate_claude_sets_current_and_takes_over_live_config() {
        let _home = TempHome::new();
        crate::settings::reload_settings().expect("reload settings");
        seed_claude_live();
        let state = app_state();
        let provider = state
            .db
            .add_chinese_provider(config("DeepSeek", "sk-cn-secret"))
            .expect("add provider");

        let status = Database::activate_chinese_provider_proxy(&state, &provider.id, "claude")
            .await
            .expect("activate claude");
        let second = Database::activate_chinese_provider_proxy(&state, &provider.id, "claude")
            .await
            .expect("activate claude again");
        let live: serde_json::Value =
            crate::config::read_json_file(&crate::config::get_claude_settings_path())
                .expect("read claude live");
        let proxy = state
            .db
            .get_provider_by_id(&status.proxy_provider_id, "claude")
            .expect("query proxy provider")
            .expect("proxy provider exists");
        let proxy_providers = state.db.get_all_providers("claude").expect("list proxies");

        assert!(status.activated);
        assert!(status.is_synced);
        assert!(status.is_current);
        assert!(status.is_proxy_running);
        assert!(status.is_takeover_enabled);
        assert_eq!(second.proxy_provider_id, status.proxy_provider_id);
        assert_eq!(proxy_providers.len(), 1);
        assert_eq!(
            state
                .db
                .get_current_provider("claude")
                .expect("current provider")
                .as_deref(),
            Some(status.proxy_provider_id.as_str())
        );
        assert_eq!(
            live.pointer("/env/ANTHROPIC_AUTH_TOKEN")
                .and_then(|value| value.as_str()),
            Some("PROXY_MANAGED")
        );
        assert!(live
            .pointer("/env/ANTHROPIC_BASE_URL")
            .and_then(|value| value.as_str())
            .is_some_and(|value| value.starts_with("http://127.0.0.1:")));
        assert!(!live.to_string().contains("sk-cn-secret"));
        assert_eq!(
            proxy
                .settings_config
                .pointer("/env/ANTHROPIC_AUTH_TOKEN")
                .and_then(|value| value.as_str()),
            Some("sk-cn-secret")
        );
        assert_chinese_provider_row_excludes_secret(&state.db, &provider.id, "sk-cn-secret");

        let after_deactivate =
            Database::deactivate_chinese_provider_proxy(&state, &provider.id, "claude")
                .await
                .expect("deactivate claude");
        assert!(!after_deactivate.activated);
        assert!(state
            .db
            .get_chinese_provider(&provider.id)
            .expect("query chinese provider")
            .is_some());
        assert!(state
            .db
            .get_provider_by_id(&status.proxy_provider_id, "claude")
            .expect("query proxy provider after deactivate")
            .is_some());
    }

    #[tokio::test]
    #[serial]
    async fn activate_does_not_join_or_enable_failover() {
        let _home = TempHome::new();
        crate::settings::reload_settings().expect("reload settings");
        seed_claude_live();
        let state = app_state();
        let provider = state
            .db
            .add_chinese_provider(config("DeepSeek", "sk-cn-secret"))
            .expect("add provider");

        let status = Database::activate_chinese_provider_proxy(&state, &provider.id, "claude")
            .await
            .expect("activate claude");
        let queue = state.db.get_failover_queue("claude").expect("queue");
        let proxy = state
            .db
            .get_provider_by_id(&status.proxy_provider_id, "claude")
            .expect("query proxy provider")
            .expect("proxy provider exists");
        let proxy_config = state
            .db
            .get_proxy_config_for_app("claude")
            .await
            .expect("proxy config");

        assert!(status.activated);
        assert!(queue.is_empty());
        assert!(!proxy.in_failover_queue);
        assert!(!proxy_config.auto_failover_enabled);
    }

    #[tokio::test]
    #[serial]
    async fn activate_codex_sets_current_without_leaking_secret_to_live_config() {
        let _home = TempHome::new();
        crate::settings::reload_settings().expect("reload settings");
        seed_codex_live();
        let state = app_state();
        let provider = state
            .db
            .add_chinese_provider(config("DeepSeek", "sk-cn-secret"))
            .expect("add provider");

        let status = Database::activate_chinese_provider_proxy(&state, &provider.id, "codex")
            .await
            .expect("activate codex");
        let live_auth: serde_json::Value =
            crate::config::read_json_file(&crate::codex_config::get_codex_auth_path())
                .expect("read codex auth");
        let live_config = fs::read_to_string(crate::codex_config::get_codex_config_path())
            .expect("read codex config");
        let proxy = state
            .db
            .get_provider_by_id(&status.proxy_provider_id, "codex")
            .expect("query proxy provider")
            .expect("proxy provider exists");

        assert!(status.activated);
        assert_eq!(
            state
                .db
                .get_current_provider("codex")
                .expect("current provider")
                .as_deref(),
            Some(status.proxy_provider_id.as_str())
        );
        assert_eq!(
            live_auth
                .get("OPENAI_API_KEY")
                .and_then(|value| value.as_str()),
            Some("PROXY_MANAGED")
        );
        assert!(live_config.contains("http://127.0.0.1:"));
        assert!(!live_auth.to_string().contains("sk-cn-secret"));
        assert!(!live_config.contains("sk-cn-secret"));
        assert_eq!(
            proxy
                .settings_config
                .pointer("/auth/OPENAI_API_KEY")
                .and_then(|value| value.as_str()),
            Some("sk-cn-secret")
        );
        assert_chinese_provider_row_excludes_secret(&state.db, &provider.id, "sk-cn-secret");

        let after_deactivate =
            Database::deactivate_chinese_provider_proxy(&state, &provider.id, "codex")
                .await
                .expect("deactivate codex");
        assert!(!after_deactivate.activated);
        assert!(state
            .db
            .get_chinese_provider(&provider.id)
            .expect("query chinese provider")
            .is_some());
    }

    #[tokio::test]
    #[serial]
    async fn activate_rejects_unsupported_provider_and_app() {
        let _home = TempHome::new();
        crate::settings::reload_settings().expect("reload settings");
        seed_claude_live();
        let state = app_state();
        let baidu = state
            .db
            .add_chinese_provider(config_with_type(
                "Baidu",
                "sk-baidu",
                ChineseProviderType::BaiduErnie,
            ))
            .expect("add baidu");
        let deepseek = state
            .db
            .add_chinese_provider(config("DeepSeek", "sk-secret"))
            .expect("add deepseek");

        let unsupported_provider =
            Database::activate_chinese_provider_proxy(&state, &baidu.id, "claude")
                .await
                .expect_err("baidu unsupported");
        let unsupported_app =
            Database::activate_chinese_provider_proxy(&state, &deepseek.id, "gemini")
                .await
                .expect_err("gemini unsupported");

        assert_eq!(unsupported_provider.code, "PROVIDER_TEST_UNSUPPORTED");
        assert_eq!(unsupported_app.code, "PROXY_BINDING_UNSUPPORTED");
    }

    fn assert_chinese_provider_row_excludes_secret(db: &Database, provider_id: &str, secret: &str) {
        let conn = db.conn.lock().expect("db lock");
        let row_payload: String = conn
            .query_row(
                "SELECT id || name || provider_type || base_url || models_json || default_model || COALESCE(region, '') || status || is_enabled || priority || created_at || updated_at || COALESCE(last_tested_at, '') || COALESCE(last_test_latency_ms, '') || secret_ref
                 FROM chinese_providers WHERE id = ?1",
                params![provider_id],
                |row| row.get(0),
            )
            .expect("provider row payload");

        assert!(!row_payload.contains(secret));
    }
}
