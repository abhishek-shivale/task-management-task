use thiserror::Error;

#[derive(Debug, Error)]
pub enum EmailError {
    #[error("Invalid sender email address '{address}': {reason}")]
    InvalidSenderAddress { address: String, reason: String },
    #[error("Invalid recipient email address '{address}'")]
    InvalidRecipientAddress { address: String },
    #[error("Failed to construct email message: {0}")]
    MessageBuild(String),
    #[error("SMTP delivery failed: {0}")]
    SmtpDelivery(String),
}
