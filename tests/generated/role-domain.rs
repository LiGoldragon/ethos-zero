#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Domain {
    System,
    Added(Domain_Added),
}
/// A variant of the enum added while the Nexus runs: its word,
/// never a fixed variant's.
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Domain_Added {
    variant_name: alloc::string::String,
}
/// The words added to the enum while the Nexus runs, in the order
/// they were added.
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Domain_Variants {
    added: alloc::vec::Vec<alloc::string::String>,
}
/// Why a word is not a variant of the enum, or not added to it.
#[rustfmt::skip]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Domain_Refusal {
    /// The word is empty.
    Empty,
    /// The word does not begin with an ASCII capital.
    InitialNotCapital(alloc::string::String),
    /// The word holds more than ASCII letters and digits.
    NotLetterOrDigit(alloc::string::String),
    /// The word is a fixed variant's, which is never added.
    Fixed(alloc::string::String),
    /// The word was added before.
    AlreadyAdded(alloc::string::String),
    /// The value's word was never added.
    NeverAdded(alloc::string::String),
}
#[rustfmt::skip]
impl Domain_Refusal {
    /// A variant's word: an ASCII capital, then ASCII letters and digits.
    pub fn worded(word: &str) -> ::core::result::Result<(), Self> {
        let mut glyphs = word.chars();
        match glyphs.next() {
            None => Err(Self::Empty),
            Some(initial) if !initial.is_ascii_uppercase() => {
                Err(Self::InitialNotCapital(word.to_owned()))
            }
            Some(_) if !glyphs.all(|glyph| glyph.is_ascii_alphanumeric()) => {
                Err(Self::NotLetterOrDigit(word.to_owned()))
            }
            Some(_) => Ok(()),
        }
    }
}
#[rustfmt::skip]
impl Domain {
    /// The variants held from the start, in their order.
    pub const FIXED: &'static [&'static str] = &["System"];
    /// The value a word names: a fixed word its fixed variant,
    /// any other word an added one.
    pub fn named(word: &str) -> ::core::result::Result<Self, Domain_Refusal> {
        Domain_Refusal::worded(word)?;
        Ok(
            match word {
                "System" => Self::System,
                _ => {
                    Self::Added(Domain_Added {
                        variant_name: word.to_owned(),
                    })
                }
            },
        )
    }
    /// The word the value is a variant by.
    pub fn variant_name(&self) -> &str {
        match self {
            Self::System => "System",
            Self::Added(added) => &added.variant_name,
        }
    }
}
#[rustfmt::skip]
impl Domain_Added {
    /// The word the variant was added by.
    pub fn variant_name(&self) -> &str {
        &self.variant_name
    }
}
#[rustfmt::skip]
impl Domain_Variants {
    /// The words added, in the order they were added.
    pub fn added(&self) -> &[alloc::string::String] {
        &self.added
    }
    /// Whether the word is a fixed variant's or was added.
    pub fn holds(&self, word: &str) -> bool {
        Domain::FIXED.contains(&word) || self.added.iter().any(|added| added == word)
    }
    /// Adds a word, refusing one that is not a word, a fixed
    /// variant's, or added before.
    pub fn add(&mut self, word: &str) -> ::core::result::Result<(), Domain_Refusal> {
        Domain_Refusal::worded(word)?;
        if Domain::FIXED.contains(&word) {
            return Err(Domain_Refusal::Fixed(word.to_owned()));
        }
        if self.holds(word) {
            return Err(Domain_Refusal::AlreadyAdded(word.to_owned()));
        }
        self.added.push(word.to_owned());
        Ok(())
    }
    /// Whether the value's own word is fixed or added; what it
    /// carries is not looked at.
    pub fn admits(&self, value: &Domain) -> ::core::result::Result<(), Domain_Refusal> {
        let word = value.variant_name();
        if self.holds(word) {
            Ok(())
        } else {
            Err(Domain_Refusal::NeverAdded(word.to_owned()))
        }
    }
}
#[rustfmt::skip]
#[cfg(feature = "datom")]
impl datom_codec::Datomizable for Domain {
    fn datomize(&self, at: datom_codec::Path) -> datom_codec::Datom {
        datom_codec::Datom {
            path: at,
            form: datom_codec::Form::Bare(self.variant_name().to_owned()),
        }
    }
}
#[rustfmt::skip]
#[cfg(feature = "datom")]
impl datom_codec::Composing for Domain {
    fn compose(
        datom: &datom_codec::Datom,
        budget: &mut datom_codec::Budget,
    ) -> ::core::result::Result<Self, datom_codec::Error> {
        use datom_codec::{Budgeted, ErrorRaising, Naming};
        budget.spend(&datom.path)?;
        let datom_codec::Form::Bare(word) = &datom.form else {
            return Err(
                datom_codec::Error::composition(
                    datom.path.clone(),
                    datom_codec::ErrorKind::Form {
                        expected: "Bare".to_owned(),
                        found: datom.form.form_name().to_owned(),
                    },
                ),
            );
        };
        Self::named(word)
            .map_err(|_| {
                datom_codec::Error::composition(
                    datom.path.clone(),
                    datom_codec::ErrorKind::Value {
                        expected: "Domain".to_owned(),
                        value: word.clone(),
                    },
                )
            })
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Direction(Domain),
    Design(Domain),
    Code(Domain),
    Audit(Domain),
    Operation(Domain),
    Added(Role_Added),
}
/// A variant of the enum added while the Nexus runs: its word,
/// never a fixed variant's.
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Role_Added {
    variant_name: alloc::string::String,
    carried: Domain,
}
/// The words added to the enum while the Nexus runs, in the order
/// they were added.
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Role_Variants {
    added: alloc::vec::Vec<alloc::string::String>,
}
/// Why a word is not a variant of the enum, or not added to it.
#[rustfmt::skip]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Role_Refusal {
    /// The word is empty.
    Empty,
    /// The word does not begin with an ASCII capital.
    InitialNotCapital(alloc::string::String),
    /// The word holds more than ASCII letters and digits.
    NotLetterOrDigit(alloc::string::String),
    /// The word is a fixed variant's, which is never added.
    Fixed(alloc::string::String),
    /// The word was added before.
    AlreadyAdded(alloc::string::String),
    /// The value's word was never added.
    NeverAdded(alloc::string::String),
}
#[rustfmt::skip]
impl Role_Refusal {
    /// A variant's word: an ASCII capital, then ASCII letters and digits.
    pub fn worded(word: &str) -> ::core::result::Result<(), Self> {
        let mut glyphs = word.chars();
        match glyphs.next() {
            None => Err(Self::Empty),
            Some(initial) if !initial.is_ascii_uppercase() => {
                Err(Self::InitialNotCapital(word.to_owned()))
            }
            Some(_) if !glyphs.all(|glyph| glyph.is_ascii_alphanumeric()) => {
                Err(Self::NotLetterOrDigit(word.to_owned()))
            }
            Some(_) => Ok(()),
        }
    }
}
#[rustfmt::skip]
impl Role {
    /// The variants held from the start, in their order.
    pub const FIXED: &'static [&'static str] = &[
        "Direction",
        "Design",
        "Code",
        "Audit",
        "Operation",
    ];
    /// The value a word names: a fixed word its fixed variant,
    /// any other word an added one.
    pub fn named(
        word: &str,
        carried: Domain,
    ) -> ::core::result::Result<Self, Role_Refusal> {
        Role_Refusal::worded(word)?;
        Ok(
            match word {
                "Direction" => Self::Direction(carried),
                "Design" => Self::Design(carried),
                "Code" => Self::Code(carried),
                "Audit" => Self::Audit(carried),
                "Operation" => Self::Operation(carried),
                _ => {
                    Self::Added(Role_Added {
                        variant_name: word.to_owned(),
                        carried,
                    })
                }
            },
        )
    }
    /// The word the value is a variant by.
    pub fn variant_name(&self) -> &str {
        match self {
            Self::Direction(_) => "Direction",
            Self::Design(_) => "Design",
            Self::Code(_) => "Code",
            Self::Audit(_) => "Audit",
            Self::Operation(_) => "Operation",
            Self::Added(added) => &added.variant_name,
        }
    }
    /// What the value carries.
    pub fn carried(&self) -> &Domain {
        match self {
            Self::Direction(carried)
            | Self::Design(carried)
            | Self::Code(carried)
            | Self::Audit(carried)
            | Self::Operation(carried) => carried,
            Self::Added(added) => &added.carried,
        }
    }
}
#[rustfmt::skip]
impl Role_Added {
    /// The word the variant was added by.
    pub fn variant_name(&self) -> &str {
        &self.variant_name
    }
    /// What the variant carries.
    pub fn carried(&self) -> &Domain {
        &self.carried
    }
}
#[rustfmt::skip]
impl Role_Variants {
    /// The words added, in the order they were added.
    pub fn added(&self) -> &[alloc::string::String] {
        &self.added
    }
    /// Whether the word is a fixed variant's or was added.
    pub fn holds(&self, word: &str) -> bool {
        Role::FIXED.contains(&word) || self.added.iter().any(|added| added == word)
    }
    /// Adds a word, refusing one that is not a word, a fixed
    /// variant's, or added before.
    pub fn add(&mut self, word: &str) -> ::core::result::Result<(), Role_Refusal> {
        Role_Refusal::worded(word)?;
        if Role::FIXED.contains(&word) {
            return Err(Role_Refusal::Fixed(word.to_owned()));
        }
        if self.holds(word) {
            return Err(Role_Refusal::AlreadyAdded(word.to_owned()));
        }
        self.added.push(word.to_owned());
        Ok(())
    }
    /// Whether the value's own word is fixed or added; what it
    /// carries is not looked at.
    pub fn admits(&self, value: &Role) -> ::core::result::Result<(), Role_Refusal> {
        let word = value.variant_name();
        if self.holds(word) {
            Ok(())
        } else {
            Err(Role_Refusal::NeverAdded(word.to_owned()))
        }
    }
}
#[rustfmt::skip]
#[cfg(feature = "datom")]
impl datom_codec::Datomizable for Role {
    fn datomize(&self, at: datom_codec::Path) -> datom_codec::Datom {
        use datom_codec::{Branchable, Variantizing};
        <Domain as datom_codec::Datomizable>::datomize(self.carried(), at.child(1))
            .named_variant(at, self.variant_name())
    }
}
#[rustfmt::skip]
#[cfg(feature = "datom")]
impl datom_codec::Composing for Role {
    fn compose(
        datom: &datom_codec::Datom,
        budget: &mut datom_codec::Budget,
    ) -> ::core::result::Result<Self, datom_codec::Error> {
        use datom_codec::{Composing, ErrorRaising, Variantizing};
        let (word, body) = datom.variant(budget, "Variant")?;
        let carried = <Domain as Composing>::compose(body, budget)?;
        Self::named(word, carried)
            .map_err(|_| {
                datom_codec::Error::composition(
                    datom.path.clone(),
                    datom_codec::ErrorKind::Value {
                        expected: "Role".to_owned(),
                        value: word.to_owned(),
                    },
                )
            })
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Model {
    Opus,
    Sol,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Faculty {
    pub role: Role,
    pub model: Model,
    pub domain_option: core::option::Option<Domain>,
}
