# Changelog: `toxi-mail`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-mail](https://github.com/toxi-rs/toxi-mail/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-20

### Added

- A reader per `Message` field: `from_ref`, `to_ref`, `cc_ref`, `bcc_ref`, `reply_to_ref`, `subject_ref`, `text_ref`, `html_ref` and `attachments`, plus `Attachment::content_ref`. A `Transport` written outside this crate could not read the recipient, the subject or the body off the message it was handed, which left rendering it through `SmtpTransport::try_build` as the only way to see any of it.
- `Transport` is re-exported at the crate root. `toxi_mail::transport::Transport` still resolves.

### Fixed

- An attachment with no `content_type` went out as `text/plain; charset=utf-8` whatever its bytes were, so a PDF arrived as a text file. The part is now typed from the filename, `invoice.pdf` giving `application/pdf`, and an extension nothing recognises gives `application/octet-stream`. A `content_type` that was set is used as it always was.
- `Message::validate` parsed every address as a bare `user@host`, so `Alice <alice@example.com>` was `InvalidAddress` on every field although the MIME assembly behind it would have taken the mailbox happily. Both forms are accepted now, on all five fields, and the display name reaches the headers.

### Changed

- **Breaking:** moved to the 4 series with the rest of the framework. No API
  change in this crate. The whole set shares one major version so a 4.x
  facade never pulls a 3.x part.

## 3.2.0 - 2026-12-18

### Changed

- lettre runs on rustls instead of native-tls, so building this crate no longer needs OpenSSL or a C toolchain. Certificates still come from the operating system store through rustls-native-certs. An SMTP server that only offers a cipher OpenSSL accepted and rustls does not will now fail the handshake.
- Homepage and documentation links point at the site.

## 3.1.0 - 2026-07-28

- No entries were written for 3.0.0 or 3.1.0 and the changes cannot be reconstructed from the history with confidence.
