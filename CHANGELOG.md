# Changelog: `toxi-mail`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-mail](https://github.com/toxi-rs/toxi-mail/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## Unreleased

### Added

- Implicit TLS: with TLS on, port 465 connects with TLS from the first byte. Other ports keep using STARTTLS.

### Fixed

- `{:?}` on `SmtpConfig` shows the password as `<redacted>`.

## 4.0.0 - 2026-12-20

Your own `Transport` can read every message field, and the crate moves to the 4 series with the rest of Toxi.

### Added

- A reader per `Message` field: `from_ref`, `to_ref`, `cc_ref`, `bcc_ref`, `reply_to_ref`, `subject_ref`, `text_ref`, `html_ref` and `attachments`, plus `Attachment::content_ref`, so your own `Transport` can read a message.
- `Transport` is re-exported at the crate root.

### Fixed

- An attachment with no `content_type` is typed from its filename, falling back to `application/octet-stream`.
- Addresses in the `Name <user@host>` form are accepted on every field, and the name reaches the headers.

### Changed

- **Breaking:** moved to the 4 series with the rest of the framework. No API change in this crate.
- The minimum supported Rust version is now 1.89.

## 3.2.0 - 2026-12-18

### Changed

- lettre runs on rustls instead of native-tls, so building this crate no longer needs OpenSSL or a C toolchain. Certificates still come from the operating system store through rustls-native-certs. An SMTP server that only offers a cipher OpenSSL accepted and rustls does not will now fail the handshake.
- Homepage and documentation links point at the site.

## 3.1.0 - 2026-07-28

- No entries were written for 3.0.0 or 3.1.0 and the changes cannot be reconstructed from the history with confidence.
