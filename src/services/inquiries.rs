use crate::models::Inquiry;

fn valid_email(value: &str) -> bool {
    let Some((local, host)) = value.split_once('@') else {
        return false;
    };
    if value.len() > 254
        || local.is_empty()
        || local.len() > 64
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
        || !local
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".!#$%&'*+/=?^_~-".contains(&b))
    {
        return false;
    }
    let tld = host.rsplit('.').next().unwrap_or_default();
    host.contains('.')
        && tld.len() >= 2
        && tld.bytes().all(|b| b.is_ascii_alphabetic())
        && host.split('.').all(|part| {
            !part.is_empty()
                && part.len() <= 63
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

fn unsafe_text(s: &str, multiline: bool) -> bool {
    s.chars().any(|c| {
        (c.is_control() && !(multiline && c == '\n'))
            || matches!(c, '<' | '>' | '\u{061c}' | '\u{200b}'..='\u{200f}' |
                    '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
    })
}

impl Inquiry {
    pub fn cleaned(mut self) -> Result<Self, &'static str> {
        self.message = self.message.replace("\r\n", "\n");
        if unsafe_text(&self.name, false)
            || unsafe_text(&self.email, false)
            || unsafe_text(&self.message, true)
        {
            return Err("Gunakan teks biasa tanpa tag HTML atau karakter kontrol.");
        }
        self.name = self.name.split_whitespace().collect::<Vec<_>>().join(" ");
        self.email = self.email.trim().to_owned();
        self.message = self.message.trim().to_owned();
        if !(2..=80).contains(&self.name.chars().count())
            || !self.name.chars().any(char::is_alphabetic)
            || !self
                .name
                .chars()
                .all(|c| c.is_alphabetic() || " '-.’,".contains(c))
        {
            return Err("Nama harus berisi 2–80 karakter. Gunakan huruf dan tanda baca nama.");
        }
        if !valid_email(&self.email) {
            return Err("Periksa kembali alamat email.");
        }
        if !(20..=2000).contains(&self.message.chars().count())
            || self.message.lines().count() > 80
            || self.message.chars().filter(|c| c.is_alphanumeric()).count() < 10
        {
            return Err("Tulis pesan 20–2.000 karakter, maksimal 80 baris.");
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_malformed_address() {
        for addr in [
            "x@localhost",
            "@a.com",
            "a@x..net",
            "a..b@sample.com",
            "user@-x.net",
            "a@b.c",
            "x@a.net\nBcc:x",
        ] {
            assert!(!valid_email(addr), "{addr}");
        }
        assert!(valid_email("rama+hello@mail.example.org"));
    }

    fn message(text: &str) -> Inquiry {
        Inquiry {
            name: "  Rama   Aloysius  ".into(),
            email: "  rama+ops@example.org ".into(),
            message: text.into(),
        }
    }

    #[test]
    fn normalizes_form_whitespace() {
        let input = message("  Cek proses rollout.\r\nPeriksa readiness juga.  ");
        let clean = input.cleaned().unwrap();
        assert_eq!(clean.name, "Rama Aloysius");
        assert_eq!(clean.email, "rama+ops@example.org");
        assert_eq!(
            clean.message,
            "Cek proses rollout.\nPeriksa readiness juga."
        );
    }

    #[test]
    fn limits_count_characters_instead_of_bytes() {
        for (length, accepted) in [(19, false), (20, true), (2000, true), (2001, false)] {
            assert_eq!(
                message(&"é".repeat(length)).cleaned().is_ok(),
                accepted,
                "{length}"
            );
        }
    }

    #[test]
    fn blocks_markup_and_hidden_controls() {
        for token in ["<b>", "\u{0000}", "\u{202e}", "\u{200b}", "\r"] {
            let text = format!("Tolong cek proses deployment {token} hari ini.");
            assert!(message(&text).cleaned().is_err());
        }
    }

    #[test]
    fn rejects_header_injection_and_extra_fields() {
        let mut input = message("Periksa status deployment baru.");
        input.email = "rama@example.org\r\nBcc: other@example.org".into();
        assert!(input.cleaned().is_err());
        let extra = r#"{"name":"Rama","email":"rama@example.org","message":"Pesan deploy valid untuk uji","admin":true}"#;
        assert!(serde_json::from_str::<Inquiry>(extra).is_err());
    }

    #[test]
    fn checks_message_line_limit() {
        let lines = vec!["monitor"; 80].join("\n");
        assert!(message(&lines).cleaned().is_ok());
        assert!(message(&format!("{lines}\ntambahan")).cleaned().is_err());
    }
}
