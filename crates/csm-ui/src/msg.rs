//! What a toast says, as data: a table key with its values, plain text, or a message that came
//! over the wire.
//!
//! The window decides the language when it draws ([`Msg::render`]), not when the message is made.
//! That way two things hold: an engine that cannot see the tables (it sits below `csm-ui`) still
//! sends a sentence a Chinese window can say in Chinese, and a toast already on screen follows a
//! language change on the next frame instead of keeping the old one.
//!
//! Nothing here invents text. A key the tables do not have falls back to the English the producer
//! sent beside it, so a newer engine on an older window shows words, never `toast.some_key`.

use csm_core::models::Language;
use csm_peer_proto::WireMessage;

use crate::i18n;
use crate::keys;

/// One piece of text for a toast, before it is drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// A key the UI knows at compile time.
    Key(&'static str),
    /// A key and the values for its `{}` slots, left to right.
    Args(&'static str, Vec<String>),
    /// Text that is data and stays as it is: a session name, a path, a tool's own error.
    Text(String),
    /// A message from the engine or another window: key and values, plus the English sentence.
    Wire(WireMessage),
    /// One sentence in parts, drawn in order (a name, then what happened to it).
    Parts(Vec<Msg>),
}

impl Msg {
    /// The text as drawn: in the language the app is in now, with this OS's key names.
    pub fn render(&self) -> String {
        self.render_in(i18n::language())
    }

    /// [`Msg::render`] in a given language, so tests do not depend on the process-wide one.
    pub fn render_in(&self, lang: Language) -> String {
        let text = match self {
            Msg::Key(key) => i18n::tr_in(lang, key).to_owned(),
            Msg::Args(key, args) => i18n::tf_in(lang, key, &borrow(args)),
            Msg::Text(text) => text.clone(),
            Msg::Wire(wire) => wire_text(lang, wire),
            Msg::Parts(parts) => parts.iter().map(|p| p.render_in(lang)).collect(),
        };
        keys::os_label(&text).into_owned()
    }

    /// Nothing to show: an empty text, or a wire message with neither key nor text.
    pub fn is_empty(&self) -> bool {
        match self {
            Msg::Text(t) => t.is_empty(),
            Msg::Wire(w) => w.key.is_empty() && w.text.is_empty(),
            Msg::Parts(p) => p.iter().all(Msg::is_empty),
            Msg::Key(_) | Msg::Args(..) => false,
        }
    }

    /// A message an engine or another window sent: its key when this window has a row for it,
    /// otherwise the English sentence that came with it. `text` is the event's own `message`,
    /// used when the event carried no message of its own.
    pub fn from_wire(msg: Option<&WireMessage>, text: impl Into<String>) -> Self {
        match msg {
            Some(w) => Msg::Wire(w.clone()),
            None => Msg::Text(text.into()),
        }
    }
}

/// A wire message drawn: the key in this window's language, else the English that came with it.
fn wire_text(lang: Language, wire: &WireMessage) -> String {
    if let Some(template) = i18n::lookup_key_in(lang, &wire.key) {
        return i18n::fill(template, &borrow(&wire.args));
    }
    if wire.text.is_empty() { wire.key.clone() } else { wire.text.clone() }
}

fn borrow(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

impl From<String> for Msg {
    fn from(text: String) -> Self {
        Msg::Text(text)
    }
}

impl From<&str> for Msg {
    fn from(text: &str) -> Self {
        Msg::Text(text.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EN: Language = Language::En;
    const ZH: Language = Language::ZhCn;

    #[test]
    fn text_is_drawn_as_it_came() {
        assert_eq!(Msg::Text("Saved.".into()).render_in(EN), "Saved.");
        assert_eq!(Msg::Text("已保存。".into()).render_in(EN), "已保存。");
        assert_eq!(Msg::from("t"), Msg::Text("t".into()));
        assert_eq!(Msg::from(String::from("t")), Msg::Text("t".into()));
    }

    #[test]
    fn a_known_key_is_drawn_in_each_language() {
        assert_eq!(Msg::Key("layout.board").render_in(EN), "Board");
        assert_eq!(Msg::Key("layout.board").render_in(ZH), "看板");
        assert_eq!(Msg::Args("layout.board", Vec::new()).render_in(ZH), "看板");
    }

    /// The engine's keys have no rows yet (phase 3 adds them batch by batch), so a wire message
    /// draws exactly the English sentence it carried: the promise this batch has to keep.
    #[test]
    fn a_wire_message_without_a_row_falls_back_to_its_english_text() {
        let wire = WireMessage::new("toast.not_a_key_yet", &["Odulodo"], "Copied to the clipboard by Odulodo");
        assert_eq!(Msg::Wire(wire.clone()).render_in(ZH), "Copied to the clipboard by Odulodo");
        // A row the tables do have wins over the text, in the language on screen.
        let known = WireMessage::new("layout.board", &[], "Board");
        assert_eq!(Msg::Wire(known).render_in(ZH), "看板");
        // A key with neither row nor text still draws something rather than nothing.
        let bare = WireMessage { key: "toast.some_key".into(), ..WireMessage::default() };
        assert_eq!(Msg::Wire(bare).render_in(ZH), "toast.some_key");
    }

    #[test]
    fn a_message_from_an_older_producer_is_the_plain_text_it_carried() {
        assert_eq!(Msg::from_wire(None, "Done"), Msg::Text("Done".into()));
        assert_eq!(Msg::from_wire(None, "Done").render_in(EN), "Done");
        assert_eq!(Msg::from_wire(Some(&WireMessage::text("boom")), "boom").render_in(EN), "boom");
    }

    #[test]
    fn parts_are_drawn_in_order() {
        let msg = Msg::Parts(vec![Msg::Text("Odulodo".into()), Msg::Text(": ".into()), Msg::Key("layout.board")]);
        assert_eq!(msg.render_in(EN), "Odulodo: Board");
        assert!(Msg::Parts(Vec::new()).is_empty());
        assert!(Msg::Text(String::new()).is_empty());
        assert!(!Msg::Key("layout.board").is_empty());
    }
}
