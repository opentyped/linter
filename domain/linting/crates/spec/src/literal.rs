use std::fmt::{self, Display, Formatter, Write as _};

/// A KDL string literal: a text between quotes, with what may not stand there as itself escaped, read back as it
/// was.
#[derive(Clone, Copy, Debug)]
pub struct Literal<'a>(pub &'a str);

impl Literal<'_> {
    /// Whether KDL refuses `letter` as itself between quotes: a control character, a line break, or one that turns
    /// the direction of text.
    fn is_refused(letter: char) -> bool {
        letter.is_control()
            || matches!(letter, '\u{200E}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
            || letter == '\u{FEFF}'
    }
}

impl Display for Literal<'_> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_char('"')?;
        for letter in self.0.chars() {
            match letter {
                '"' | '\\' => write!(f, "\\{letter}")?,
                '\n' => f.write_str("\\n")?,
                '\r' => f.write_str("\\r")?,
                '\t' => f.write_str("\\t")?,
                letter if Self::is_refused(letter) => write!(f, "\\u{{{:x}}}", u32::from(letter))?,
                letter => f.write_char(letter)?,
            }
        }
        f.write_char('"')
    }
}

#[cfg(test)]
mod tests {
    use kdl::KdlDocument;

    use super::Literal;

    #[test]
    fn every_character_comes_back_as_it_went() -> anyhow::Result<()> {
        let all: Vec<char> = (0..=u32::from(char::MAX)).filter_map(char::from_u32).collect();
        for part in all.chunks(0x4000) {
            let text: String = part.iter().collect();
            let document = KdlDocument::parse(&format!("a {}", Literal(&text)))?;
            let read = document.nodes()[0].entries()[0].value().as_string();
            assert_eq!(read, Some(text.as_str()), "{:x}", u32::from(part[0]));
        }
        Ok(())
    }
}
