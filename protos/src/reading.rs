//! Characters become structures.

use crate::problem::{Problem, Unclosed, Unexpected};
use crate::structure::{Delimiting, Envelope, Extent, Form, Glyphed, Separator, Structure};

/// What is wrong, and where in the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub extent: Extent,
    pub problem: Problem,
}

pub trait Structuring {
    /// The one structure this text is.
    fn structure(&self) -> Result<Structure, Error>;
}

impl Structuring for str {
    fn structure(&self) -> Result<Structure, Error> {
        let mut reader = Reader { text: self, at: 0 };
        reader.blank();
        let structure = reader.whole()?;
        reader.blank();
        match reader.glyph() {
            None => Ok(structure),
            Some(_) => Err(reader.error(reader.at, Problem::Several)),
        }
    }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

trait Reading {
    fn glyph(&self) -> Option<char>;
    fn next(&mut self) -> Option<char>;
    /// Passes whitespace and comments.
    fn blank(&mut self);
    /// The separator that stands here, where a body stands right against it.
    fn separator(&self) -> Option<Separator>;
    fn whole(&mut self) -> Result<Structure, Error>;
    fn first(&mut self) -> Result<Structure, Error>;
    fn bare(&mut self) -> Form;
    fn feathered(&mut self) -> Result<Form, Error>;
    fn enveloped(&mut self, envelope: Envelope) -> Result<Vec<Structure>, Error>;
    fn error(&self, start: usize, problem: Problem) -> Error;
    fn stand(&self, start: usize, form: Form) -> Structure;
}

impl Reading for Reader<'_> {
    fn glyph(&self) -> Option<char> {
        self.text[self.at..].chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let glyph = self.glyph()?;
        self.at += glyph.len_utf8();
        Some(glyph)
    }

    fn blank(&mut self) {
        while let Some(glyph) = self.glyph() {
            if glyph == ';' {
                while self.next().is_some_and(|glyph| glyph != '\n') {}
            } else if glyph.is_whitespace() {
                self.next();
            } else {
                return;
            }
        }
    }

    fn separator(&self) -> Option<Separator> {
        let separator = Separator::opened_by(self.glyph()?)?;
        let body = self.text[self.at + 1..].chars().next()?;
        let opens = body == '«' || Envelope::opened_by(body).is_some();
        (opens || !(body.is_whitespace() || body.delimits())).then_some(separator)
    }

    fn whole(&mut self) -> Result<Structure, Error> {
        let start = self.at;
        let mut structure = self.first()?;
        if self.glyph() == Some('<') {
            let given = self.enveloped(Envelope::Directional)?;
            structure = self.stand(start, Form::Applied(Box::new(structure), given));
        }
        if let Some(separator) = self.separator() {
            self.next();
            let body = self.whole()?;
            structure = self.stand(
                start,
                Form::Named(Box::new(structure), separator, Box::new(body)),
            );
        }
        Ok(structure)
    }

    fn first(&mut self) -> Result<Structure, Error> {
        let start = self.at;
        let form = match self.glyph() {
            None => return Err(self.error(start, Problem::Missing)),
            Some('«') => self.feathered()?,
            Some(glyph) => match Envelope::opened_by(glyph) {
                Some(envelope) => Form::Enveloped(envelope, self.enveloped(envelope)?),
                None if glyph.delimits() => {
                    self.next();
                    let problem = Problem::Unexpected(Unexpected(glyph.to_string()));
                    return Err(self.error(start, problem));
                }
                None => self.bare(),
            },
        };
        Ok(self.stand(start, form))
    }

    /// A run of glyphs, up to a blank, a delimiter, or a separator that names
    /// a body. A separator that opens the run, or that no body follows, is a
    /// glyph like another.
    fn bare(&mut self) -> Form {
        let start = self.at;
        while let Some(glyph) = self.glyph() {
            let names = self.at > start && self.separator().is_some();
            if names || glyph.is_whitespace() || glyph.delimits() {
                break;
            }
            self.next();
        }
        Form::Bare(self.text[start..self.at].to_owned())
    }

    /// A pair of feathers inside is content; one alone takes a backslash.
    fn feathered(&mut self) -> Result<Form, Error> {
        let start = self.at;
        self.next();
        let mut content = String::new();
        let mut open = 0;
        loop {
            match self.next() {
                None => {
                    self.at = start + '«'.len_utf8();
                    let problem = Problem::Unclosed(Unclosed('«'.to_string()));
                    return Err(self.error(start, problem));
                }
                Some('\\') => match self.glyph() {
                    Some(glyph @ ('«' | '»' | '\\')) => {
                        self.next();
                        content.push(glyph);
                    }
                    _ => content.push('\\'),
                },
                Some('»') if open == 0 => return Ok(Form::Feathered(content)),
                Some(glyph) => {
                    match glyph {
                        '«' => open += 1,
                        '»' => open -= 1,
                        _ => {}
                    }
                    content.push(glyph);
                }
            }
        }
    }

    fn enveloped(&mut self, envelope: Envelope) -> Result<Vec<Structure>, Error> {
        let start = self.at;
        let (opener, closer) = envelope.glyphs();
        self.next();
        let mut held = Vec::new();
        loop {
            self.blank();
            match self.glyph() {
                Some(glyph) if glyph == closer => {
                    self.next();
                    return Ok(held);
                }
                Some(glyph) if !glyph.closes() => held.push(self.whole()?),
                _ => {
                    self.at = start + opener.len_utf8();
                    let problem = Problem::Unclosed(Unclosed(opener.to_string()));
                    return Err(self.error(start, problem));
                }
            }
        }
    }

    fn error(&self, start: usize, problem: Problem) -> Error {
        Error {
            extent: Extent {
                start,
                end: self.at,
            },
            problem,
        }
    }

    fn stand(&self, start: usize, form: Form) -> Structure {
        Structure {
            extent: Extent {
                start,
                end: self.at,
            },
            form,
        }
    }
}
