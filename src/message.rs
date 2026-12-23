//! The [`Message`] builder.
//!
//! Nothing here touches the network. A message is checked and assembled
//! by the transport, so [`SmtpTransport::try_build`](crate::SmtpTransport::try_build)
//! will tell you whether one is well formed without sending it.

use crate::{Attachment, Result, MailError};
use lettre::message::Mailbox;

/// One email, built up a field at a time.
///
/// ```rust
/// use toxi_mail::{Message, SmtpTransport};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let message = Message::new()
///     .from("noreply@example.com")
///     .reply_to("support@example.com")
///     .to("alice@example.com")
///     .to("bob@example.com")
///     .cc("archive@example.com")
///     .subject("Release notes")
///     .text("Out now.")
///     .html("<p>Out now.</p>");
///
/// // Neither constructor connects, so this is free and reaches nothing.
/// let transport = SmtpTransport::new("localhost", 1025)?;
/// assert!(transport.try_build(message).is_ok());
/// # Ok(())
/// # }
/// ```
///
/// `to`, `cc`, `bcc` and `attach` append; everything else replaces.
///
/// Four things are required: `from`, at least one `to`, `subject`, and at
/// least one of `text` or `html`. Anything missing is
/// [`MailError::MissingField`] naming it.
///
/// **An address is `user@host` or `Name <user@host>`.** Anything else is
/// [`MailError::InvalidAddress`] naming the field it was on.
///
/// Every field has a reader, suffixed `_ref` where the builder already
/// owns the plain name, so a [`Transport`](crate::Transport) of your own
/// can see what it is being asked to send.
///
/// `Clone`, which matters because [`Mailer::send`](crate::Mailer::send)
/// takes the message by value and does not hand it back on an error.
#[derive(Debug, Clone)]
pub struct Message {
    pub(crate) from: Option<String>,
    pub(crate) to: Vec<String>,
    pub(crate) cc: Vec<String>,
    pub(crate) bcc: Vec<String>,
    pub(crate) reply_to: Option<String>,
    pub(crate) subject: Option<String>,
    pub(crate) text: Option<String>,
    pub(crate) html: Option<String>,
    pub(crate) attachments: Vec<Attachment>,
}

impl Message {
    /// Create a new empty email message
    pub fn new() -> Self {
        Self {
            from: None,
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            reply_to: None,
            subject: None,
            text: None,
            html: None,
            attachments: Vec::new(),
        }
    }

    /// Set sender address
    pub fn from(mut self, from: impl Into<String>) -> Self {
        self.from = Some(from.into());
        self
    }

    /// Add recipient
    pub fn to(mut self, to: impl Into<String>) -> Self {
        self.to.push(to.into());
        self
    }

    /// Add CC recipient
    pub fn cc(mut self, cc: impl Into<String>) -> Self {
        self.cc.push(cc.into());
        self
    }

    /// Add BCC recipient
    pub fn bcc(mut self, bcc: impl Into<String>) -> Self {
        self.bcc.push(bcc.into());
        self
    }

    /// Set reply-to address
    pub fn reply_to(mut self, reply_to: impl Into<String>) -> Self {
        self.reply_to = Some(reply_to.into());
        self
    }

    /// Set subject
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    /// The plain text body.
    ///
    /// Set this alongside [`html`](Self::html) on anything you send to
    /// real people: a message with only an HTML body reads as empty in a
    /// text-only client and scores worse with spam filters.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// The HTML body.
    ///
    /// With [`text`](Self::text) set too, the message goes out
    /// `multipart/alternative` with the plain part first. With only one
    /// of the two it is still a `multipart/alternative`, wrapping a
    /// single part.
    pub fn html(mut self, html: impl Into<String>) -> Self {
        self.html = Some(html.into());
        self
    }

    /// Attach a file. Appends, so call it once per attachment.
    ///
    /// Any attachment wraps the whole body in `multipart/mixed`. Every
    /// one is held in memory, so the cost of a send is their sum.
    pub fn attach(mut self, attachment: Attachment) -> Self {
        self.attachments.push(attachment);
        self
    }

    /// The sender.
    pub fn from_ref(&self) -> Option<&str> {
        self.from.as_deref()
    }

    /// Every recipient, in the order they were added.
    pub fn to_ref(&self) -> &[String] {
        &self.to
    }

    /// Every CC recipient.
    pub fn cc_ref(&self) -> &[String] {
        &self.cc
    }

    /// Every BCC recipient.
    pub fn bcc_ref(&self) -> &[String] {
        &self.bcc
    }

    /// The reply-to address.
    pub fn reply_to_ref(&self) -> Option<&str> {
        self.reply_to.as_deref()
    }

    /// The subject.
    pub fn subject_ref(&self) -> Option<&str> {
        self.subject.as_deref()
    }

    /// The plain text body.
    pub fn text_ref(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// The HTML body.
    pub fn html_ref(&self) -> Option<&str> {
        self.html.as_deref()
    }

    /// Every attachment, in the order they were added.
    pub fn attachments(&self) -> &[Attachment] {
        &self.attachments
    }

    /// Validate message
    pub(crate) fn validate(&self) -> Result<()> {
        if self.from.is_none() {
            return Err(MailError::MissingField("from".to_string()));
        }
        if self.to.is_empty() {
            return Err(MailError::MissingField("to".to_string()));
        }
        if self.subject.is_none() {
            return Err(MailError::MissingField("subject".to_string()));
        }
        if self.text.is_none() && self.html.is_none() {
            return Err(MailError::MissingField("text or html".to_string()));
        }

        // As a mailbox, so this accepts exactly what build_email accepts.
        let addresses = self
            .from
            .iter()
            .map(|address| ("from", address))
            .chain(self.to.iter().map(|address| ("to", address)))
            .chain(self.cc.iter().map(|address| ("cc", address)))
            .chain(self.bcc.iter().map(|address| ("bcc", address)))
            .chain(self.reply_to.iter().map(|address| ("reply_to", address)));

        for (field, address) in addresses {
            address
                .parse::<Mailbox>()
                .map_err(|_| MailError::InvalidAddress(format!("{field}: {address}")))?;
        }

        Ok(())
    }
}

impl Default for Message {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::Message;

    #[test]
    fn validate_rejects_bad_recipient() {
        let msg = Message::new()
            .from("sender@example.com")
            .to("bad-address")
            .subject("hello")
            .text("body");
        assert!(msg.validate().is_err());
    }
}
