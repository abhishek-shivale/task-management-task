use lettre::message::Mailbox;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::config::Config;
use crate::error::EmailError;

#[derive(Clone)]
pub struct EmailClient {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
    provider: String,
}

impl EmailClient {
    pub fn from_config(config: &Config) -> Result<Self, EmailError> {
        let from = config.email_from.parse::<Mailbox>().map_err(|err| {
            EmailError::InvalidSenderAddress {
                address: config.email_from.clone(),
                reason: err.to_string(),
            }
        })?;

        let transport = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.smtp_host)
            .port(config.smtp_port)
            .build();

        Ok(Self {
            transport,
            from,
            provider: config.email_provider.clone(),
        })
    }

    pub fn provider(&self) -> &str {
        &self.provider
    }

    pub async fn send_plain_text(
        &self,
        to: &str,
        subject: &str,
        body: &str,
    ) -> Result<(), EmailError> {
        let recipient = to
            .parse::<Mailbox>()
            .map_err(|_| EmailError::InvalidRecipientAddress {
                address: to.to_string(),
            })?;

        let email = Message::builder()
            .from(self.from.clone())
            .to(recipient)
            .subject(subject)
            .body(body.to_string())
            .map_err(|err| EmailError::MessageBuild(err.to_string()))?;

        self.transport
            .send(email)
            .await
            .map_err(|err| EmailError::SmtpDelivery(err.to_string()))?;

        Ok(())
    }
}
