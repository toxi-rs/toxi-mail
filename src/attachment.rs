//! Attached and inline parts.
//!
//! Without an explicit [`content_type`](Attachment::content_type) the part
//! is typed from the filename, and an extension nothing recognises is
//! `application/octet-stream`. [`Attachment::from_file`] makes the same
//! guess and records it on the attachment. Set it by hand when the name
//! does not say what the bytes are.

use std::path::PathBuf;

/// One attached or inline part.
///
/// ```rust
/// use toxi_mail::Attachment;
///
/// # fn main() {
/// let invoice = Attachment::new("invoice.pdf")
///     .content(b"%PDF-1.4 ...".to_vec())
///     .content_type("application/pdf");
/// assert!(!invoice.is_inline());
///
/// // cid:logo in the HTML body renders this one in place.
/// let logo = Attachment::new("logo.png")
///     .content(b"\x89PNG...".to_vec())
///     .content_type("image/png")
///     .inline_with_cid("logo");
/// assert!(logo.is_inline());
/// assert_eq!(logo.content_id(), Some("logo"));
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Attachment {
    pub(crate) filename: String,
    pub(crate) content: Vec<u8>,
    pub(crate) content_type: Option<String>,
    pub(crate) inline: bool,
    pub(crate) content_id: Option<String>,
}

impl Attachment {
    /// Create a new attachment with the given filename
    pub fn new(filename: impl Into<String>) -> Self {
        Self {
            filename: filename.into(),
            content: Vec::new(),
            content_type: None,
            inline: false,
            content_id: None,
        }
    }

    /// Read a file, taking its name and guessing its content type.
    ///
    /// ```rust,no_run
    /// # use toxi_mail::Attachment;
    /// # fn main() -> std::io::Result<()> {
    /// let logo = Attachment::from_file("assets/logo.png")?;
    /// assert_eq!(logo.filename(), "logo.png");
    /// assert_eq!(logo.content_type_ref(), Some("image/png"));
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// The read is **synchronous**, so calling this inside an async task
    /// blocks that worker thread for its duration: wrap it in
    /// `spawn_blocking` for anything large or on a slow disk.
    ///
    /// Returns `std::io::Result`, not [`crate::Result`], since it fails
    /// before any mail exists.
    pub fn from_file(path: impl Into<PathBuf>) -> std::io::Result<Self> {
        let path = path.into();
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("attachment")
            .to_string();

        let content = std::fs::read(&path)?;
        let content_type = mime_guess::from_path(&path).first().map(|m| m.to_string());

        Ok(Self {
            filename,
            content,
            content_type,
            inline: false,
            content_id: None,
        })
    }

    /// Set attachment content
    pub fn content(mut self, content: Vec<u8>) -> Self {
        self.content = content;
        self
    }

    /// Set content type
    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }

    /// Mark it inline, using the filename as the content id.
    ///
    /// [`inline_with_cid`](Self::inline_with_cid) is usually what you
    /// want, since it lets the HTML refer to a short stable name.
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    /// Mark as inline and set content ID used by HTML emails (`cid:<id>`).
    pub fn inline_with_cid(mut self, content_id: impl Into<String>) -> Self {
        self.inline = true;
        self.content_id = Some(content_id.into());
        self
    }

    /// Access attachment filename.
    pub fn filename(&self) -> &str {
        &self.filename
    }

    /// Access attachment content type.
    pub fn content_type_ref(&self) -> Option<&str> {
        self.content_type.as_deref()
    }

    /// Access content ID if present.
    pub fn content_id(&self) -> Option<&str> {
        self.content_id.as_deref()
    }

    /// The bytes, which a transport writing its own MIME needs.
    pub fn content_ref(&self) -> &[u8] {
        &self.content
    }

    /// Check whether attachment is inline.
    pub fn is_inline(&self) -> bool {
        self.inline
    }
}

#[cfg(test)]
mod tests {
    use super::Attachment;

    #[test]
    fn inline_with_cid_sets_expected_fields() {
        let attachment = Attachment::new("logo.png").inline_with_cid("logo-1");
        assert!(attachment.is_inline());
        assert_eq!(attachment.content_id(), Some("logo-1"));
        assert_eq!(attachment.filename(), "logo.png");
    }
}
