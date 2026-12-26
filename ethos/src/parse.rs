//! What Protos gives, made into the data of `structure.Types`.

use protos::{Envelope, Form, Name, Separator, Shape, Shaped, Word};

use crate::structure::{
    Applied, Chiseled, Coloned, Directional, Discreet, Exclaimed, Feathered, Fluted, Molded, Named,
    Pillared, Rimmed, Sculpted, Serial, Shielded, Structure, Supple,
};

pub trait Showing {
    fn shown(&self) -> Structure;
}

impl Showing for protos::Structure {
    fn shown(&self) -> Structure {
        match &self.form {
            Form::Bare(run) if self.shape() == Shape::BareName => {
                Structure::Name(Name(run.clone()))
            }
            Form::Bare(run) => Structure::Word(Word(run.clone())),
            Form::Feathered(content) => Structure::Feathered(Feathered(content.clone())),
            Form::Named(name, separator, body) => {
                let structure_box_1 = Box::new(name.shown());
                let structure_box_2 = Box::new(body.shown());
                match separator {
                    Separator::Dot => Structure::Named(Named {
                        structure_box_1,
                        structure_box_2,
                    }),
                    Separator::Exclamation => Structure::Exclaimed(Exclaimed {
                        structure_box_1,
                        structure_box_2,
                    }),
                    Separator::Colon => Structure::Coloned(Coloned {
                        structure_box_1,
                        structure_box_2,
                    }),
                }
            }
            Form::Applied(name, given) => Structure::Applied(Applied {
                structure_box: Box::new(name.shown()),
                structure_vector: given.iter().map(Showing::shown).collect(),
            }),
            Form::Enveloped(envelope, held) => {
                let held = held.iter().map(Showing::shown).collect();
                match envelope {
                    Envelope::Sculpted => Structure::Sculpted(Sculpted(held)),
                    Envelope::Molded => Structure::Molded(Molded(held)),
                    Envelope::Serial => Structure::Serial(Serial(held)),
                    Envelope::Pillared => Structure::Pillared(Pillared(held)),
                    Envelope::Supple => Structure::Supple(Supple(held)),
                    Envelope::Rimmed => Structure::Rimmed(Rimmed(held)),
                    Envelope::Chiseled => Structure::Chiseled(Chiseled(held)),
                    Envelope::Fluted => Structure::Fluted(Fluted(held)),
                    Envelope::Discreet => Structure::Discreet(Discreet(held)),
                    Envelope::Shielded => Structure::Shielded(Shielded(held)),
                    Envelope::Directional => Structure::Directional(Directional(held)),
                }
            }
        }
    }
}
