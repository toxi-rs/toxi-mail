//! A transport written outside this crate, reading the message it is handed.

use async_trait::async_trait;
use std::sync::{Arc, Mutex};
use toxi_mail::{Attachment, Mailer, Message, Result, Transport};

struct Recorder {
    seen: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl Transport for Recorder {
    async fn send(&self, message: Message) -> Result<()> {
        let attachments: Vec<String> = message
            .attachments()
            .iter()
            .map(|a| format!("{} ({} bytes)", a.filename(), a.content_ref().len()))
            .collect();

        self.seen.lock().expect("not poisoned").push(format!(
            "{} -> {} | cc {} | bcc {} | reply {} | {} | {} | {} | {}",
            message.from_ref().unwrap_or("none"),
            message.to_ref().join(", "),
            message.cc_ref().join(", "),
            message.bcc_ref().join(", "),
            message.reply_to_ref().unwrap_or("none"),
            message.subject_ref().unwrap_or("none"),
            message.text_ref().unwrap_or("none"),
            message.html_ref().unwrap_or("none"),
            attachments.join(", "),
        ));

        Ok(())
    }

    async fn verify(&self) -> Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn a_transport_outside_the_crate_reads_the_message() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let mailer = Mailer::new(Recorder { seen: seen.clone() });

    mailer.verify().await.expect("verified");
    mailer
        .send(
            Message::new()
                .from("noreply@example.com")
                .reply_to("support@example.com")
                .to("alice@example.com")
                .to("bob@example.com")
                .cc("archive@example.com")
                .bcc("audit@example.com")
                .subject("Welcome")
                .text("Hello")
                .html("<p>Hello</p>")
                .attach(Attachment::new("invoice.pdf").content(b"%PDF".to_vec())),
        )
        .await
        .expect("sent");

    let seen = seen.lock().expect("not poisoned");
    assert_eq!(
        seen.as_slice(),
        [concat!(
            "noreply@example.com -> alice@example.com, bob@example.com ",
            "| cc archive@example.com | bcc audit@example.com ",
            "| reply support@example.com | Welcome | Hello | <p>Hello</p> ",
            "| invoice.pdf (4 bytes)"
        )]
    );
}
