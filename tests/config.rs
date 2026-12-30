//! What `SmtpConfig` shows and how it picks TLS.

use toxi_mail::{SmtpConfig, SmtpTransport};

#[test]
fn debug_hides_the_password() {
    let config = SmtpConfig::new("smtp.example.com", 587).credentials("mailer", "hunter2-secret");
    let shown = format!("{config:?}");
    assert!(!shown.contains("hunter2-secret"), "{shown}");
    assert!(shown.contains("<redacted>"));
    assert!(shown.contains("mailer"));
    assert!(shown.contains("smtp.example.com"));

    let pretty = format!("{config:#?}");
    assert!(!pretty.contains("hunter2-secret"));
}

#[test]
fn debug_without_password_says_none() {
    let shown = format!("{:?}", SmtpConfig::new("localhost", 1025));
    assert!(shown.contains("password: None"), "{shown}");
}

#[test]
fn port_465_with_tls_is_implicit() {
    assert!(SmtpConfig::new("smtp.example.com", 465).implicit_tls());
    assert!(!SmtpConfig::new("smtp.example.com", 587).implicit_tls());
    assert!(!SmtpConfig::new("smtp.example.com", 465).use_tls(false).implicit_tls());
}

#[test]
fn implicit_tls_transport_builds() {
    let transport = SmtpTransport::from_config(
        SmtpConfig::new("smtp.example.com", 465).credentials("u", "p"),
    )
    .expect("builds without connecting");
    assert!(transport.config().implicit_tls());
}
