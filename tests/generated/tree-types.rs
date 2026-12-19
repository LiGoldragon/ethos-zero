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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(
    serialize_bounds(
        __S:rkyv::ser::Writer+rkyv::ser::Allocator,
        __S::Error:rkyv::rancor::Source
    )
)]
#[rkyv(deserialize_bounds(__D::Error:rkyv::rancor::Source))]
#[rkyv(
    bytecheck(
        bounds(__C:rkyv::validation::ArchiveContext, __C::Error:rkyv::rancor::Source)
    )
)]
pub struct Node_Data {
    #[rkyv(omit_bounds)]
    pub first_tree: alloc::boxed::Box<Tree>,
    #[rkyv(omit_bounds)]
    pub second_tree: alloc::boxed::Box<Tree>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(
    serialize_bounds(
        __S:rkyv::ser::Writer+rkyv::ser::Allocator,
        __S::Error:rkyv::rancor::Source
    )
)]
#[rkyv(deserialize_bounds(__D::Error:rkyv::rancor::Source))]
#[rkyv(
    bytecheck(
        bounds(__C:rkyv::validation::ArchiveContext, __C::Error:rkyv::rancor::Source)
    )
)]
pub enum Tree {
    Leaf(i64),
    Node(Node_Data),
    Many(#[rkyv(omit_bounds)] alloc::vec::Vec<Tree>),
    Maybe(#[rkyv(omit_bounds)] core::option::Option<alloc::boxed::Box<Tree>>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(
    serialize_bounds(
        __S:rkyv::ser::Writer+rkyv::ser::Allocator,
        __S::Error:rkyv::rancor::Source
    )
)]
#[rkyv(deserialize_bounds(__D::Error:rkyv::rancor::Source))]
#[rkyv(
    bytecheck(
        bounds(__C:rkyv::validation::ArchiveContext, __C::Error:rkyv::rancor::Source)
    )
)]
pub struct Chain {
    pub string: alloc::string::String,
    #[rkyv(omit_bounds)]
    pub chain_option: core::option::Option<alloc::boxed::Box<Chain>>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(
    serialize_bounds(
        __S:rkyv::ser::Writer+rkyv::ser::Allocator,
        __S::Error:rkyv::rancor::Source
    )
)]
#[rkyv(deserialize_bounds(__D::Error:rkyv::rancor::Source))]
#[rkyv(
    bytecheck(
        bounds(__C:rkyv::validation::ArchiveContext, __C::Error:rkyv::rancor::Source)
    )
)]
pub struct Twin {
    #[rkyv(omit_bounds)]
    pub first_twig: Twig,
    #[rkyv(omit_bounds)]
    pub second_twig: Twig,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(
    serialize_bounds(
        __S:rkyv::ser::Writer+rkyv::ser::Allocator,
        __S::Error:rkyv::rancor::Source
    )
)]
#[rkyv(deserialize_bounds(__D::Error:rkyv::rancor::Source))]
#[rkyv(
    bytecheck(
        bounds(__C:rkyv::validation::ArchiveContext, __C::Error:rkyv::rancor::Source)
    )
)]
pub enum Twig {
    Tip,
    Grow(#[rkyv(omit_bounds)] alloc::boxed::Box<Twin>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(
    serialize_bounds(
        __S:rkyv::ser::Writer+rkyv::ser::Allocator,
        __S::Error:rkyv::rancor::Source
    )
)]
#[rkyv(deserialize_bounds(__D::Error:rkyv::rancor::Source))]
#[rkyv(
    bytecheck(
        bounds(__C:rkyv::validation::ArchiveContext, __C::Error:rkyv::rancor::Source)
    )
)]
pub enum Knot {
    End,
    Loop(#[rkyv(omit_bounds)] Loop),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(
    serialize_bounds(
        __S:rkyv::ser::Writer+rkyv::ser::Allocator,
        __S::Error:rkyv::rancor::Source
    )
)]
#[rkyv(deserialize_bounds(__D::Error:rkyv::rancor::Source))]
#[rkyv(
    bytecheck(
        bounds(__C:rkyv::validation::ArchiveContext, __C::Error:rkyv::rancor::Source)
    )
)]
pub struct Loop {
    #[rkyv(omit_bounds)]
    pub knot: alloc::boxed::Box<Knot>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Forest(pub alloc::vec::Vec<Tree>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Wrapped {
    pub integer_option: core::option::Option<i64>,
    pub string_integer_result: core::result::Result<alloc::string::String, i64>,
    pub string_option_vector: alloc::vec::Vec<
        core::option::Option<alloc::string::String>,
    >,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum A_Data {
    X,
    Y(i64),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct B_Data {
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Nested {
    A(A_Data),
    B(B_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Deep(
    pub alloc::vec::Vec<
        alloc::vec::Vec<
            alloc::vec::Vec<
                core::option::Option<core::result::Result<alloc::string::String, i64>>,
            >,
        >,
    >,
);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Plant(Tree),
    Twine(Twin),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Planted(Forest),
    Twined(Twig),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn plant(&self, tree: &Tree) -> core::result::Result<Forest, Output>;
    fn twine(&self, twin: &Twin) -> core::result::Result<Twig, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Plant(carried) => {
                nexus.plant(carried).map_or_else(|refusal| refusal, Output::Planted)
            }
            Input::Twine(carried) => {
                nexus.twine(carried).map_or_else(|refusal| refusal, Output::Twined)
            }
        }
    }
}
#[rustfmt::skip]
impl ::signal::Contracted for Tree {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3248044842098114963i64),
        &[
            ::signal::ContractDigest(-8812495556760885387i64),
            ::signal::ContractDigest(-8812495556760885387i64),
            ::signal::ContractDigest(-8812495556760885387i64),
            ::signal::ContractDigest(-8812495556760885387i64),
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Chain {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7077436659237773636i64),
        &[::signal::ContractDigest(7422908400804004534i64)],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Twin {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(1154179792604461262i64),
        &[
            ::signal::Handshake::composed(
                ::signal::ContractDigest(775247196882339909i64),
                &[::signal::ContractDigest(-6949586408505203821i64)],
            ),
            ::signal::Handshake::composed(
                ::signal::ContractDigest(775247196882339909i64),
                &[::signal::ContractDigest(-6949586408505203821i64)],
            ),
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Twig {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(775247196882339909i64),
        &[
            ::signal::Handshake::composed(
                ::signal::ContractDigest(1154179792604461262i64),
                &[
                    ::signal::ContractDigest(-6949578711923806344i64),
                    ::signal::ContractDigest(-6949578711923806344i64),
                ],
            ),
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Knot {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-534373222749092101i64),
        &[
            ::signal::Handshake::composed(
                ::signal::ContractDigest(-2279360803174960630i64),
                &[::signal::ContractDigest(8614753722988906519i64)],
            ),
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Loop {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2279360803174960630i64),
        &[
            ::signal::Handshake::composed(
                ::signal::ContractDigest(-534373222749092101i64),
                &[::signal::ContractDigest(5692239542619575243i64)],
            ),
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Forest {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2503126950615955012i64),
        &[<Tree as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Wrapped {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5720286358235283257i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Nested {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-8352276754782834190i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Deep {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4620685517740322872i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5531959138850471276i64),
        &[
            <Tree as ::signal::Contracted>::CONTRACT_DIGEST,
            <Twin as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = ::signal::Handshake::composed(
        <Input as ::signal::Contracted>::CONTRACT_DIGEST,
        &[<Output as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Output {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3668706046211067160i64),
        &[
            <Forest as ::signal::Contracted>::CONTRACT_DIGEST,
            <Twig as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
