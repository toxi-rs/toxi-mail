//! The address forms people actually write.

use toxi_mail::{MailError, Message, SmtpTransport};

fn build(message: Message) -> toxi_mail::Result<String> {
    let transport = SmtpTransport::new("localhost", 1025)?;
    let email = transport.try_build(message)?;
    Ok(String::from_utf8_lossy(&email.formatted()).into_owned())
}

fn bare() -> Message {
    Message::new()
        .from("a@example.com")
        .to("b@example.com")
        .subject("s")
        .text("body")
}

#[test]
fn a_display_name_is_accepted_on_every_field() {
    let named = [
        bare().from("Alice <alice@example.com>"),
        Message::new()
            .from("a@example.com")
            .to("Bob <bob@example.com>")
            .subject("s")
            .text("body"),
        bare().cc("Archive <archive@example.com>"),
        bare().bcc("Audit <audit@example.com>"),
        bare().reply_to("Support <support@example.com>"),
    ];

    for message in named {
        assert!(build(message).is_ok());
    }
}

#[test]
fn the_display_name_reaches_the_headers() {
    let raw = build(
        Message::new()
            .from("Alice <alice@example.com>")
            .to("Bob <bob@example.com>")
            .subject("s")
            .text("body"),
    )
    .expect("builds");

    assert!(raw.contains("From: Alice <alice@example.com>"), "{raw}");
    assert!(raw.contains("To: Bob <bob@example.com>"), "{raw}");
}

#[test]
fn a_bare_address_is_still_accepted() {
    assert!(build(bare()).is_ok());
}

#[test]
fn something_that_is_not_an_address_is_still_refused() {
    let message = Message::new()
        .from("not an address")
        .to("b@example.com")
        .subject("s")
        .text("body");

    let error = build(message).unwrap_err();
    assert!(
        matches!(error, MailError::InvalidAddress(ref field) if field.starts_with("from:")),
        "{error}"
    );
}

#[test]
fn a_recipient_that_is_not_an_address_names_its_field() {
    let message = Message::new()
        .from("a@example.com")
        .to("b@example.com")
        .cc("nonsense")
        .subject("s")
        .text("body");

    let error = build(message).unwrap_err();
    assert!(
        matches!(error, MailError::InvalidAddress(ref field) if field.starts_with("cc:")),
        "{error}"
    );
}
