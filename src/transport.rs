//! The [`Transport`] trait, and the SMTP implementation of it.
//!
//! [`Transport`] is what [`Mailer`](crate::Mailer) is generic over, so a
//! transport of your own, an API-based provider, a file drop, or a test
//! double, works as well as [`SmtpTransport`]. It is re-exported at the
//! crate root: `use toxi_mail::Transport`.
//!
//! [`SmtpTransport`] is also where a [`Message`] is validated and
//! assembled into MIME, which [`SmtpTransport::try_build`] exposes
//! without sending anything.

use crate::{Attachment, Message, Result, MailError};
use async_trait::async_trait;
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Tokio1Executor,
    message::{header::ContentType, Attachment as LettreAttachment, Mailbox, MultiPart, SinglePart},
};
use lettre::transport::smtp::authentication::Credentials;

/// The type one attachment's part goes out as.
///
/// A `content_type` that was set wins. Otherwise the filename decides, and
/// an extension nothing recognises is `application/octet-stream`, which a
/// mail client treats as a file to save rather than as text to show.
fn attachment_content_type(attachment: &Attachment) -> Result<ContentType> {
    if let Some(declared) = attachment.content_type_ref() {
        return ContentType::parse(declared)
            .map_err(|_| MailError::Attachment(format!("Invalid content type: {declared}")));
    }

    let guessed = mime_guess::from_path(attachment.filename())
        .first_or_octet_stream()
        .to_string();

    ContentType::parse(&guessed).map_err(|_| {
        MailError::Attachment(format!("Invalid content type: {guessed}"))
    })
}

/// How a [`Mailer`](crate::Mailer) actually delivers.
///
/// # Writing your own
///
/// [`Message`] has a reader per field, so a transport can take the
/// recipients, the subject and the bodies off the message it is handed
/// and post them wherever it likes. If what you want instead is the
/// assembled MIME, [`SmtpTransport::try_build`] validates and assembles
/// and reaches no network: a throwaway `SmtpTransport` built against
/// `localhost` is a perfectly good renderer and never connects.
///
/// A capturing transport, which is the one most projects want first:
///
/// ```rust
/// use async_trait::async_trait;
/// use std::sync::{Arc, Mutex};
/// use toxi_mail::{Mailer, Message, Result, SmtpTransport, Transport};
///
/// pub struct CapturingTransport {
///     /// Only ever used to turn a Message into bytes. It never connects.
///     renderer: SmtpTransport,
///     sent: Arc<Mutex<Vec<String>>>,
/// }
///
/// #[async_trait]
/// impl Transport for CapturingTransport {
///     async fn send(&self, message: Message) -> Result<()> {
///         // Build first, so a message this accepts is one the real
///         // transport would also have accepted.
///         let email = self.renderer.try_build(message)?;
///         let raw = String::from_utf8_lossy(&email.formatted()).into_owned();
///         self.sent.lock().expect("not poisoned").push(raw);
///         Ok(())
///     }
///
///     async fn verify(&self) -> Result<()> {
///         Ok(())
///     }
/// }
///
/// # #[tokio::main]
/// # async fn main() -> Result<()> {
/// // Keep a handle on the log before the transport moves into the
/// // Mailer: Mailer takes its transport by value and does not lend it back.
/// let sent = Arc::new(Mutex::new(Vec::new()));
/// let mailer = Mailer::new(CapturingTransport {
///     renderer: SmtpTransport::new("localhost", 25)?,
///     sent: sent.clone(),
/// });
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
///
/// let captured = sent.lock().expect("not poisoned");
/// assert!(captured[0].contains("To: alice@example.com"));
/// # Ok(())
/// # }
/// ```
///
/// Three things to match:
///
/// - **Build before anything else.** A transport that accepts a message
///   `SmtpTransport` would have refused makes a test pass that production
///   will not.
/// - **`verify` checks reachability without sending.** `Ok(())` for a
///   transport with nothing to check is fine; sending a probe is not.
/// - **Report a permanent failure differently from a temporary one**, so
///   a caller can tell whether retrying is worth anything.
#[async_trait]
pub trait Transport: Send + Sync {
    /// Validate, assemble and deliver one message.
    ///
    /// Takes the message by value, so an error does not hand it back.
    async fn send(&self, message: Message) -> Result<()>;

    /// Check the transport works, without sending a message.
    async fn verify(&self) -> Result<()>;
}

/// The SMTPS port. With TLS on, this port gets implicit TLS.
const IMPLICIT_TLS_PORT: u16 = 465;

