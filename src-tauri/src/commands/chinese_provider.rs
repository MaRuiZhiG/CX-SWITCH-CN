use tauri::State;

use crate::chinese_provider::{
    ChineseProvider, ChineseProviderActivationStatus, ChineseProviderConfig,
    ChineseProviderFailoverBinding, ChineseProviderProxyBinding, CommandError, TestResult,
};
use crate::store::AppState;

#[tauri::command]
pub fn add_chinese_provider(
    state: State<'_, AppState>,
    config: ChineseProviderConfig,
) -> Result<ChineseProvider, CommandError> {
    state.db.add_chinese_provider(config)
}

#[allow(non_snake_case)]
#[tauri::command]
pub fn get_chinese_provider(
    state: State<'_, AppState>,
    providerId: String,
) -> Result<ChineseProvider, CommandError> {
    state
        .db
        .get_chinese_provider(&providerId)
        .map_err(CommandError::from)?
        .ok_or_else(|| CommandError::new("PROVIDER_NOT_FOUND", "供应商不存在"))
}

#[allow(non_snake_case)]
#[tauri::command]
pub fn update_chinese_provider(
    state: State<'_, AppState>,
    providerId: String,
    config: ChineseProviderConfig,
) -> Result<ChineseProvider, CommandError> {
    state.db.update_chinese_provider(&providerId, config)
}

#[allow(non_snake_case)]
#[tauri::command]
pub fn delete_chinese_provider(
    state: State<'_, AppState>,
    providerId: String,
) -> Result<(), CommandError> {
    state.db.delete_chinese_provider(&providerId)
}

#[tauri::command]
pub fn list_chinese_providers(
    state: State<'_, AppState>,
) -> Result<Vec<ChineseProvider>, CommandError> {
    state
        .db
        .list_chinese_providers()
        .map_err(CommandError::from)
}

#[allow(non_snake_case)]
#[tauri::command]
pub async fn test_chinese_provider(
    state: State<'_, AppState>,
    providerId: String,
) -> Result<TestResult, CommandError> {
    state.db.test_chinese_provider(&providerId).await
}

#[allow(non_snake_case)]
#[tauri::command]
pub fn sync_chinese_provider_to_proxy(
    state: State<'_, AppState>,
    providerId: String,
    appType: String,
) -> Result<ChineseProviderProxyBinding, CommandError> {
    state
        .db
        .sync_chinese_provider_to_proxy(&providerId, &appType)
}

#[allow(non_snake_case)]
#[tauri::command]
pub fn unsync_chinese_provider_from_proxy(
    state: State<'_, AppState>,
    providerId: String,
    appType: String,
) -> Result<(), CommandError> {
    state
        .db
        .unsync_chinese_provider_from_proxy(&providerId, &appType)
}

#[allow(non_snake_case)]
#[tauri::command]
pub fn list_chinese_provider_proxy_bindings(
    state: State<'_, AppState>,
    providerId: Option<String>,
) -> Result<Vec<ChineseProviderProxyBinding>, CommandError> {
    state
        .db
        .list_chinese_provider_proxy_bindings(providerId.as_deref())
}

#[allow(non_snake_case)]
#[tauri::command]
pub async fn activate_chinese_provider_proxy(
    state: State<'_, AppState>,
    providerId: String,
    appType: String,
) -> Result<ChineseProviderActivationStatus, CommandError> {
    crate::Database::activate_chinese_provider_proxy(state.inner(), &providerId, &appType).await
}

#[allow(non_snake_case)]
#[tauri::command]
pub async fn deactivate_chinese_provider_proxy(
    state: State<'_, AppState>,
    providerId: String,
    appType: String,
) -> Result<ChineseProviderActivationStatus, CommandError> {
    crate::Database::deactivate_chinese_provider_proxy(state.inner(), &providerId, &appType).await
}

#[allow(non_snake_case)]
#[tauri::command]
pub async fn get_chinese_provider_activation_status(
    state: State<'_, AppState>,
    providerId: String,
    appType: String,
) -> Result<ChineseProviderActivationStatus, CommandError> {
    crate::Database::chinese_provider_activation_status(state.inner(), &providerId, &appType).await
}

#[allow(non_snake_case)]
#[tauri::command]
pub async fn add_chinese_provider_to_failover(
    state: State<'_, AppState>,
    providerId: String,
    appType: String,
) -> Result<ChineseProviderFailoverBinding, CommandError> {
    state
        .db
        .add_chinese_provider_to_failover(&providerId, &appType)
        .await
}

#[allow(non_snake_case)]
#[tauri::command]
pub async fn remove_chinese_provider_from_failover(
    state: State<'_, AppState>,
    providerId: String,
    appType: String,
) -> Result<ChineseProviderFailoverBinding, CommandError> {
    state
        .db
        .remove_chinese_provider_from_failover(&providerId, &appType)
        .await
}

#[allow(non_snake_case)]
#[tauri::command]
pub async fn list_chinese_provider_failover_bindings(
    state: State<'_, AppState>,
    providerId: Option<String>,
) -> Result<Vec<ChineseProviderFailoverBinding>, CommandError> {
    state
        .db
        .list_chinese_provider_failover_bindings(providerId.as_deref())
        .await
}
