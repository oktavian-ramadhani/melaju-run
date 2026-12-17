use laravel::mail::{Mailable, Message};

#[derive(Debug, Clone)]
pub struct TicketConfirmedMail {
    pub subject: String,
    pub body_html: String,
    pub body_text: String,
}

impl Mailable for TicketConfirmedMail {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(&self.subject)
            .html(self.body_html.as_str())
            .text(self.body_text.as_str()))
    }
}
