# toxi-mail

Send email over SMTP from a Toxi app. Build a `Message` with text, HTML and
attachments, then send it with a `Mailer`.

## Install

```toml
[dependencies]
toxi-mail = "4"
```

Through the `toxi` crate, enable the `mail` feature:

```toml
toxi = { version = "4", features = ["mail"] }
```

No OpenSSL needed: TLS uses rustls and the system certificate store.

## Quick start

```rust,no_run
use toxi_mail::{Mailer, Message, SmtpConfig, SmtpTransport};

# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
let transport = SmtpTransport::from_config(
    SmtpConfig::new("smtp.example.com", 587)
        .credentials("user", "pass"),
)?;
let mailer = Mailer::new(transport);

// Optional: check the connection and login at startup.
mailer.verify().await?;

let message = Message::new()
    .from("sender@example.com")
    .to("recipient@example.com")
    .subject("Hello")
    .text("Email content");

mailer.send(message).await?;
# Ok(())
# }
```

A message needs `from`, at least one `to`, a `subject`, and `text` or
`html`. A missing one is `MailError::MissingField` with the field name.

Build the transport once at startup and reuse it. Creating it does not
connect; the connection opens on the first send or `verify`.

## Check a message without a server

`try_build` validates a message and assembles it, without touching the
network. Use it in tests.

```rust
use toxi_mail::{MailError, Message, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let transport = SmtpTransport::new("localhost", 1025)?;

let incomplete = Message::new().from("a@example.com").to("b@example.com");
let err = transport.try_build(incomplete).unwrap_err();
assert!(matches!(err, MailError::MissingField(f) if f == "subject"));

let complete = Message::new()
    .from("a@example.com")
    .to("b@example.com")
    .subject("Hello")
    .text("body");
assert!(transport.try_build(complete).is_ok());
# Ok(())
# }
```

## Recipients

`to`, `cc` and `bcc` add a recipient each time you call them. `from` and
`reply_to` replace the previous value.

```rust
use toxi_mail::{Message, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let message = Message::new()
    .from("noreply@example.com")
    .reply_to("support@example.com")
    .to("alice@example.com")
    .to("bob@example.com")
    .cc("archive@example.com")
    .bcc("audit@example.com")
    .subject("Release notes")
    .text("Out now.");

let transport = SmtpTransport::new("localhost", 1025)?;
assert!(transport.try_build(message).is_ok());
# Ok(())
# }
```

Addresses can be `user@host` or `Name <user@host>`:

```rust
use toxi_mail::{Message, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let transport = SmtpTransport::new("localhost", 1025)?;

let named = Message::new()
    .from("Alice <alice@example.com>")
    .to("Bob <bob@example.com>")
    .subject("Hello")
    .text("body");

let built = transport.try_build(named)?;
let raw = String::from_utf8_lossy(&built.formatted()).into_owned();
assert!(raw.contains("From: Alice <alice@example.com>"));
assert!(raw.contains("To: Bob <bob@example.com>"));
# Ok(())
# }
```

Anything else is `MailError::InvalidAddress`, naming the field and value:

```rust
use toxi_mail::{MailError, Message, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let transport = SmtpTransport::new("localhost", 1025)?;

let bad = Message::new()
    .from("not an address")
    .to("bob@example.com")
    .subject("Hello")
    .text("body");

assert!(matches!(transport.try_build(bad), Err(MailError::InvalidAddress(_))));
# Ok(())
# }
```

## Text and HTML

Set both and the mail client picks the one it can show:

```rust
use toxi_mail::{Message, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let transport = SmtpTransport::new("localhost", 1025)?;

let both = Message::new()
    .from("a@example.com")
    .to("b@example.com")
    .subject("Hello")
    .text("Plain fallback")
    .html("<p>Rich version</p>");

let built = transport.try_build(both)?;
let raw = String::from_utf8_lossy(&built.formatted()).into_owned();
assert!(raw.contains("multipart/alternative"));
assert!(raw.contains("text/plain"));
assert!(raw.contains("text/html"));
# Ok(())
# }
```

Always send a `text` part with `html`. HTML-only mail looks empty in text
clients and is more likely to be marked as spam.

This crate does not render templates. Render your HTML with
`toxi-template` (or anything else) and pass the string to `html`.

## Attachments

```rust
use toxi_mail::{Attachment, Message, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let transport = SmtpTransport::new("localhost", 1025)?;

let message = Message::new()
    .from("a@example.com")
    .to("b@example.com")
    .subject("Your invoice")
    .text("Attached.")
    .html("<p>Attached, and here is the logo: <img src=\"cid:logo\"></p>")
    .attach(
        Attachment::new("invoice.pdf")
            .content(b"%PDF-1.4 ...".to_vec())
            .content_type("application/pdf"),
    )
    .attach(
        Attachment::new("logo.png")
            .content(b"\x89PNG...".to_vec())
            .content_type("image/png")
            .inline_with_cid("logo"),
    );

let built = transport.try_build(message)?;
let raw = String::from_utf8_lossy(&built.formatted()).into_owned();
assert!(raw.contains("multipart/mixed"));
assert!(raw.contains("invoice.pdf"));
# Ok(())
# }
```

- `inline_with_cid("logo")` lets the HTML show the image with
  `<img src="cid:logo">`. `inline()` uses the filename as the id.
- Without `content_type`, the type is guessed from the filename
  (`invoice.pdf` gives `application/pdf`, unknown gives
  `application/octet-stream`).
- An invalid `content_type` is `MailError::Attachment`.

