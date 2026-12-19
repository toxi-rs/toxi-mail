# Changelog: `toxi-mail`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-mail](https://github.com/toxi-rs/toxi-mail/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-20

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
