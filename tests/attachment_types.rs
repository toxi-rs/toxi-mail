//! An attachment's MIME part has to say what the bytes are.

use toxi_mail::{Attachment, Message, SmtpTransport};

fn built_with(attachment: Attachment) -> String {
    let transport = SmtpTransport::new("localhost", 1025).expect("transport");
    let message = Message::new()
        .from("a@example.com")
        .to("b@example.com")
        .subject("s")
        .text("body")
        .attach(attachment);

    let email = transport.try_build(message).expect("builds");
    String::from_utf8_lossy(&email.formatted()).into_owned()
}

#[test]
fn a_pdf_with_no_content_type_is_not_sent_as_text() {
    let raw = built_with(Attachment::new("invoice.pdf").content(b"%PDF-1.4".to_vec()));
    assert!(raw.contains("application/pdf"), "{raw}");
}

#[test]
fn an_extension_nothing_recognises_falls_back_to_octet_stream() {
    let raw = built_with(Attachment::new("dump.sfsdf").content(vec![0, 1, 2]));
    assert!(raw.contains("application/octet-stream"), "{raw}");
}

#[test]
fn a_file_with_no_extension_falls_back_to_octet_stream() {
    let raw = built_with(Attachment::new("dump").content(vec![0, 1, 2]));
    assert!(raw.contains("application/octet-stream"), "{raw}");
}

#[test]
fn an_inline_image_with_no_content_type_is_still_an_image() {
    let raw = built_with(
        Attachment::new("logo.png")
            .content(b"\x89PNG".to_vec())
            .inline_with_cid("logo"),
    );
    assert!(raw.contains("image/png"), "{raw}");
}

#[test]
fn a_content_type_that_was_set_wins() {
    let raw = built_with(
        Attachment::new("invoice.pdf")
            .content(b"x".to_vec())
            .content_type("application/octet-stream"),
    );
    assert!(raw.contains("application/octet-stream"), "{raw}");
    assert!(!raw.contains("application/pdf"), "{raw}");
}

#[test]
fn a_text_attachment_is_still_text() {
    let raw = built_with(Attachment::new("notes.txt").content(b"hello".to_vec()));
    assert!(raw.contains("text/plain"), "{raw}");
}
