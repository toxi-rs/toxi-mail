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

```rust
use toxi_mail::{Mailer, Message, SmtpConfig, SmtpTransport};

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
```

`Message` also takes `cc`, `bcc`, `reply_to`, `html` and `attach`. Set both
`text` and `html` and the message goes out multipart. `Mailer::verify`
opens a connection and checks the credentials without sending anything.

Since 4.0.0 this is lettre on rustls, so building it needs no OpenSSL and no
C toolchain. A server that only offers ciphers rustls refuses will fail the
handshake rather than fall back.

It is a client and nothing more. No templating, no queueing, no retries, no
bounce handling, no IMAP or POP. Send from a background job if you do not
want the request waiting on the SMTP round trip, and render the body with
`toxi-template`.

[Docs](https://rust-toxi.dev/docs/toxi-mail) ·
[Repo](https://github.com/toxi-rs/toxi-mail) ·
[Changelog](https://github.com/toxi-rs/toxi-mail/blob/main/CHANGELOG.md)
