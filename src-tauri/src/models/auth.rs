use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserInfo {
    pub id: i64,
    pub username: String,
    pub full_name: String,
    pub role: String,
    pub is_active: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginInput {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePasswordInput {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfileInput {
    pub full_name: String,
    pub username: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpdSettings {
    pub opd_name: String,
    pub opd_short_name: String,
    pub address: String,
    pub city: String,
    pub phone: String,
    pub email: String,
    pub logo_path: Option<String>,
    pub logo_data_url: Option<String>,
    pub signer_name: String,
    pub signer_nip: String,
    pub signer_title: String,
    pub lra_luar_daerah: i64,
    pub lra_dalam_daerah: i64,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateOpdSettingsInput {
    pub opd_name: String,
    pub opd_short_name: String,
    pub address: String,
    pub city: String,
    pub phone: String,
    pub email: String,
    pub signer_name: String,
    pub signer_nip: String,
    pub signer_title: String,
    #[serde(default)]
    pub lra_luar_daerah: i64,
    #[serde(default)]
    pub lra_dalam_daerah: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityLogItem {
    pub id: i64,
    pub user_id: Option<i64>,
    pub username: Option<String>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<i64>,
    pub description: String,
    pub created_at: String,
}
