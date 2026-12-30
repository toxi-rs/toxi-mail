//! # Toxi Mail
//!
//! Send email over SMTP from a Toxi app. Build a [`Message`] with text,
//! HTML and attachments, then send it with a [`Mailer`].
//!
//! See the [README](https://github.com/toxi-rs/toxi-mail/blob/main/README.md)
//! for more examples.
//!
//! ```rust,no_run
//! use toxi_mail::{Mailer, Message, SmtpConfig, SmtpTransport};
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let transport = SmtpTransport::from_config(
//!     SmtpConfig::new("smtp.example.com", 587).credentials("user", "pass"),
//! )?;
//!
//! Mailer::new(transport)
//!     .send(
//!         Message::new()
//!             .from("sender@example.com")
//!             .to("recipient@example.com")
//!             .subject("Hello")
//!             .text("Email content"),
//!     )
//!     .await?;
//! # Ok(())
//! # }
//! ```
//!
//! ## The types
//!
//! | Type | What it is |
//! |------|------------|
//! | [`Message`] | Builder for addresses, subject, bodies and attachments. |
//! | [`Attachment`] | A file attached to a message, or shown inline. |
//! | [`SmtpConfig`] | Host, port, login and TLS setting. |
//! | [`SmtpTransport`] | Sends over SMTP. |
//! | [`Transport`] | Trait for your own transport. |
//! | [`Mailer`] | `send` and `verify` over any transport. |
//!
//! ## Good to know
//!
//! - Addresses are `user@host` or `Name <user@host>`.
//! - An attachment with no `content_type` gets one from its filename.
//! - [`SmtpConfig::use_tls`] defaults to `true`: STARTTLS, or implicit
//!   TLS on port 465. `false` is
//!   plain text, for a local development server only.
//! - Nothing is retried or queued. [`Mailer::send`] takes the message by
//!   value, so clone it first if you may retry.
//! - No templates here. Render HTML with `toxi-template` and pass the
//!   string in.
//!
//! ## Checking a message without an SMTP server
//!
//! [`SmtpTransport::try_build`] checks and assembles a message without
//! connecting, so tests need no server:
//!
//! ```rust
//! use toxi_mail::{MailError, Message, SmtpTransport};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let transport = SmtpTransport::new("localhost", 1025)?;
//!
//! let incomplete = Message::new().from("a@example.com").to("b@example.com");
//! let err = transport.try_build(incomplete).unwrap_err();
//! assert!(matches!(err, MailError::MissingField(f) if f == "subject"));
//! # Ok(())
//! # }
//! ```

/// Mailer module for sending emails.
pub mod mailer;
/// Email message builder module
pub mod message;
pub mod transport;
/// Email attachment module
pub mod attachment;

/// Re-export of [`Mailer`]
pub use mailer::Mailer;
/// Re-export of [`Message`]
pub use message::Message;
/// Re-export of [`SmtpTransport`], [`SmtpConfig`] and [`Transport`]
pub use transport::{SmtpTransport, SmtpConfig, Transport};
/// Re-export of [`Attachment`]
pub use attachment::Attachment;

/// What can go wrong.
///
/// A send has two phases, and which one failed says whether anything
/// reached the network.
///
/// **The build**, before any socket is opened: [`MissingField`],
/// [`InvalidAddress`], [`Attachment`], [`EmailBuilder`] and [`Address`].
/// Every one is deterministic. Retrying changes nothing; fix the message.
///
/// **The transport**: [`Transport`] and [`Smtp`]. A connection was
/// attempted, and trying again may work.
///
/// [`MissingField`]: Self::MissingField
/// [`InvalidAddress`]: Self::InvalidAddress
/// [`Attachment`]: Self::Attachment
/// [`EmailBuilder`]: Self::EmailBuilder
/// [`Address`]: Self::Address
/// [`Transport`]: Self::Transport
/// [`Smtp`]: Self::Smtp
#[derive(Debug, thiserror::Error)]
pub enum MailError {
    /// A transport-level failure carried as text.
    ///
    /// What `verify` and transport construction produce. A failure during
    /// an actual send is [`Transport`](Self::Transport), which keeps more.
    #[error("SMTP error: {0}")]
    Smtp(String),

    /// An address that is neither `user@host` nor `Name <user@host>`,
    /// naming the field it was on.
    #[error("Invalid email address: {0}")]
    InvalidAddress(String),

    /// No `from`, no `to`, no `subject`, or neither `text` nor `html`.
    #[error("Missing required field: {0}")]
    MissingField(String),

    /// An attachment's `content_type` is not a valid MIME type.
    #[error("Attachment error: {0}")]
    Attachment(String),

    /// lettre's own SMTP error, from the send itself.
    ///
    /// It distinguishes a permanent rejection from a temporary one, which
    /// is what you want before deciding to retry.
    #[error("Transport error: {0}")]
    Transport(#[from] lettre::transport::smtp::Error),

    /// lettre refused an address at the mailbox stage.
    #[error("Address error: {0}")]
    Address(#[from] lettre::address::AddressError),

    /// lettre refused the assembled message.
    #[error("Email building error: {0}")]
    EmailBuilder(#[from] lettre::error::Error),
}

/// Mail result type alias
pub type Result<T> = std::result::Result<T, MailError>;

/// The README is compiled as a doctest.
#[cfg(doctest)]
mod prose {
    #[doc = include_str!("../README.md")]
    pub struct Readme;
}
