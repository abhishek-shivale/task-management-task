use std::env;
use std::net::SocketAddr;

use crate::error::ConfigError;

#[derive(Debug, Clone)]
pub struct Config {
    pub server_addr: SocketAddr,
    pub database_url: String,
    pub redis_url: String,
    pub frontend_origin: String,
    pub jwt_secret: String,
    pub jwt_expiry_minutes: u64,
    pub otp_secret: String,
    pub otp_expiry_seconds: u64,
    pub dev_mode: bool,
    pub email_provider: String,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub email_from: String,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            server_addr: parse_var("SERVER_ADDR")?,
            database_url: required_var("DATABASE_URL")?,
            redis_url: required_var("REDIS_URL")?,
            frontend_origin: required_var("FRONTEND_ORIGIN")?,
            jwt_secret: required_var("JWT_SECRET")?,
            jwt_expiry_minutes: parse_var("JWT_EXPIRY_MINUTES")?,
            otp_secret: required_var("OTP_SECRET")?,
            otp_expiry_seconds: parse_var("OTP_EXPIRY_SECONDS")?,
            dev_mode: parse_var("DEV_MODE")?,
            email_provider: required_var("EMAIL_PROVIDER")?,
            smtp_host: required_var("SMTP_HOST")?,
            smtp_port: parse_var("SMTP_PORT")?,
            email_from: required_var("EMAIL_FROM")?,
        })
    }
}

fn required_var(name: &'static str) -> Result<String, ConfigError> {
    let val = env::var(name).map_err(|_| ConfigError::MissingVar(name))?;
    if val.trim().is_empty() {
        return Err(ConfigError::InvalidVar {
            name,
            reason: "value must not be empty".to_string(),
        });
    }
    Ok(val)
}

fn parse_var<T>(name: &'static str) -> Result<T, ConfigError>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    let raw = required_var(name)?;
    raw.parse::<T>().map_err(|err| ConfigError::InvalidVar {
        name,
        reason: err.to_string(),
    })
}
