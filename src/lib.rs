//! # Toxi Mail
//!
//! An SMTP client. Build a [`Message`], hand it to a [`Mailer`] over an
//! [`SmtpTransport`]. Text, HTML and attachments.
//!
//! The [README] is the tutorial. This page is the map.
//!
//! [README]: https://github.com/toxi-rs/toxi-mail/blob/main/README.md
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
//! ## The pieces
//!
//! | Type | What it is |
//! |------|------------|
//! | [`Message`] | The builder: addresses, subject, bodies, attachments. |
//! | [`Attachment`] | One attached or inline part. |
//! | [`SmtpConfig`] | Host, port, credentials, whether to use TLS. |
//! | [`SmtpTransport`] | The SMTP connection, and the MIME assembly. |
//! | [`transport::Transport`] | The trait [`Mailer`] is generic over. |
//! | [`Mailer`] | `send` and `verify` over any transport. |
//!
//! ## Things that are easy to miss
//!
//! - **Addresses must be a bare `user@host`.** `Alice <a@b.c>` is
//!   [`MailError::InvalidAddress`], on every field.
//! - **An attachment with no `content_type` goes out as
//!   `text/plain`**, whatever the bytes are. Set it, or use
//!   [`Attachment::from_file`], which guesses from the extension.
//! - **Setting only `text` or only `html` still produces a
//!   `multipart/alternative`** wrapping one part.
//! - **[`SmtpConfig::use_tls`] is `true` by default**, meaning STARTTLS.
//!   `false` is plaintext with no certificate check, for a local
//!   development relay only.
//! - **Nothing is retried or queued**, and [`Mailer::send`] takes the
//!   message by value, so clone it first if you mean to try again.
//! - **There are no templates here.** Render with `toxi-template` and
//!   pass the strings in.
//!
//! ## Checking a message without an SMTP server
//!
//! [`SmtpTransport::try_build`] runs validation and MIME assembly and
//! reaches no network, and neither constructor connects, so a throwaway
//! transport is all a test needs:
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
/// SMTP transport module
pub mod transport;
/// Email attachment module
pub mod attachment;

/// Re-export of [`Mailer`]
pub use mailer::Mailer;
/// Re-export of [`Message`]
pub use message::Message;
/// Re-export of [`SmtpTransport`] and [`SmtpConfig`]
pub use transport::{SmtpTransport, SmtpConfig};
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

    /// An address that is not a bare `user@host`, naming the field.
    ///
    /// A display name is not accepted: `Alice <a@b.c>` lands here.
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

/// The README is compiled by `cargo test --doc`, so an example that stops
/// compiling fails the build rather than the reader.
#[cfg(doctest)]
mod prose {
    #[doc = include_str!("../README.md")]
    pub struct Readme;
}