```rust
use toxi_mail::{Attachment, Message, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let transport = SmtpTransport::new("localhost", 1025)?;
let message = Message::new()
    .from("a@example.com")
    .to("b@example.com")
    .subject("Your invoice")
    .text("Attached.")
    .attach(Attachment::new("invoice.pdf").content(b"%PDF-1.4 ...".to_vec()));

let built = transport.try_build(message)?;
let raw = String::from_utf8_lossy(&built.formatted()).into_owned();
assert!(raw.contains("application/pdf"));
# Ok(())
# }
```

Load an attachment from disk with `Attachment::from_file`:

```rust,no_run
use toxi_mail::Attachment;

# fn main() -> std::io::Result<()> {
let logo = Attachment::from_file("assets/logo.png")?;
assert_eq!(logo.filename(), "logo.png");
assert_eq!(logo.content_type_ref(), Some("image/png"));
# Ok(())
# }
```

`from_file` reads the file with blocking I/O. For large files inside async
code, wrap it in `tokio::task::spawn_blocking`. Attachments are held in
memory.

## Connection settings

```rust
use toxi_mail::{SmtpConfig, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
// STARTTLS is on by default.
let config = SmtpConfig::new("smtp.example.com", 587);
assert!(config.use_tls);

let transport = SmtpTransport::from_config(config.credentials("user", "pass"))?;
assert_eq!(transport.config().host, "smtp.example.com");

// For a local dev server such as MailHog on port 1025.
let dev = SmtpTransport::from_config(
    SmtpConfig::new("localhost", 1025).use_tls(false),
)?;
assert!(!dev.config().use_tls);
# Ok(())
# }
```

- `use_tls(true)` (default) on port 587 connects and upgrades with
  STARTTLS before logging in. On port 465 it uses TLS from the first
  byte (implicit TLS).
- `{:?}` on a config shows the password as `<redacted>`, so logging it
  is safe.
- `use_tls(false)` sends everything, including the password, in plain
  text. Use it only for a local development server.

## Errors and retries

Errors from building the message (`MissingField`, `InvalidAddress`,
`Attachment`, `Address`, `EmailBuilder`) happen before anything is sent.
Retrying will not help; fix the message.

Errors from the server are `MailError::Transport` (with lettre's SMTP
error, which tells permanent and temporary failures apart) or
`MailError::Smtp`.

- Nothing is retried or queued. To retry, send from a background job, for
  example with `toxi-queue`.
- `send` takes the message by value. `Message` is `Clone`, so clone it
  first if you may retry.
- One send is one SMTP transaction. If the server rejects one recipient,
  the whole send fails. Send per recipient if you need to know who got it.

## Your own transport

`Mailer` works with any type that implements `Transport` (`send` and
`verify`). Use it for an HTTP email API, or for a test double. `Message`
has a reader for every field:

```rust
use toxi_mail::{Attachment, Message};

# fn main() {
let message = Message::new()
    .from("noreply@example.com")
    .to("alice@example.com")
    .subject("Welcome")
    .text("Hello, Alice.")
    .attach(Attachment::new("invoice.pdf").content(b"%PDF".to_vec()));

assert_eq!(message.from_ref(), Some("noreply@example.com"));
assert_eq!(message.to_ref(), ["alice@example.com"]);
assert_eq!(message.subject_ref(), Some("Welcome"));
assert_eq!(message.text_ref(), Some("Hello, Alice."));
assert_eq!(message.html_ref(), None);
assert_eq!(message.attachments()[0].content_ref(), b"%PDF");
# }
```

`cc_ref`, `bcc_ref` and `reply_to_ref` cover the rest.

A transport that captures mail instead of sending it, for tests:

```rust
use async_trait::async_trait;
use std::sync::{Arc, Mutex};
use toxi_mail::{Mailer, Message, Result, SmtpTransport, Transport};

pub struct CapturingTransport {
    // Used only to turn a Message into raw mail. It never connects.
    renderer: SmtpTransport,
    sent: Arc<Mutex<Vec<String>>>,
}

impl CapturingTransport {
    pub fn new(sent: Arc<Mutex<Vec<String>>>) -> Result<Self> {
        Ok(Self {
            renderer: SmtpTransport::new("localhost", 25)?,
            sent,
        })
    }
}

#[async_trait]
impl Transport for CapturingTransport {
    async fn send(&self, message: Message) -> Result<()> {
        // Validate the same way the SMTP transport does.
        let email = self.renderer.try_build(message)?;
        let raw = String::from_utf8_lossy(&email.formatted()).into_owned();
        self.sent.lock().expect("not poisoned").push(raw);
        Ok(())
    }

    async fn verify(&self) -> Result<()> {
        Ok(())
    }
}

# #[tokio::main]
# async fn main() -> Result<()> {
// Keep a handle to the list: Mailer takes ownership of the transport.
let sent = Arc::new(Mutex::new(Vec::new()));
let mailer = Mailer::new(CapturingTransport::new(sent.clone())?);

mailer
    .send(
        Message::new()
            .from("noreply@example.com")
            .to("alice@example.com")
            .subject("Welcome")
            .text("Hello, Alice."),
    )
    .await?;

let captured = sent.lock().expect("not poisoned");
assert_eq!(captured.len(), 1);
assert!(captured[0].contains("To: alice@example.com"));
assert!(captured[0].contains("Subject: Welcome"));
# Ok(())
# }
```

When writing a transport: validate the message first (`try_build` does
it), make `verify` check the connection without sending mail, and return
errors that let a caller tell a permanent failure from a temporary one.

## Feature flags

None. SMTP with STARTTLS over rustls is always included.

[Docs](https://rust-toxi.dev/docs/toxi-mail) ·
[Repo](https://github.com/toxi-rs/toxi-mail) ·
[Changelog](https://github.com/toxi-rs/toxi-mail/blob/main/CHANGELOG.md)
