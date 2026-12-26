//! Structures become characters: the canonical print, expanded vertically.

use crate::structure::{Delimiting, Envelope, Form, Glyphed, Separator, Structure};

pub trait Textualizable {
    fn textualize(&self) -> String;
}

impl Textualizable for Structure {
    fn textualize(&self) -> String {
        let mut text = String::new();
        self.write(&mut text, None);
        text
    }
}

trait Writing {
    /// Writes itself at the end of the text. Under a name, what an envelope
    /// holds hangs two spaces in from the column the name starts at.
    fn write(&self, text: &mut String, name: Option<usize>);
    /// Has a next layer: is named, or an envelope that holds something. A
    /// vector's `⟦ ⟧` and what is given in `< >` stand tight, on one line.
    fn layered(&self) -> bool;
}

impl Writing for Structure {
    fn write(&self, text: &mut String, name: Option<usize>) {
        match &self.form {
            Form::Bare(run) => text.push_str(run),
            Form::Feathered(content) => content.feather(text),
            Form::Named(head, separator, body) => {
                let column = name.unwrap_or_else(|| text.column());
                head.write(text, None);
                text.push(separator.glyphs().0);
                body.write(text, Some(column));
            }
            Form::Applied(head, given) => {
                head.write(text, None);
                given.write(Envelope::Directional, text, None);
            }
            Form::Enveloped(envelope, held) => held.write(*envelope, text, name),
        }
    }

    fn layered(&self) -> bool {
        match &self.form {
            Form::Named(..) => true,
            Form::Enveloped(Envelope::Pillared | Envelope::Directional, _) => false,
            Form::Enveloped(_, held) => !held.is_empty(),
            _ => false,
        }
    }
}

trait WritingHeld {
    fn write(&self, envelope: Envelope, text: &mut String, name: Option<usize>);
}

impl WritingHeld for [Structure] {
    fn write(&self, envelope: Envelope, text: &mut String, name: Option<usize>) {
        let (opener, closer) = envelope.glyphs();
        let tight = matches!(envelope, Envelope::Pillared | Envelope::Directional);
        let spaced = !tight && !self.is_empty();
        let hangs = spaced && self.len() > 1 && self.iter().any(Writing::layered);
        text.push(opener);
        let column = match name {
            Some(column) if hangs => {
                text.hang(column + 2);
                column + 2
            }
            _ => {
                text.push_str(if spaced { " " } else { "" });
                text.column()
            }
        };
        for (index, held) in self.iter().enumerate() {
            if index > 0 {
                match hangs {
                    true => text.hang(column),
                    false => text.push(' '),
                }
            }
            held.write(text, None);
        }
        text.push_str(if spaced { " " } else { "" });
        text.push(closer);
    }
}

trait Hanging {
    fn column(&self) -> usize;
    fn hang(&mut self, column: usize);
}

impl Hanging for String {
    fn column(&self) -> usize {
        self.chars()
            .rev()
            .take_while(|glyph| *glyph != '\n')
            .count()
    }

    fn hang(&mut self, column: usize) {
        self.push('\n');
        self.extend(std::iter::repeat_n(' ', column));
    }
}

pub trait Feathering {
    /// Can stand without feathers: it holds no blank and no delimiter.
    fn stands_bare(&self) -> bool;
    /// Holds a separator that would part it from what follows, were it a key.
    fn parts(&self) -> bool;
    fn feather(&self, text: &mut String);
}

impl Feathering for str {
    fn stands_bare(&self) -> bool {
        !self.is_empty() && !self.contains(|glyph: char| glyph.is_whitespace() || glyph.delimits())
    }

    fn parts(&self) -> bool {
        self.contains(|glyph| Separator::opened_by(glyph).is_some())
    }

    /// A pair of feathers inside stands as it is; one alone takes a backslash.
    fn feather(&self, text: &mut String) {
        let mut alone = Vec::new();
        let mut open = Vec::new();
        for (index, glyph) in self.char_indices() {
            match glyph {
                '«' => open.push(index),
                '»' if open.pop().is_none() => alone.push(index),
                _ => {}
            }
        }
        alone.extend(open);
        text.push('«');
        for (index, glyph) in self.char_indices() {
            let next = self[index + glyph.len_utf8()..].chars().next();
            let ambiguous = glyph == '\\' && matches!(next, None | Some('«' | '»' | '\\'));
            if ambiguous || alone.contains(&index) {
                text.push('\\');
            }
            text.push(glyph);
        }
        text.push('»');
    }
}
