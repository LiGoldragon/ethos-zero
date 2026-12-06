#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
/// An enum whose variants are added while the Nexus runs.
#[rustfmt::skip]
pub trait Extensible: Sized {
    /// What every variant carries, the added ones too: the one
    /// type, or `()`.
    type Carried;
    /// The variants held from the start, in their order.
    const FIXED: &'static [&'static str];
    /// The value a word names, carrying `carried`: a fixed word
    /// its fixed variant, any other word an added one.
    fn named(
        word: &str,
        carried: Self::Carried,
    ) -> ::core::result::Result<Self, ExtensibleRefusal>;
    /// The word the value is a variant by.
    fn variant_name(&self) -> &str;
    /// What the value carries.
    fn carried(&self) -> &Self::Carried;
}
/// Why a word is not a variant of an extensible enum, or not added
/// to it.
#[rustfmt::skip]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ExtensibleRefusal {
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
/// A variant's word: an ASCII capital, then ASCII letters and digits.
#[rustfmt::skip]
pub trait ExtensibleWording {
    fn worded(&self) -> ::core::result::Result<(), ExtensibleRefusal>;
}
#[rustfmt::skip]
impl ExtensibleWording for str {
    fn worded(&self) -> ::core::result::Result<(), ExtensibleRefusal> {
        let mut glyphs = self.chars();
        match glyphs.next() {
            None => Err(ExtensibleRefusal::Empty),
            Some(initial) if !initial.is_ascii_uppercase() => {
                Err(
                    ExtensibleRefusal::InitialNotCapital(
                        alloc::string::String::from(self),
                    ),
                )
            }
            Some(_) if !glyphs.all(|glyph| glyph.is_ascii_alphanumeric()) => {
                Err(
                    ExtensibleRefusal::NotLetterOrDigit(
                        alloc::string::String::from(self),
                    ),
                )
            }
            Some(_) => Ok(()),
        }
    }
}
/// The words added to one extensible enum while the Nexus runs,
/// in the order they were added.
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ExtensibleVariants<E> {
    added: alloc::vec::Vec<alloc::string::String>,
    of: ::core::marker::PhantomData<E>,
}
#[rustfmt::skip]
impl<E> Default for ExtensibleVariants<E> {
    fn default() -> Self {
        Self {
            added: alloc::vec::Vec::new(),
            of: ::core::marker::PhantomData,
        }
    }
}
/// What a Nexus asks of the words it added to one extensible enum.
#[rustfmt::skip]
pub trait ExtensibleRegistering<E> {
    /// The words added, in the order they were added.
    fn added(&self) -> &[alloc::string::String];
    /// Whether the word is a fixed variant's or was added.
    fn holds(&self, word: &str) -> bool;
    /// Adds a word, refusing one that is not a word, a fixed
    /// variant's, or added before.
    fn add(&mut self, word: &str) -> ::core::result::Result<(), ExtensibleRefusal>;
    /// Whether the value's own word is fixed or added; what it
    /// carries is not looked at.
    fn admits(&self, value: &E) -> ::core::result::Result<(), ExtensibleRefusal>;
}
#[rustfmt::skip]
impl<E: Extensible> ExtensibleRegistering<E> for ExtensibleVariants<E> {
    fn added(&self) -> &[alloc::string::String] {
        &self.added
    }
    fn holds(&self, word: &str) -> bool {
        E::FIXED.contains(&word) || self.added.iter().any(|added| added == word)
    }
    fn add(&mut self, word: &str) -> ::core::result::Result<(), ExtensibleRefusal> {
        word.worded()?;
        if E::FIXED.contains(&word) {
            return Err(ExtensibleRefusal::Fixed(alloc::string::String::from(word)));
        }
        if self.holds(word) {
            return Err(
                ExtensibleRefusal::AlreadyAdded(alloc::string::String::from(word)),
            );
        }
        self.added.push(alloc::string::String::from(word));
        Ok(())
    }
    fn admits(&self, value: &E) -> ::core::result::Result<(), ExtensibleRefusal> {
        let word = value.variant_name();
        if self.holds(word) {
            Ok(())
        } else {
            Err(ExtensibleRefusal::NeverAdded(alloc::string::String::from(word)))
        }
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Domain {
    System,
    Added(Domain_Added),
}
/// A variant added while the Nexus runs: its word, never a fixed
/// variant's, and what it carries.
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Domain_Added {
    variant_name: alloc::string::String,
    carried: (),
}
#[rustfmt::skip]
impl Extensible for Domain {
    type Carried = ();
    const FIXED: &'static [&'static str] = &["System"];
    fn named(
        word: &str,
        carried: (),
    ) -> ::core::result::Result<Self, ExtensibleRefusal> {
        ExtensibleWording::worded(word)?;
        Ok(
            match word {
                "System" => Self::System,
                _ => {
                    Self::Added(Domain_Added {
                        variant_name: alloc::string::String::from(word),
                        carried,
                    })
                }
            },
        )
    }
    fn variant_name(&self) -> &str {
        match self {
            Self::System => "System",
            Self::Added(added) => &added.variant_name,
        }
    }
    fn carried(&self) -> &() {
        match self {
            Self::System => &(),
            Self::Added(added) => &added.carried,
        }
    }
}
#[rustfmt::skip]
#[cfg(feature = "datom")]
impl datom_codec::Datomizable for Domain {
    fn datomize(&self, at: datom_codec::Path) -> datom_codec::Datom {
        datom_codec::Datom {
            path: at,
            form: datom_codec::Form::Bare(
                alloc::string::String::from(Extensible::variant_name(self)),
            ),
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
                        expected: alloc::string::String::from("Bare"),
                        found: alloc::string::String::from(datom.form.form_name()),
                    },
                ),
            );
        };
        <Self as Extensible>::named(word, ())
            .map_err(|_| {
                datom_codec::Error::composition(
                    datom.path.clone(),
                    datom_codec::ErrorKind::Value {
                        expected: alloc::string::String::from("Domain"),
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
/// A variant added while the Nexus runs: its word, never a fixed
/// variant's, and what it carries.
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Role_Added {
    variant_name: alloc::string::String,
    carried: Domain,
}
#[rustfmt::skip]
impl Extensible for Role {
    type Carried = Domain;
    const FIXED: &'static [&'static str] = &[
        "Direction",
        "Design",
        "Code",
        "Audit",
        "Operation",
    ];
    fn named(
        word: &str,
        carried: Domain,
    ) -> ::core::result::Result<Self, ExtensibleRefusal> {
        ExtensibleWording::worded(word)?;
        Ok(
            match word {
                "Direction" => Self::Direction(carried),
                "Design" => Self::Design(carried),
                "Code" => Self::Code(carried),
                "Audit" => Self::Audit(carried),
                "Operation" => Self::Operation(carried),
                _ => {
                    Self::Added(Role_Added {
                        variant_name: alloc::string::String::from(word),
                        carried,
                    })
                }
            },
        )
    }
    fn variant_name(&self) -> &str {
        match self {
            Self::Direction(_) => "Direction",
            Self::Design(_) => "Design",
            Self::Code(_) => "Code",
            Self::Audit(_) => "Audit",
            Self::Operation(_) => "Operation",
            Self::Added(added) => &added.variant_name,
        }
    }
    fn carried(&self) -> &Domain {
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
#[cfg(feature = "datom")]
impl datom_codec::Datomizable for Role {
    fn datomize(&self, at: datom_codec::Path) -> datom_codec::Datom {
        use datom_codec::{Branchable, Variantizing};
        <Domain as datom_codec::Datomizable>::datomize(
                Extensible::carried(self),
                at.child(1),
            )
            .named_variant(at, Extensible::variant_name(self))
    }
}
#[rustfmt::skip]
#[cfg(feature = "datom")]
impl datom_codec::Composing for Role {
    fn compose(
        datom: &datom_codec::Datom,
        budget: &mut datom_codec::Budget,
    ) -> ::core::result::Result<Self, datom_codec::Error> {
        use datom_codec::{ErrorRaising, Variantizing};
        let (word, body) = datom.variant(budget, "Variant")?;
        let carried = <Domain as datom_codec::Composing>::compose(body, budget)?;
        <Self as Extensible>::named(word, carried)
            .map_err(|_| {
                datom_codec::Error::composition(
                    datom.path.clone(),
                    datom_codec::ErrorKind::Value {
                        expected: alloc::string::String::from("Role"),
                        value: alloc::string::String::from(word),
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