/// Host, port, credentials and whether to use TLS.
///
/// ```rust
/// use toxi_mail::SmtpConfig;
///
/// # fn main() {
/// // TLS is on unless you turn it off.
/// let config = SmtpConfig::new("smtp.example.com", 587).credentials("user", "pass");
/// assert!(config.use_tls);
///
/// // `{:?}` never prints the password.
/// assert!(!format!("{config:?}").contains("pass\""));
/// # }
/// ```
///
/// With TLS on, port 465 connects with TLS from the first byte (implicit
/// TLS, sometimes called SMTPS). Any other port connects in the clear and
/// upgrades with `STARTTLS`.
#[derive(Clone)]
pub struct SmtpConfig {
    /// SMTP server hostname
    pub host: String,
    /// SMTP server port
    pub port: u16,
    /// Optional SMTP username for authentication
    pub username: Option<String>,
    /// Optional SMTP password for authentication
    pub password: Option<String>,
    /// Whether to use TLS for the connection
    pub use_tls: bool,
}

impl std::fmt::Debug for SmtpConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SmtpConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .field("use_tls", &self.use_tls)
            .finish()
    }
}

impl SmtpConfig {
    /// Whether this config connects with implicit TLS: TLS on and port 465.
    pub fn implicit_tls(&self) -> bool {
        self.use_tls && self.port == IMPLICIT_TLS_PORT
    }

    /// Create a new SMTP configuration
    pub fn new(host: impl Into<String>, port: u16) -> Self {
        Self {
            host: host.into(),
            port,
            username: None,
            password: None,
            use_tls: true,
        }
    }

    /// Set SMTP credentials for authentication
    pub fn credentials(mut self, username: impl Into<String>, password: impl Into<String>) -> Self {
        self.username = Some(username.into());
        self.password = Some(password.into());
        self
    }

    /// Whether to use TLS. On by default.
    ///
    /// `true` on port 465 opens the connection with TLS straight away.
    /// On any other port it connects in the clear and upgrades with
    /// `STARTTLS` before authenticating.
    ///
    /// **`false` is plaintext, with no upgrade and no certificate
    /// check**, so credentials cross the wire as they are. It is for a
    /// local `mailhog` or `maildev` on port 1025. Do not point it at
    /// anything else.
    pub fn use_tls(mut self, use_tls: bool) -> Self {
        self.use_tls = use_tls;
        self
    }
}

/// An SMTP connection, and the MIME assembly behind it.
///
/// ```rust
/// use toxi_mail::{SmtpConfig, SmtpTransport};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let transport = SmtpTransport::from_config(
///     SmtpConfig::new("smtp.example.com", 587).credentials("user", "pass"),
/// )?;
/// assert_eq!(transport.config().port, 587);
/// # Ok(())
/// # }
/// ```
///
/// Neither constructor connects. The connection is made on the first
/// [`send`](Transport::send) or [`verify`](Transport::verify), and lettre
/// pools underneath, so build one at startup and keep it rather than
/// constructing one per message.
///
/// This is lettre on rustls, so building the crate needs no OpenSSL and
/// no C toolchain, and certificates come from the operating system store
/// through `rustls-native-certs`. A server offering only ciphers rustls
/// declines fails the handshake rather than falling back.
pub struct SmtpTransport {
    config: SmtpConfig,
    transport: AsyncSmtpTransport<Tokio1Executor>,
}

impl SmtpTransport {
    /// Create a new SMTP transport
    pub fn new(host: impl Into<String>, port: u16) -> Result<Self> {
        let config = SmtpConfig::new(host, port);
        let transport = Self::build_transport(&config)?;
        
        Ok(Self { config, transport })
    }

    /// Create a new SMTP transport from a configuration object
    pub fn from_config(config: SmtpConfig) -> Result<Self> {
        let transport = Self::build_transport(&config)?;
        Ok(Self { config, transport })
    }

    /// Access the active SMTP transport configuration.
    pub fn config(&self) -> &SmtpConfig {
        &self.config
    }

