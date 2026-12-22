use std::{env, str::FromStr};

#[derive(Clone)]
pub struct Config {
    pub port: u16,
    pub database_url: String,
    pub db_max_connections: u32,
    /// Where this server reaches Supabase; may differ from the public URL inside Docker.
    pub supabase_url: String,
    pub supabase_publishable_key: String,
    pub supabase_secret_key: String,
    pub jwt_issuer: String,
    /// Only for projects still on the legacy shared secret. Leave unset when using signing keys.
    pub jwt_legacy_secret: Option<String>,
    pub allowed_origins: Vec<String>,
    /// Shared with the SvelteKit server so its forwarded client address can be trusted.
    pub proxy_secret: String,
    /// Keys the hash used for view de-duplication.
    pub view_hash_secret: String,
    /// Header in which the platform's proxy puts the visitor's address. The proxy must overwrite copies sent by visitors.
    pub client_ip_header: Option<String>,
}

fn required(key: &str) -> Result<String, String> {
    env::var(key).ok().filter(|v| !v.trim().is_empty()).ok_or(format!("{key} must be set"))
}

fn or<T: FromStr>(key: &str, default: T) -> Result<T, String> {
    match env::var(key) {
        Ok(v) if !v.is_empty() => v.parse().map_err(|_| format!("{key} is not valid")),
        _ => Ok(default),
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let supabase_url = required("SUPABASE_URL")?.trim_end_matches('/').to_owned();
        let config = Self {
            port: or("PORT", 8080)?,
            database_url: required("DATABASE_URL")?,
            db_max_connections: or("DB_MAX_CONNECTIONS", 10)?,
            jwt_issuer: or("SUPABASE_JWT_ISSUER", format!("{supabase_url}/auth/v1"))?,
            supabase_url,
            supabase_publishable_key: required("SUPABASE_PUBLISHABLE_KEY")?,
            supabase_secret_key: required("SUPABASE_SECRET_KEY")?,
            jwt_legacy_secret: env::var("SUPABASE_JWT_SECRET").ok().filter(|v| !v.is_empty()),
            allowed_origins: required("ALLOWED_ORIGINS")?.split(',').map(|o| o.trim().to_owned()).collect(),
            proxy_secret: required("PROXY_SECRET")?,
            view_hash_secret: required("VIEW_HASH_SECRET")?,
            client_ip_header: env::var("CLIENT_IP_HEADER").ok().filter(|v| !v.is_empty()),
        };
        if config.proxy_secret.len() < 32 || config.view_hash_secret.len() < 32 {
            return Err("PROXY_SECRET and VIEW_HASH_SECRET must be at least 32 characters".into());
        }
        Ok(config)
    }
}
