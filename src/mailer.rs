//! [`Mailer`], the thing you call `send` on.

use crate::{Result, transport::Transport, Message};

/// `send` and `verify` over any [`Transport`].
///
/// ```rust,no_run
/// use toxi_mail::{Mailer, Message, SmtpConfig, SmtpTransport};
///
/// # #[tokio::main]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let mailer = Mailer::new(SmtpTransport::from_config(
///     SmtpConfig::new("smtp.example.com", 587).credentials("user", "pass"),
/// )?);
///
/// // Worth doing once at startup, so a misconfigured relay fails there
/// // rather than on the first password reset.
/// mailer.verify().await?;
///
/// mailer
///     .send(
///         Message::new()
///             .from("noreply@example.com")
///             .to("alice@example.com")
///             .subject("Welcome")
///             .text("Hello, Alice."),
///     )
///     .await?;
/// # Ok(())
/// # }
/// ```
///
/// It takes the transport by value and does not lend it back, so a
/// transport you want to inspect afterwards, such as a test double,
/// should share its state through an `Arc` you keep a clone of.
///
/// Nothing here retries or queues. A failed send is a failed send.
pub struct Mailer<T: Transport> {
    transport: T,
}

impl<T: Transport> Mailer<T> {
    /// Create a new mailer with the given transport
    pub fn new(transport: T) -> Self {
        Self { transport }
    }

    /// Validate, assemble and deliver one message.
    ///
    /// Two phases, and the error says which failed. Before any socket is
    /// opened: [`MissingField`](crate::MailError::MissingField),
    /// [`InvalidAddress`](crate::MailError::InvalidAddress),
    /// [`Attachment`](crate::MailError::Attachment) and the two lettre
    /// build errors, all deterministic, so retrying changes nothing.
    /// After: [`Transport`](crate::MailError::Transport), which may be
    /// worth another go.
    ///
    /// One send is one SMTP transaction and it is all or nothing: if the
    /// server rejects one recipient of five, the call errors and the
    /// return value does not say which were accepted. Send once per
    /// recipient if you need to know.
    ///
    /// The message is taken by value and is not handed back on an error.
    /// [`Message`] is `Clone`; clone it first if you mean to retry.
    pub async fn send_mail(&self, message: Message) -> Result<()> {
        self.transport.send(message).await
    }

    /// Alias for `send_mail` for a more concise API.
    pub async fn send(&self, message: Message) -> Result<()> {
        self.send_mail(message).await
    }

    /// Check the transport works, without sending anything.
    pub async fn verify(&self) -> Result<()> {
        self.transport.verify().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::SmtpTransport;

    #[tokio::test]
    #[ignore] // Requires SMTP server
    async fn test_send_email() {
        let transport = SmtpTransport::new("localhost", 1025).unwrap();
        let mailer = Mailer::new(transport);

        let message = Message::new()
            .from("sender@example.com")
            .to("recipient@example.com")
            .subject("Test Email")
            .text("Hello, World!");

        mailer.send_mail(message).await.unwrap();
    }
}