    fn build_transport(config: &SmtpConfig) -> Result<AsyncSmtpTransport<Tokio1Executor>> {
        let mut builder = if config.implicit_tls() {
            AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host)
                .map_err(|e| MailError::Smtp(e.to_string()))?
        } else if config.use_tls {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host)
                .map_err(|e| MailError::Smtp(e.to_string()))?
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.host)
        };

        builder = builder.port(config.port);

        if let (Some(username), Some(password)) = (&config.username, &config.password) {
            builder = builder.credentials(Credentials::new(username.clone(), password.clone()));
        }

        Ok(builder.build())
    }

    fn build_email(&self, message: Message) -> Result<lettre::Message> {
        message.validate()?;

        let from: Mailbox = message.from.as_ref().unwrap().parse()?;
        let to: Vec<Mailbox> = message.to.iter()
            .map(|addr| addr.parse())
            .collect::<std::result::Result<Vec<_>, _>>()?;

        let mut email_builder = lettre::Message::builder()
            .from(from)
            .subject(message.subject.as_ref().unwrap());

        for recipient in to {
            email_builder = email_builder.to(recipient);
        }

        for cc in &message.cc {
            email_builder = email_builder.cc(cc.parse()?);
        }

        for bcc in &message.bcc {
            email_builder = email_builder.bcc(bcc.parse()?);
        }

        if let Some(reply_to) = &message.reply_to {
            email_builder = email_builder.reply_to(reply_to.parse()?);
        }

        // Build body
        let mut body = if let (Some(text), Some(html)) = (&message.text, &message.html) {
            MultiPart::alternative_plain_html(text.clone(), html.clone())
        } else if let Some(html) = &message.html {
            MultiPart::alternative()
                .singlepart(SinglePart::html(html.clone()))
        } else if let Some(text) = &message.text {
            MultiPart::alternative()
                .singlepart(SinglePart::plain(text.clone()))
        } else {
            return Err(MailError::MissingField("text or html".to_string()));
        };

        // Add attachments
        if !message.attachments.is_empty() {
            let mut multipart = MultiPart::mixed().multipart(body);

            for attachment in &message.attachments {
                let content_type = attachment_content_type(attachment)?;

                let part = if attachment.inline {
                    if let Some(cid) = &attachment.content_id {
                        LettreAttachment::new_inline_with_name(cid.clone(), attachment.filename.clone())
                            .body(attachment.content.clone(), content_type)
                    } else {
                        LettreAttachment::new_inline_with_name(
                            attachment.filename.clone(),
                            attachment.filename.clone(),
                        )
                        .body(attachment.content.clone(), content_type)
                    }
                } else {
                    LettreAttachment::new(attachment.filename.clone())
                        .body(attachment.content.clone(), content_type)
                };

                multipart = multipart.singlepart(part);
            }

            body = multipart;
        }

        let email = email_builder.multipart(body)?;
        Ok(email)
    }

    /// Validate and assemble a message, without sending it.
    ///
    /// Everything [`send`](Transport::send) does before it opens a
    /// socket, so it reaches no network and a transport built against
    /// `localhost` is enough:
    ///
    /// ```rust
    /// use toxi_mail::{MailError, Message, SmtpTransport};
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let transport = SmtpTransport::new("localhost", 1025)?;
    ///
    /// let incomplete = Message::new().from("a@example.com").to("b@example.com");
    /// let err = transport.try_build(incomplete).unwrap_err();
    /// assert!(matches!(err, MailError::MissingField(f) if f == "subject"));
    ///
    /// let complete = Message::new()
    ///     .from("a@example.com")
    ///     .to("b@example.com")
    ///     .subject("Hello")
    ///     .text("body");
    /// let email = transport.try_build(complete)?;
    /// let raw = String::from_utf8_lossy(&email.formatted()).into_owned();
    /// assert!(raw.contains("Subject: Hello"));
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// This is also how a [`Transport`] of your own reads a [`Message`],
    /// whose fields are crate-private.
    pub fn try_build(&self, message: Message) -> Result<lettre::Message> {
        self.build_email(message)
    }
}

#[async_trait]
impl Transport for SmtpTransport {
    async fn send(&self, message: Message) -> Result<()> {
        let email = self.build_email(message)?;
        self.transport.send(email).await?;
        Ok(())
    }

    async fn verify(&self) -> Result<()> {
        self.transport.test_connection().await
            .map_err(|e| MailError::Smtp(e.to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::SmtpTransport;
    use crate::{Attachment, Message};

    #[tokio::test]
    async fn build_email_rejects_invalid_attachment_content_type() {
        let transport = SmtpTransport::new("localhost", 1025).expect("transport init");
        let message = Message::new()
            .from("sender@example.com")
            .to("recipient@example.com")
            .subject("subject")
            .text("body")
            .attach(
                Attachment::new("file.bin")
                    .content(vec![1, 2, 3])
                    .content_type("not/a valid mime"),
            );

        let result = transport.build_email(message);
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn try_build_valid_message() {
        let transport = SmtpTransport::new("localhost", 1025).expect("transport init");
        let message = Message::new()
            .from("sender@example.com")
            .to("recipient@example.com")
            .subject("subject")
            .text("body");
        assert!(transport.try_build(message).is_ok());
    }
}
