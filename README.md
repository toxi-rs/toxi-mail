# toxi-mail

Sends mail over SMTP. Build a `Message`, hand it to a `Mailer` over an
`SmtpTransport`. Text, HTML and attachments.

```toml
[dependencies]
toxi-mail = "4"
```

Through the facade it is the `mail` feature, which left `default` in 4.0.0:

```toml
toxi = { version = "4", features = ["mail"] }
```

## Contents

- [Sending one message](#sending-one-message)
- [Addresses](#addresses)
- [Bodies: text, HTML, or both](#bodies-text-html-or-both)
- [Attachments](#attachments)
- [Connecting](#connecting)
- [What happens on a failed send](#what-happens-on-a-failed-send)
- [Templates](#templates)
- [Writing a transport of your own](#writing-a-transport-of-your-own)

## Sending one message

```rust,no_run
use toxi_mail::{Mailer, Message, SmtpConfig, SmtpTransport};

# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
let transport = SmtpTransport::from_config(
    SmtpConfig::new("smtp.example.com", 587)
        .credentials("user", "pass")
        .use_tls(true),
)?;

let message = Message::new()
    .from("sender@example.com")
    .to("recipient@example.com")
    .subject("Hello")
    .text("Email content");

Mailer::new(transport).send(message).await?;
# Ok(())
# }
```

`Mailer::send` and `Mailer::send_mail` are the same function; `send` is
the shorter name. `Mailer::verify` opens a connection and checks the
credentials without sending anything, which is worth doing once at startup
so a misconfigured relay fails then rather than on the first password
reset.

Four fields are required, and a message missing one is
`MailError::MissingField` naming it: `from`, at least one `to`, `subject`,
and at least one of `text` or `html`.

```rust
use toxi_mail::{MailError, Message, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
// try_build runs the whole build without sending, which is how you can
// check a message in a test with no SMTP server anywhere.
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

`SmtpTransport::new` and `from_config` do not connect, so building one for
`try_build` costs nothing and reaches no network.

## Addresses

`to`, `cc` and `bcc` each append, so call them once per recipient.
`from` and `reply_to` replace.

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

**An address is either `user@host` or `Name <user@host>`**, on every
field, and the display name reaches the headers:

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

Anything that is neither is `MailError::InvalidAddress`:

```rust
use toxi_mail::{MailError, Message, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let transport = SmtpTransport::new("localhost", 1025)?;

let bad = Message::new()
    .from("not an address")
    .to("bob@example.com")
    .subject("Hello")
    .text("body");

let err = transport.try_build(bad).unwrap_err();
assert!(matches!(err, MailError::InvalidAddress(_)));
# Ok(())
# }
```

Every address on the message is parsed before anything is assembled, and
the error names the field and the value it choked on, so
`from: not an address` tells you which of five fields to look at.

## Bodies: text, HTML, or both

```rust
use toxi_mail::{Message, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let transport = SmtpTransport::new("localhost", 1025)?;

// Both: multipart/alternative, and the client picks.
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

Set both and the message goes out `multipart/alternative` with the plain
part first, which is the order the format requires: a client that cannot
render HTML takes the last part it understands.

Set only one and it still goes out as `multipart/alternative`, wrapping a
single part. That is harmless and worth knowing if you are matching on the
raw structure in a test.

**Always set `text` alongside `html`.** A message with only an HTML body
reads as empty in a text-only client and scores worse with spam filters.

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

Attach anything and the whole body is wrapped in `multipart/mixed`, with
the `multipart/alternative` text and HTML as the first part.

`inline_with_cid("logo")` is what makes `<img src="cid:logo">` work in the
HTML body. `inline()` without a cid uses the filename as the content id.
Anything else is a plain attachment.

**An attachment with no `content_type` is typed from its filename**, the
same guess `Attachment::from_file` makes, and an extension nothing
recognises is `application/octet-stream`. Set it yourself when the name
does not say what the bytes are, or when you know better than the
extension does:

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

A string that is not a valid MIME type is `MailError::Attachment` rather
than being silently dropped:

```rust
use toxi_mail::{Attachment, MailError, Message, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let transport = SmtpTransport::new("localhost", 1025)?;
let message = Message::new()
    .from("a@example.com")
    .to("b@example.com")
    .subject("s")
    .text("body")
    .attach(Attachment::new("f.bin").content(vec![1, 2, 3]).content_type("not/a valid mime"));

assert!(matches!(transport.try_build(message), Err(MailError::Attachment(_))));
# Ok(())
# }
```

`Attachment::from_file` reads the file and records the guess on the
attachment, where you can read it back:

```rust,no_run
use toxi_mail::Attachment;

# fn main() -> std::io::Result<()> {
let logo = Attachment::from_file("assets/logo.png")?;
assert_eq!(logo.filename(), "logo.png");
assert_eq!(logo.content_type_ref(), Some("image/png"));
# Ok(())
# }
```

Two things about it. It reads the file **synchronously**, with
`std::fs::read`, so building one inside an async task blocks that worker
thread for the length of the read; wrap it in `spawn_blocking` for
anything large or on a slow disk. And it returns `std::io::Result`, not
`toxi_mail::Result`, since it fails before any mail exists.

The whole attachment is held in memory, and the message carries every
attachment at once, so the memory cost of a send is the sum of them.

## Connecting

```rust
use toxi_mail::{SmtpConfig, SmtpTransport};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
// TLS is on unless you turn it off.
let config = SmtpConfig::new("smtp.example.com", 587);
assert!(config.use_tls);

let transport = SmtpTransport::from_config(config.credentials("user", "pass"))?;
assert_eq!(transport.config().host, "smtp.example.com");
assert_eq!(transport.config().port, 587);

// SmtpTransport::new is the same with no credentials and TLS on.
let plain = SmtpTransport::new("smtp.example.com", 587)?;
assert!(plain.config().use_tls);
assert!(plain.config().username.is_none());
# Ok(())
# }
```

`use_tls(true)`, the default, connects in the clear on the port you gave
and issues `STARTTLS` before authenticating.

**`use_tls(false)` is plaintext, with no upgrade and no certificate
check.** Credentials go over the wire as they are. It exists for a local
`mailhog` or `maildev` on port 1025 in development. Do not point it at
anything else.

This is lettre on rustls, so building the crate needs no OpenSSL and no C
toolchain, and certificates come from the operating system store through
`rustls-native-certs`. A server offering only ciphers rustls declines will
fail the handshake rather than fall back, which is the one case where a
relay that worked with an OpenSSL client will not work here.

The transport is reusable and `Mailer` holds it, so build one at startup
and keep it: lettre pools connections underneath, and constructing one per
message throws that away.

## What happens on a failed send

A send has two phases, and which one failed tells you whether anything
reached the network.

**The build.** `validate` then MIME assembly, both before any socket is
opened. Nothing has been sent, and nothing will be.

| Error | Cause |
|-------|-------|
| `MailError::MissingField` | No `from`, no `to`, no `subject`, or neither `text` nor `html` |
| `MailError::InvalidAddress` | An address that is not a bare `user@host`, naming the field |
| `MailError::Attachment` | An attachment's `content_type` is not a valid MIME type |
| `MailError::EmailBuilder` | lettre refused the assembled message |
| `MailError::Address` | lettre refused an address at the mailbox stage |

Every one of these is deterministic. Retrying changes nothing; fix the
message.

**The transport.** The connection, the handshake, the authentication and
the SMTP transaction. `MailError::Transport` carries lettre's own SMTP
error, which distinguishes a permanent rejection from a temporary one, and
`MailError::Smtp` carries a transport error as a string, which is what
`verify` and transport construction produce.

Three things to be clear about here.

**One send is one transaction, and it is all or nothing.** If the server
rejects one recipient of five, the call errors and you cannot tell from
the return value which recipients were accepted. Send separately per
recipient if you need to know, which is also what you want for
unsubscribe links and per-recipient personalisation.

**Nothing is retried and nothing is queued.** There is no backoff, no
outbox and no bounce handling. A failed send is a failed send, and whether
to try again is yours to decide.

**The message is consumed by value.** `send(message)` takes ownership, so
an error does not hand it back. `Message` is `Clone`: clone it before the
send if you intend to retry.

The shape that usually follows from all of that is to send from a
background job rather than from a request handler, so the user is not
waiting on an SMTP round trip and the retry is somebody else's problem.
With `toxi-queue`, a job whose `perform` builds the message and sends it
gets the backoff, the attempt budget and the dead letter queue for free,
and a transport error becomes a retry while a `MissingField` becomes a
dead letter entry you can read the reason off.

## Templates

**This crate has none.** There is no template type, no rendering and no
layout. `Message::html` and `Message::text` take strings, and producing
those strings is somebody else's job.

Render them with `toxi-template` and pass the result in:

```rust
use toxi_mail::Message;

# fn render(_t: &str, _name: &str) -> String { "<p>Hi</p>".to_string() }
# fn main() {
let html = render("emails/welcome.html", "Alice");
let message = Message::new()
    .from("noreply@example.com")
    .to("alice@example.com")
    .subject("Welcome")
    .text("Welcome, Alice.")
    .html(html);
# let _ = message;
# }
```

It is a client and nothing more besides: no queueing, no retries, no
bounce handling, no IMAP and no POP.

## Writing a transport of your own

`Transport` is the trait `Mailer` is generic over, so a transport of your
own works as well as `SmtpTransport`: an API-based provider, a file drop,
or a test double that asserts on what was sent.

```rust
use toxi_mail::Transport;
# fn main() {}
```

Two methods, `send` and `verify`. **`Message` has a reader per field**,
suffixed `_ref` where the builder already owns the plain name, so a
transport can take what it needs off the message and post it wherever it
likes:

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

`cc_ref`, `bcc_ref` and `reply_to_ref` are the rest of them.

If what you want is the assembled MIME rather than the fields,
`SmtpTransport::try_build` runs validation and MIME assembly and reaches
no network. A throwaway `SmtpTransport` built against `localhost` is a
perfectly good renderer, and never connects.

A capturing transport, which is the one most projects want first:

```rust
use async_trait::async_trait;
use std::sync::{Arc, Mutex};
use toxi_mail::{Mailer, Message, Result, SmtpTransport, Transport};

/// Renders every message and keeps it instead of sending it.
pub struct CapturingTransport {
    /// Only ever used to turn a Message into bytes. It never connects.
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
        // Build first, so a message this transport accepts is one the
        // real transport would also have accepted.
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
// Keep a handle on the log before the transport moves into the Mailer:
// Mailer takes its transport by value and does not lend it back.
let sent = Arc::new(Mutex::new(Vec::new()));
let mailer = Mailer::new(CapturingTransport::new(sent.clone())?);

mailer.verify().await?;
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

// And an invalid message is still refused, because try_build ran.
let bad = Message::new().from("not an address").to("a@b.c").subject("s").text("b");
assert!(mailer.send(bad).await.is_err());
# Ok(())
# }
```

Three things to match, so swapping transports changes nothing around them:

- **Build before you do anything else**, through `try_build` or an
  equivalent. A transport that accepts a message `SmtpTransport` would
  have refused makes a test pass that production will not.
- **`verify` should check reachability without sending.** `Ok(())` for a
  transport with nothing to check is fine; what it must not do is send a
  probe message.
- **Report a permanent failure differently from a temporary one.**
  `MailError::Transport` carries lettre's SMTP error, which already draws
  that line. If yours is an HTTP API, map a 4xx to something a caller can
  recognise as not worth retrying and a 5xx to something that is.

[Docs](https://rust-toxi.dev/docs/toxi-mail) ·
[Repo](https://github.com/toxi-rs/toxi-mail) ·
[Changelog](https://github.com/toxi-rs/toxi-mail/blob/main/CHANGELOG.md)
