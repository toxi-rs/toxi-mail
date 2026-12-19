# Changelog: `toxi-mail`

Per-crate history extracted from the monolith changelog
([meshackbahati/toxi](https://github.com/meshackbahati/toxi/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 3.2.0 - 2026-12-18

### Changed

- lettre runs on rustls instead of native-tls, so building this crate no longer needs OpenSSL or a C toolchain. Certificates still come from the operating system store through rustls-native-certs. An SMTP server that only offers a cipher OpenSSL accepted and rustls does not will now fail the handshake.
- Homepage and documentation links point at the site.

## 3.1.0 - 2026-07-28

- No entries were written for 3.0.0 or 3.1.0 and the changes cannot be reconstructed from the history with confidence.
