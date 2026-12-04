use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::TypeId;
use core::fmt;

use smallvec::SmallVec;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::print::Printer;
use crate::{BlockId, RegionId, ValueId};
use crate::parse::{Fields, Parser, R};

pub use crate::text::Str;

keywords! {
    pub enum Signedness { Signless = "i", Signed = "si", Unsigned = "ui" }

    pub enum ShapedKind { Tensor = "tensor", MemRef = "memref", Vector = "vector" }

    pub enum FloatKind {
        F4E2M1FN = "f4E2M1FN", F6E2M3FN = "f6E2M3FN", F6E3M2FN = "f6E3M2FN", F8E5M2 = "f8E5M2", F8E4M3 = "f8E4M3",
        F8E4M3FN = "f8E4M3FN", F8E5M2FNUZ = "f8E5M2FNUZ", F8E4M3FNUZ = "f8E4M3FNUZ", F8E4M3B11FNUZ = "f8E4M3B11FNUZ",
        F8E3M4 = "f8E3M4", F8E8M0FNU = "f8E8M0FNU", BF16 = "bf16", F16 = "f16", TF32 = "tf32", F32 = "f32", F64 = "f64",
        F80 = "f80", F128 = "f128",
    }
}

/// A file of MLIR: its items, and the IR their ops' blocks and regions are in
#[derive(Debug, Clone, Default)]
pub struct Module<'a> {
    pub items: Vec<Item<'a>>,
    /// The blocks and regions of the items' ops, and the names of their values and blocks
    pub ir: crate::Ir<'a>,
}

ast! {
    pub enum Item<'a> {
        AttrAlias { name: Str<'a>, value: Attribute<'a> },
        TypeAlias { name: Str<'a>, ty: Type<'a> },
        Metadata { body: Str<'a> },
        Op(Operation<'a>),
    }

    /// An op: its values, blocks and regions are ids of the [`Ir`](crate::Ir) that holds it
    #[derive(Default)]
    pub struct Operation<'a> {
        pub results: Vec<ValueId>,
        pub name: Str<'a>,
        pub operands: Vec<ValueId>,
        pub successors: Vec<BlockId>,
        pub properties: Option<Attribute<'a>>,
        pub regions: Vec<RegionId>,
        pub attributes: Vec<NamedAttr<'a>>,
        pub ty: FunctionType<'a>,
        pub loc: Option<Str<'a>>,
    }

    pub struct BlockArg<'a> {
        pub value: ValueId,
        pub ty: Type<'a>,
        pub loc: Option<Str<'a>>,
    }

    pub struct NamedAttr<'a> {
        pub name: Str<'a>,
        pub value: Option<Attribute<'a>>,
    }

    #[derive(Default)]
    pub struct FunctionType<'a> {
        pub inputs: Vec<Type<'a>>,
        pub results: Vec<Type<'a>>,
    }

    pub enum Dim {
        Static(i64),
        Dynamic,
        Scalable(i64),
    }

    pub struct Shaped<'a> {
        pub kind: ShapedKind,
        pub shape: Option<Vec<Dim>>,
        pub elem: Box<Type<'a>>,
        pub extras: Vec<Attribute<'a>>,
    }

    pub struct Extended<'a> {
        pub name: Str<'a>,
        pub body: Option<Str<'a>>,
        pub params: Vec<Attribute<'a>>,
    }

    pub enum Type<'a> {
        Integer { signedness: Signedness, width: u32 },
        Float(FloatKind),
        Index,
        NoneType,
        Token,
        Complex(Box<Type<'a>>),
        Tuple(Box<[Type<'a>]>),
        Function(Box<FunctionType<'a>>),
        Shaped(Box<Shaped<'a>>),
        Extended(Box<Extended<'a>>),
    }

    pub enum Attribute<'a> {
        Unit,
        Bool(bool),
        Int { lit: Str<'a>, ty: Option<Type<'a>> },
        Float { lit: Str<'a>, ty: Option<Type<'a>> },
        Str { lit: Str<'a>, ty: Option<Type<'a>> },
        Type(Type<'a>),
        Array(Vec<Attribute<'a>>),
        Dict(Vec<NamedAttr<'a>>),
        SymbolRef(Vec<Str<'a>>),
        DenseArray { ty: Type<'a>, values: Box<[Str<'a>]> },
        Builtin { name: Str<'a>, body: Str<'a>, ty: Option<Type<'a>> },
        Extended { ext: Box<Extended<'a>>, ty: Option<Type<'a>> },
    }
}

/// `none`: what an op struct built with `Default` holds until its types are set
impl Default for Type<'_> {
    #[inline]
    fn default() -> Self {
        Type::NoneType
    }
}

/// The unit attribute
impl Default for Attribute<'_> {
    #[inline]
    fn default() -> Self {
        Attribute::Unit
    }
}

impl Extended<'_> {
    #[inline]
    pub fn inner(&self) -> Option<&str> {
        self.body.as_deref()?.strip_prefix('<')?.strip_suffix('>')
    }

    /// The domain of an `!smt.array<[domain -> range]>`, the domain types of an
    /// `!smt.func<(domain..) range>`
    pub fn smt_domain(&self) -> Option<alloc::vec::Vec<Type<'static>>> {
        if self.name == "smt.func" {
            let inner = self.inner()?.trim();
            return crate::Parser::read(inner, |p| {
                p.expect("(")?;
                let ts = if p.eat(")") { alloc::vec::Vec::new() } else { p.list(")", crate::Parser::ty)? };
                p.ty()?;
                Ok(ts.into_iter().map(|t| t.owned()).collect())
            })
            .ok();
        }
        let domain = self.inner()?.trim().strip_prefix('[')?.strip_suffix(']')?.split_once("->")?.0;
        crate::Parser::read(domain.trim(), |p| p.ty()).ok().map(|t| alloc::vec![t.owned()])
    }

    pub fn shaped_elem(&self) -> Option<Type<'static>> {
        // `!wasmssa<local ref to t>`: `t`
        if self.name == "wasmssa"
            && let Some(t) = self.inner()?.strip_prefix("local ref to ")
        {
            return crate::Parser::read(t.trim(), |p| p.ty()).ok().map(|t| t.owned());
        }
        // `!smt.array<[domain -> range]>` and `!smt.func<(domain..) range>`: the range
        if self.name == "smt.array" {
            let range = self.inner()?.trim().strip_prefix('[')?.strip_suffix(']')?.rsplit_once("->")?.1;
            return crate::Parser::read(range.trim(), |p| p.ty()).ok().map(|t| t.owned());
        }
        if self.name == "smt.func" {
            let inner = self.inner()?.trim().strip_prefix('(')?;
            let mut depth = 0usize;
            let close = inner.char_indices().find_map(|(i, c)| match c {
                '(' | '<' | '[' => { depth += 1; None }
                ')' if depth == 0 => Some(i),
                ')' | '>' | ']' => { depth = depth.saturating_sub(1); None }
                _ => None,
            })?;
            return crate::Parser::read(inner[close + 1..].trim(), |p| p.ty()).ok().map(|t| t.owned());
        }
        let body = self.body.as_deref()?.strip_prefix('<')?;
        let mut depth = 0usize;
        let end = body.char_indices().find_map(|(i, c)| {
            match c {
                '<' | '(' | '[' | '{' => depth += 1,
                '>' | ')' | ']' | '}' if depth == 0 => return Some(i),
                '>' | ')' | ']' | '}' => depth -= 1,
                ',' if depth == 0 => return Some(i),
                _ => {}
            }
            None
        })?;
        if let Ok(t) = crate::Parser::read(body[..end].trim(), |p| p.ty()) {
            return Some(t.owned());
        }
        let shaped = format!("vector<{}>", body[..end].trim());
        match crate::Parser::read(&shaped, |p| p.ty()).ok()? {
            Type::Shaped(s) => Some(s.elem.owned()),
            _ => None,
        }
    }
}

impl Operation<'_> {
    pub(crate) fn shrink_to_fit(&mut self) {
        self.results.shrink_to_fit();
        self.operands.shrink_to_fit();
        self.successors.shrink_to_fit();
        self.regions.shrink_to_fit();
        self.attributes.shrink_to_fit();
        if let Some(Attribute::Dict(d)) = &mut self.properties {
            d.shrink_to_fit();
        }
        self.ty.inputs.shrink_to_fit();
        self.ty.results.shrink_to_fit();
    }
}

impl Type<'_> {
    pub const I1: Type<'static> = Type::Integer { signedness: Signedness::Signless, width: 1 };

    #[inline]
    pub const fn int(width: u32) -> Type<'static> {
        Type::Integer { signedness: Signedness::Signless, width }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{line}:{col}: {msg}")]
pub struct ParseError {
    pub offset: usize,
    pub line: usize,
    pub col: usize,
    pub msg: String,
}

impl ParseError {
    pub fn at(src: &str, offset: usize, msg: impl Into<String>) -> Self {
        let before = &src[..offset.min(src.len())];
        let line = before.matches('\n').count() + 1;
        let col = offset - before.rfind('\n').map_or(0, |i| i + 1) + 1;
        Self { offset, line, col, msg: msg.into() }
    }

    #[inline]
    pub fn unplaced(offset: usize, msg: impl Into<String>) -> Self {
        Self { offset, line: 0, col: 0, msg: msg.into() }
    }

    pub fn placed(self, src: &str) -> Self {
        match self.line {
            0 => Self::at(src, self.offset, self.msg),
            _ => self,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Error(pub String);

impl From<&str> for Error {
    #[inline]
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}

impl From<String> for Error {
    #[inline]
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl serde::ser::Error for Error {
    #[inline]
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self(format!("{msg}"))
    }
}

impl serde::de::Error for Error {
    #[inline]
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self(format!("{msg}"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SymKind {
    Type,
    Attr,
}

impl SymKind {
    pub const fn sigil(self) -> char {
        match self {
            Self::Type => '!',
            Self::Attr => '#',
        }
    }
}

pub trait Print {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result;
}

pub trait Parse: Sized {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self>;
}

/// What a typed op is, the same for each of its values
#[derive(Debug, Clone, Copy)]
pub struct OpSpec {
    pub name: &'static str,
    pub keys: &'static [&'static str],
    pub fields: &'static [Field],
    pub format: &'static str,
    pub custom: bool,
    pub segments: Segments,
    /// What `#[mlir::op(.., traits(..), effects(..))]` declares
    pub traits: crate::Traits,
    /// The ODS constraint of each inherent attribute (`#[mlir::op(.., ods(..))]`)
    pub ods: &'static [(&'static str, crate::OdsAttr<'static>)],
    /// The kind of each operand's and result's type ODS asks for (`#[mlir::op(.., kinds(..))]`);
    /// `None`: not checked
    pub operand_kinds: Option<&'static [crate::OdsKind]>,
    pub result_kinds: Option<&'static [crate::OdsKind]>,
}

impl OpSpec {
    /// The names of the op's inherent attributes: its property fields (the sizes of its variadic
    /// groups, `operandSegmentSizes` / `resultSegmentSizes`, are [`segments`](Self::segments))
    pub fn inherent(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.fields.iter().filter(|f| matches!(f.role, Role::Prop { .. })).map(|f| f.name)
    }

    /// Whether `name` is one of the op's inherent attributes
    #[inline]
    pub fn is_inherent(&self, name: &str) -> bool {
        self.inherent().any(|n| n == name)
    }
}

/// Which sizes of its variadic groups an op carries as properties: `operandSegmentSizes`
/// (`AttrSizedOperandSegments`), `resultSegmentSizes` (`AttrSizedResultSegments`). Several
/// variadic groups without them are the same size each (`SameVariadic*Size`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Segments {
    pub operands: bool,
    pub results: bool,
}

/// An op: a struct of `#[mlir::op]`. It is object safe: `Box<dyn Op<'a>>` holds any, and
/// [`downcast_ref`] gets the struct back. An [`Operation`] is not one: it is the form any op
/// takes in text, and the one an op of no struct keeps.
///
/// Operands, results, successors and regions come in groups, in the order the op declares
/// them: a group is one field (one id, or a `Vec` of them for a variadic one).
///
/// # Safety
///
/// `type_key` is the `TypeId` of `Self` with each lifetime `'static`, and `static_key` the
/// same; a type with a lifetime `'x` implements `Op<'x>` alone. [`downcast_ref`] relies on
/// both; `#[mlir::op]` writes the impl so.
pub unsafe trait Op<'a>: Print + Send + Sync + 'a {
    fn spec() -> &'static OpSpec
    where
        Self: Sized;

    fn static_key() -> TypeId
    where
        Self: Sized;

    /// Turns `op` into this struct, or gives it back with why not
    #[allow(clippy::type_complexity)]
    fn build<'b>(op: Operation<'b>) -> Result<Box<dyn Op<'b> + 'b>, (Error, Operation<'b>)>
    where
        Self: Sized;

    fn from_fields(f: &mut Fields) -> Result<Self, Error>
    where
        Self: Sized;

    fn into_fields(self) -> Result<Vec<(&'static str, Content)>, Error>
    where
        Self: Sized;

    fn fields(&self) -> Result<Vec<(&'static str, Content)>, Error>
    where
        Self: Sized;

    fn name(&self) -> &str;

    /// What `#[mlir::op]` declares of the op's traits and effects ([`OpTraits::TRAITS`](crate::OpTraits))
    fn traits(&self) -> crate::Traits;

    fn type_key(&self) -> TypeId;

    /// The operands, result types, successors and regions, a slice for each group, and the
    /// discardable attributes and location
    fn parts(&self) -> Parts<'_, 'a>;

    /// As [`parts`](Self::parts), to change in place
    fn parts_mut(&mut self) -> PartsMut<'_, 'a>;

    /// The attribute `name`: a property field, else one of the dictionary
    fn attr(&self, name: &str) -> Option<Attribute<'a>>;

    /// Sets `name` (`None` takes it away): a property field if the op has one of the name (an
    /// error if `a` is not of its kind, or it cannot be without), else the dictionary
    fn set_attr(&mut self, name: &str, a: Option<Attribute<'a>>) -> Result<(), Error>;

    /// The op as an [`Operation`], its results left for the caller
    fn to_operation(&self) -> Result<Operation<'a>, Error>;

    fn clone_box(&self) -> Box<dyn Op<'a> + 'a>;

    /// Whether `other` is the same op with the same fields
    fn eq_dyn(&self, other: &dyn Op<'a>) -> bool;

    #[inline]
    fn serialize_fields<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error>
    where
        Self: Sized,
    {
        Content::Struct(Self::spec().name, self.fields().map_err(serde::ser::Error::custom)?).serialize(s)
    }

    #[inline]
    fn into_content(self) -> Result<Content, Error>
    where
        Self: Sized,
    {
        Ok(Content::Struct(Self::spec().name, self.into_fields()?))
    }

    #[inline]
    fn from_content(c: Content) -> Result<Self, Error>
    where
        Self: Sized,
    {
        Self::from_fields(&mut Fields::try_from(c)?)
    }

    #[inline]
    fn print_generic(&self, p: &mut Printer<'_, '_>) -> fmt::Result
    where
        Self: Sized,
    {
        p.generic(&Operation::of_op(self).map_err(|_| fmt::Error)?)
    }

    #[inline]
    fn owned<'b, B: Op<'b>>(borrowed: B, p: &mut Parser<'_, '_>) -> R<Self>
    where
        Self: Sized,
    {
        borrowed.into_content().and_then(Self::from_content).or_else(|e| p.err(e.0))
    }

    fn print_by_format(&self, p: &mut Printer<'_, '_>) -> fmt::Result
    where
        Self: Sized,
    {
        if !Self::spec().custom {
            return self.print_generic(p);
        }
        Format::of::<Self>().map_err(|_| fmt::Error)?.print(self, p)
    }

    fn parse_by_format(p: &mut Parser<'_, '_>) -> R<Self>
    where
        Self: Sized,
    {
        if !Self::spec().custom {
            return p.err(format!("`{}` has no custom form", Self::spec().name));
        }
        Format::of::<Self>().or_else(|e| p.err(e.0))?.parse(p)
    }
}

/// An [`Operation`] is the form an op takes in text, never an op
impl<'a> !Op<'a> for Operation<'a> {}

/// The groups of an op, in the order it declares them: one slice for each field
#[derive(Debug, Default)]
pub struct Parts<'s, 'a> {
    pub operands: SmallVec<[&'s [ValueId]; 4]>,
    pub results: SmallVec<[&'s [Type<'a>]; 2]>,
    pub successors: SmallVec<[&'s [BlockId]; 2]>,
    pub regions: SmallVec<[&'s [RegionId]; 2]>,
    pub attrs: &'s [NamedAttr<'a>],
    pub loc: Option<&'s Str<'a>>,
}

/// [`Parts`] to change in place
#[derive(Debug, Default)]
pub struct PartsMut<'s, 'a> {
    pub operands: SmallVec<[&'s mut [ValueId]; 4]>,
    pub results: SmallVec<[&'s mut [Type<'a>]; 2]>,
    pub successors: SmallVec<[&'s mut [BlockId]; 2]>,
    pub regions: SmallVec<[&'s mut [RegionId]; 2]>,
    pub attrs: Option<&'s mut Vec<NamedAttr<'a>>>,
    pub loc: Option<&'s mut Option<Str<'a>>>,
}

impl<'s, 'a> Parts<'s, 'a> {
    #[inline]
    pub fn operands(&self) -> impl Iterator<Item = ValueId> + '_ {
        self.operands.iter().flat_map(|g| g.iter().copied())
    }

    #[inline]
    pub fn result_types(&self) -> impl Iterator<Item = &Type<'a>> + '_ {
        self.results.iter().flat_map(|g| g.iter())
    }

    #[inline]
    pub fn successors(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.successors.iter().flat_map(|g| g.iter().copied())
    }

    #[inline]
    pub fn regions(&self) -> impl Iterator<Item = RegionId> + '_ {
        self.regions.iter().flat_map(|g| g.iter().copied())
    }
}

impl<'s, 'a> PartsMut<'s, 'a> {
    #[inline]
    pub fn operands(&mut self) -> impl Iterator<Item = &mut ValueId> + '_ {
        self.operands.iter_mut().flat_map(|g| g.iter_mut())
    }

    #[inline]
    pub fn successors(&mut self) -> impl Iterator<Item = &mut BlockId> + '_ {
        self.successors.iter_mut().flat_map(|g| g.iter_mut())
    }

    #[inline]
    pub fn regions(&mut self) -> impl Iterator<Item = &mut RegionId> + '_ {
        self.regions.iter_mut().flat_map(|g| g.iter_mut())
    }
}

/// The attribute of `a`: [`Attribute::Unit`] where it has no value
#[doc(hidden)]
#[inline]
pub fn __value_of<'a>(a: &NamedAttr<'a>) -> Attribute<'a> {
    a.value.clone().unwrap_or(Attribute::Unit)
}

/// Sets or takes away `name` in `attrs`
#[doc(hidden)]
pub fn __set_in<'a>(attrs: &mut Vec<NamedAttr<'a>>, name: &str, a: Option<Attribute<'a>>) {
    let at = attrs.iter().position(|p| p.name == name);
    match (at, a) {
        (Some(i), None) => {
            attrs.remove(i);
        }
        (Some(i), Some(a)) => attrs[i].value = (a != Attribute::Unit).then_some(a),
        // an attribute dictionary is sorted by name (`NamedAttrList` inserts in order)
        (None, Some(a)) => {
            let i = attrs.iter().position(|p| &*p.name > name).unwrap_or(attrs.len());
            attrs.insert(i, NamedAttr { name: Str::Owned(name.into()), value: (a != Attribute::Unit).then_some(a) });
        }
        (None, None) => {}
    }
}

/// The op struct `T` in `op`, if it is one
#[inline]
pub fn downcast_ref<'s, 'a, T: Op<'a>>(op: &'s dyn Op<'a>) -> Option<&'s T> {
    // SAFETY: the same type up to lifetimes, which `Op<'a>` fixes to those of `op` (see `Op`)
    (op.type_key() == T::static_key()).then(|| unsafe { &*(op as *const dyn Op<'a> as *const T) })
}

/// The op struct `T` in `op`, if it is one
#[inline]
pub fn downcast_mut<'s, 'a, T: Op<'a>>(op: &'s mut dyn Op<'a>) -> Option<&'s mut T> {
    // SAFETY: as in `downcast_ref`
    (op.type_key() == T::static_key()).then(|| unsafe { &mut *(op as *mut dyn Op<'a> as *mut T) })
}

/// The op struct `T` in `op`, if it is one; else `op` back
#[inline]
pub fn downcast<'a, T: Op<'a>>(op: Box<dyn Op<'a> + 'a>) -> Result<Box<T>, Box<dyn Op<'a> + 'a>> {
    match op.type_key() == T::static_key() {
        // SAFETY: as in `downcast_ref`
        true => Ok(unsafe { Box::from_raw(Box::into_raw(op) as *mut T) }),
        false => Err(op),
    }
}

impl<'s, 'a> dyn Op<'a> + 's {
    #[inline]
    pub fn is<T: Op<'a>>(&self) -> bool {
        self.type_key() == T::static_key()
    }
}

impl<'a> Clone for Box<dyn Op<'a> + 'a> {
    #[inline]
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

impl fmt::Debug for dyn Op<'_> + '_ {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.to_operation() {
            Ok(op) => fmt::Debug::fmt(&op, f),
            Err(_) => write!(f, "Op({})", self.name()),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Template {
    pub name: &'static str,
    pub custom: bool,
    pub parse: for<'a> fn(&mut Parser<'a, '_>) -> R<Operation<'a>>,
    pub print: fn(&Operation<'_>, &mut Printer<'_, '_>) -> Option<fmt::Result>,
    pub defaults: fn() -> Vec<NamedAttr<'static>>,
    pub format: fn() -> Option<Format<'static>>,
    /// The fields of the op struct, a format or not
    pub schema: fn() -> Schema,
    /// The op struct's spec: its fields, traits and effects
    pub spec: fn() -> &'static OpSpec,
    /// The op struct of an op of the name, or the op back
    pub build: for<'b> fn(Operation<'b>) -> Result<Box<dyn Op<'b> + 'b>, (Error, Operation<'b>)>,
    /// The names the op gives its results (MLIR's `OpAsmOpInterface::getAsmResultNames`): each
    /// result read under a number (`%0`) takes its name, where it has one
    pub result_names: fn(&Operation<'_>) -> Vec<Option<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DialectTraits {
    pub dependents: &'static [&'static str],
    pub constant_materializer: bool,
    pub canonicalizer: bool,
}

pub trait Dialect: Send + Sync {
    fn namespace(&self) -> &'static str;

    #[inline]
    fn traits(&self) -> DialectTraits {
        DialectTraits::default()
    }

    fn ops(&self) -> Vec<Template>;

    #[inline]
    fn parse_params<'a>(&self, kind: SymKind, name: &str, p: &mut Parser<'a, '_>) -> Option<R<Vec<Attribute<'a>>>> {
        let _ = (kind, name, p);
        None
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    Bool(bool),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    F32(f32),
    F64(f64),
    Char(char),
    Str(String),
    Bytes(Vec<u8>),
    None,
    Some(Box<Content>),
    Unit,
    UnitStruct(&'static str),
    Newtype(&'static str, Box<Content>),
    Seq(Vec<Content>),
    Map(Vec<(Content, Content)>),
    Struct(&'static str, Vec<(&'static str, Content)>),
    Variant(&'static str, u32, &'static str, Box<Payload>),
    Attr(Attribute<'static>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Payload {
    Unit,
    Newtype(Content),
    Tuple(Vec<Content>),
    Struct(Vec<(&'static str, Content)>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Infer {
    I1,
    I1Like(&'static str),
    TypeOf(&'static str),
    Same(&'static str),
    Is(&'static str),
    ElemOf(&'static str),
    /// The domain of an `!smt.array<[domain -> range]>`
    DomainOf(&'static str),
    /// `!pdl.range<T>` of a `!pdl.T`
    PdlRangeOf(&'static str),
    /// The `!pdl.value` (or range of) a `!pdl.type` (or range of) is the type of
    PdlValueOf(&'static str),
    /// The first's type, spread over the second's shape where only the second is shaped (`ptr.ptr_add`
    /// of a pointer and a vector of offsets is a vector of pointers)
    Spread(&'static str, &'static str),
    Width(&'static str),
    Svbool(&'static str),
    OuterTile(&'static str),
    Pair(&'static str),
    Field(&'static str),
    /// The type of the other where it is a tensor, none else (a destination-style op's result,
    /// there only on tensors)
    IfTensor(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// An operand: its type variable, and for a `VariadicOfVariadic` the attribute of its
    /// groups' sizes (`(%a), (%b, %c)`)
    Operand { ty: &'static str, groups: Option<&'static str> },
    Type { result: Option<usize>, infer: Option<Infer>, strip: Option<&'static str> },
    /// `prop`: an ODS property of the kind of a spec (`crate::print`)
    Prop { unit: bool, int: Option<&'static str>, dialect: Option<&'static str>, default: Option<&'static str>, dense: Option<&'static str>, symbol: bool, bits: Option<&'static str>, optional: bool, prop: Option<&'static str> },
    Region,
    Successor,
    Attrs,
    Loc,
}

#[derive(Debug, Clone, Copy)]
pub struct Field {
    pub name: &'static str,
    pub variadic: bool,
    pub role: Role,
    pub ty: FieldType,
}

#[derive(Debug, Clone, Copy)]
pub struct Schema {
    pub name: &'static str,
    pub fields: &'static [Field],
    pub segments: Segments,
}

#[derive(Clone, Copy)]
pub enum FieldType {
    Attr { required: bool },
    Typed(fn(Content) -> Result<Content, Error>),
}

impl FieldType {
    #[inline]
    pub const fn of<T: Serialize + DeserializeOwned>() -> Self {
        Self::Typed(Self::through::<T>)
    }

    #[inline]
    fn through<T: Serialize + DeserializeOwned>(c: Content) -> Result<Content, Error> {
        Content::of(&c.to::<T>()?)
    }
}

impl fmt::Debug for FieldType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Attr { required } => write!(f, "Attr {{ required: {required} }}"),
            Self::Typed(_) => f.write_str("Typed"),
        }
    }
}

impl Schema {
    #[inline]
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == name && !matches!(f.role, Role::Attrs | Role::Loc))
    }

    #[inline]
    pub fn of_role<P: Fn(&Role) -> bool>(&self, pick: P) -> impl Iterator<Item = &'static Field> + use<P> {
        self.fields.iter().filter(move |f| pick(&f.role))
    }

    #[inline]
    pub fn defaults(&self) -> Vec<NamedAttr<'static>> {
        self.of_role(|r| matches!(r, Role::Prop { optional: false, .. })).filter_map(|f| f.default_attr().map(|a| NamedAttr::of(f.name, a))).collect()
    }
}

impl Field {
    pub fn dense_ty(&self) -> Option<Type<'static>> {
        let Role::Prop { dense: Some(el), .. } = self.role else { return None };
        Some(match el {
            "i1" => Type::Integer { signedness: Signedness::Signless, width: 1 },
            "i8" => Type::Integer { signedness: Signedness::Signless, width: 8 },
            "i16" => Type::Integer { signedness: Signedness::Signless, width: 16 },
            "i32" => Type::Integer { signedness: Signedness::Signless, width: 32 },
            "i64" => Type::Integer { signedness: Signedness::Signless, width: 64 },
            "f32" => Type::Float(FloatKind::F32),
            "f64" => Type::Float(FloatKind::F64),
            _ => return None,
        })
    }

    #[inline]
    pub fn keyword_dialect(&self) -> Option<(&'static str, &'static str)> {
        let Role::Prop { dialect: Some(d), .. } = self.role else { return None };
        d.split_once('<')
    }

    pub fn bit_enum(&self) -> Option<BitEnum> {
        let Role::Prop { bits: Some(b), .. } = self.role else { return None };
        let mut parts = b.splitn(3, '/');
        let (mnemonic, sep, cases) = (parts.next()?, parts.next()?, parts.next()?);
        let cases = cases.split(';').filter_map(|c| c.split_once('=')).filter_map(|(k, v)| Some((k, v.parse().ok()?))).collect();
        Some(BitEnum { mnemonic, sep, cases })
    }

    pub fn default_attr(&self) -> Option<Attribute<'static>> {
        match self.role {
            Role::Prop { prop: Some(spec), default: Some(v), .. } => return crate::parse::prop_default(spec, v),
            Role::Prop { int: Some("i1"), default: Some(v), dialect: None, .. } => return Some(Attribute::Bool(!matches!(v, "0" | "false"))),
            Role::Prop { int: Some(t), default: Some(v), dialect: None, .. } => return Some(Attribute::Int { lit: Str::Borrowed(v), ty: Type::try_from(t).ok() }),
            Role::Prop { int: None, default: Some(v @ ("true" | "false")), dialect: None, .. } => return Some(Attribute::Bool(v == "true")),
            Role::Prop { int: None, dense: None, dialect: None, default: Some("[]"), .. } => return Some(Attribute::Array(Vec::new())),
            Role::Prop { int: None, dense: None, dialect: None, default: Some("{}"), .. } => return Some(Attribute::Dict(Vec::new())),
            Role::Prop { int: None, dense: None, dialect: None, default: Some(v), .. } if let Some(lit) = v.strip_prefix('"').and_then(|v| v.strip_suffix('"')) => {
                return Some(Attribute::Str { lit: Str::Borrowed(lit), ty: None });
            }
            Role::Prop { dense: Some(el), default: Some("{}"), .. } => return Some(Attribute::DenseArray { ty: Type::try_from(el).ok()?, values: alloc::boxed::Box::new([]) }),
            _ => {}
        }
        let Role::Prop { dialect: Some(d), default: Some(body), .. } = self.role else { return None };
        if let Some((ns, mnemonic)) = self.keyword_dialect() {
            return Some(Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed(ns), body: Some(Str::Owned(format!("<{mnemonic} {body}>"))), params: Vec::new() }), ty: None });
        }
        let body = (!body.is_empty()).then_some(Str::Borrowed(body));
        Some(Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed(d), body, params: Vec::new() }), ty: None })
    }
}

pub struct BitEnum {
    pub mnemonic: &'static str,
    pub sep: &'static str,
    pub cases: Vec<(&'static str, u64)>,
}

impl BitEnum {
    pub fn show(&self, value: u64) -> String {
        let (groups, single): (Vec<_>, Vec<_>) = self.cases.iter().filter(|(_, v)| *v != 0).partition(|(_, v)| v.count_ones() > 1);
        let mut left = value;
        let mut words = Vec::new();
        for &(k, v) in groups.into_iter().chain(single) {
            if left & v == v {
                words.push(k);
                left &= !v;
            }
        }
        if words.is_empty() {
            words.extend(self.cases.iter().find(|(_, v)| *v == 0).map(|(k, _)| *k));
        }
        let list = words.join(self.sep);
        if self.mnemonic.is_empty() { list } else { format!("{}<{list}>", self.mnemonic) }
    }

    #[inline]
    pub fn value(&self, word: &str) -> Option<u64> {
        self.cases.iter().find(|(k, _)| *k == word).map(|(_, v)| *v)
    }
}

impl crate::IntoStatic for Module<'_> {
    type Static = Module<'static>;

    fn into_static(self) -> Module<'static> {
        Module { items: self.items.into_iter().map(|i| crate::IntoStatic::into_static(i)).collect(), ir: crate::IntoStatic::into_static(self.ir) }
    }
}

impl<'a> Module<'a> {
    /// The ops at its top, in order
    pub fn ops(&self) -> impl Iterator<Item = &Operation<'a>> {
        self.items.iter().filter_map(|i| if let Item::Op(op) = i { Some(op) } else { None })
    }

    /// Its first op at the top
    pub fn first_op(&self) -> Option<&Operation<'a>> {
        self.ops().next()
    }

    pub fn aliases(&self) -> Vec<(String, String)> {
        self.items
            .iter()
            .filter_map(|i| match i {
                Item::AttrAlias { name, value } => Some((String::from(&**name), alloc::format!("{value}"))),
                _ => None,
            })
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Elem<'f> {
    Lit(&'f str),
    Var(&'f str),
    QVar(&'f str),
    TypeOf(&'f str, bool),
    FnType(Vec<&'f str>, Vec<&'f str>),
    /// `type($a, $b)`: the types of several operand or result groups as one list (what
    /// `type(operands)` is when a group of them is variadic)
    TypeList(Vec<&'f str>),
    AttrDict(bool),
    /// `prop-dict`: the properties the format spells nowhere else, as `<{...}>`
    PropDict,
    Group { anchor: &'f str, elems: Vec<Elem<'f>> },
    /// `(then^):(other)?`: `then` where its anchor is there, else `other`
    Either { anchor: &'f str, then: Vec<Elem<'f>>, other: Vec<Elem<'f>> },
    Zip { integers: &'f str, values: &'f str },
    Custom { name: &'f str, parts: Vec<Elem<'f>> },
    /// `custom<Name>(args)` read and printed by Rust code of its own (`crate::directives`)
    Native { name: &'f str, args: Vec<Elem<'f>> },
    OiList(Vec<Elem<'f>>),
}

pub struct Format<'f> {
    pub elems: Vec<Elem<'f>>,
    pub schema: Schema,
}

impl<'f> Format<'f> {
    pub fn new(src: &'f str, schema: Schema) -> Result<Self, Error> {
        let (elems, rest) = Elem::list(src, schema.name)?;
        if !rest.trim().is_empty() {
            return Err(format!("{}: format: unexpected `{rest}`", schema.name).into());
        }
        Ok(Self { elems, schema })
    }

    #[inline]
    pub fn of<'o, O: Op<'o>>() -> Result<Format<'static>, Error> {
        Format::new(O::spec().format, Schema::of::<O>())
    }

    #[inline]
    pub fn field(&self, name: &str) -> Result<&Field, Error> {
        self.schema.field(name).ok_or_else(|| format!("{}: format names no field `{name}`", self.schema.name).into())
    }

    /// The field a directive's argument names: `$x` (`ref($x)` too) the field, `type($x)` its
    /// type variable
    pub fn arg_field(&self, arg: &Elem<'_>) -> Result<&Field, Error> {
        match arg {
            Elem::TypeOf(n, _) => self.type_var(n),
            Elem::Var(n) | Elem::QVar(n) => self.field(n),
            e => Err(Error(alloc::format!("a directive's argument `{e:?}` names no field"))),
        }
    }

    pub fn type_var(&self, name: &str) -> Result<&Field, Error> {
        let f = self.field(name)?;
        match f.role {
            Role::Operand { ty, .. } => self.field(ty),
            Role::Type { .. } => Ok(f),
            _ => Err(format!("`type(${name})`: not an operand or type variable").into()),
        }
    }

    pub fn shared_count(&self, name: &str, var: &Field, len: impl FnOnce(&Field) -> usize) -> usize {
        match self.schema.field(name) {
            Some(f) if f.variadic && !var.variadic && matches!(f.role, Role::Operand { .. }) => len(f).max(1),
            _ => 1,
        }
    }

    pub fn before_colon(&self, name: &str) -> bool {
        let mut flat = Vec::new();
        Elem::flatten(&self.elems, &mut flat);
        let mut after = flat.into_iter().skip_while(|e| **e != Elem::Var(name) && **e != Elem::QVar(name)).skip(1);
        let maybe_empty = |e: &&Elem<'_>| match e {
            Elem::AttrDict(_) => true,
            Elem::Var(n) => self.schema.field(n).is_some_and(|f| f.variadic && matches!(f.role, Role::Operand { .. })),
            _ => false,
        };
        after.find(|e| !maybe_empty(e)) == Some(&Elem::Lit(":"))
    }

    /// Whether the properties are a `prop-dict` of their own, apart from the `attr-dict`
    pub fn prop_dict(&self) -> bool {
        let mut flat = Vec::new();
        Elem::flatten(&self.elems, &mut flat);
        flat.contains(&&Elem::PropDict)
    }

    pub fn keyword_dict(&self) -> bool {
        let mut flat = Vec::new();
        Elem::flatten(&self.elems, &mut flat);
        flat.contains(&&Elem::AttrDict(true))
    }

    #[inline]
    pub fn literal(&self, word: &str) -> bool {
        let mut flat = Vec::new();
        Elem::flatten(&self.elems, &mut flat);
        flat.contains(&&Elem::Lit(word))
    }

    #[inline]
    pub fn spelled(&self) -> Vec<&'f str> {
        let mut out = Vec::new();
        Elem::names(&self.elems, &mut out);
        out
    }
}

impl<'f> Elem<'f> {
    fn list(mut rest: &'f str, op: &str) -> Result<(Vec<Self>, &'f str), Error> {
        let bad = |m: String| Error(format!("{op}: format: {m}"));
        let var = |s: &'f str| -> Result<(&'f str, &'f str), Error> {
            let s = s.trim_start().strip_prefix('$').ok_or_else(|| bad(format!("expected `$name` at `{s}`")))?;
            let end = s.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(s.len());
            Ok((&s[..end], &s[end..]))
        };
        let close = |s: &'f str, c: char| s.trim_start().strip_prefix(c).ok_or_else(|| bad(format!("expected `{c}`")));
        let mut out = Vec::new();
        loop {
            rest = rest.trim_start();
            if let Some(after) = rest.strip_prefix("custom<") {
                let (elem, tail) = Self::custom(after, op)?;
                out.push(elem);
                // the anchor of a group the directive begins
                rest = tail.strip_prefix('^').unwrap_or(tail);
                continue;
            }
            if let Some(after) = rest.strip_prefix("oilist(").or_else(|| rest.strip_prefix("oilist (")) {
                let (elem, tail) = Self::oilist(after, op)?;
                out.push(elem);
                rest = tail;
                continue;
            }
            let (elem, tail) = match rest.chars().next() {
                None | Some(')') | Some('|') => return Ok((out, rest)),
                Some('`') => {
                    let end = rest[1..].find('`').ok_or_else(|| bad("unterminated literal".into()))?;
                    (Self::Lit(&rest[1..=end]), &rest[end + 2..])
                }
                Some('$') => {
                    let (name, tail) = var(rest)?;
                    (Self::Var(name), tail.strip_prefix('^').unwrap_or(tail))
                }
                Some('(') => {
                    let (elems, tail) = Self::list(&rest[1..], op)?;
                    let anchor = Self::anchor(&rest[1..]).ok_or_else(|| bad("a group needs an anchor `$x^`".into()))?;
                    // `(then^):(other)?`
                    if let Some(other) = tail.strip_prefix(')').map(str::trim_start).and_then(|t| t.strip_prefix(':')).map(str::trim_start).and_then(|t| t.strip_prefix('(')) {
                        let (other, tail) = Self::list(other, op)?;
                        (Self::Either { anchor, then: elems, other }, tail.strip_prefix(")?").ok_or_else(|| bad("an alternative must end with `)?`".into()))?)
                    } else {
                        (Self::Group { anchor, elems }, tail.strip_prefix(")?").ok_or_else(|| bad("a group must end with `)?`".into()))?)
                    }
                }
                _ if rest.starts_with("attr-dict-with-keyword") => (Self::AttrDict(true), &rest["attr-dict-with-keyword".len()..]),
                _ if rest.starts_with("attr-dict") => (Self::AttrDict(false), &rest["attr-dict".len()..]),
                _ if rest.starts_with("prop-dict") => (Self::PropDict, &rest["prop-dict".len()..]),
                // `ref(..)`: what an earlier element read, the element itself to a directive
                _ if rest.starts_with("ref(") => {
                    let (mut inner, tail) = Self::list(&rest["ref(".len()..], op)?;
                    let (Some(elem), true) = (inner.pop(), inner.is_empty()) else { return Err(bad("`ref(...)` takes one element".into())) };
                    (elem, close(tail, ')')?)
                }
                _ if rest.starts_with("qualified(") => {
                    let (mut inner, tail) = Self::list(&rest["qualified(".len()..], op)?;
                    let (Some(elem), true) = (inner.pop(), inner.is_empty()) else { return Err(bad("`qualified(...)` takes one element".into())) };
                    let elem = match elem {
                        Self::TypeOf(n, _) => Self::TypeOf(n, true),
                        Self::Var(n) => Self::QVar(n),
                        e => e,
                    };
                    let tail = close(tail, ')')?;
                    (elem, tail.strip_prefix('^').unwrap_or(tail))
                }
                _ if rest.starts_with("type(") => {
                    let (name, mut tail) = var(&rest["type(".len()..])?;
                    let mut names = alloc::vec![name];
                    while let Some(more) = tail.trim_start().strip_prefix(',') {
                        let (n, t) = var(more)?;
                        names.push(n);
                        tail = t;
                    }
                    let tail = close(tail, ')')?;
                    let elem = if names.len() == 1 { Self::TypeOf(name, false) } else { Self::TypeList(names) };
                    (elem, tail.strip_prefix('^').unwrap_or(tail))
                }
                _ if rest.starts_with("functional-type(") => {
                    let side = |mut s: &'f str, end: char| -> Result<(Vec<&'f str>, &'f str), Error> {
                        let mut names = Vec::new();
                        // no operands or no results: an empty side
                        if s.trim_start().starts_with(end) {
                            return Ok((names, s.trim_start()));
                        }
                        loop {
                            let (n, tail) = var(s)?;
                            names.push(n);
                            s = tail.trim_start();
                            if s.starts_with(end) {
                                return Ok((names, s));
                            }
                        }
                    };
                    let (a, tail) = side(&rest["functional-type(".len()..], ',')?;
                    let (b, tail) = side(close(tail, ',')?, ')')?;
                    (Self::FnType(a, b), close(tail, ')')?)
                }
                _ => return Err(bad(format!("unexpected `{rest}`"))),
            };
            out.push(elem);
            rest = tail;
        }
    }

    fn oilist(mut rest: &'f str, op: &str) -> Result<(Self, &'f str), Error> {
        let bad = |m: &str| Error(format!("{op}: format: oilist: {m}"));
        let mut clauses = Vec::new();
        loop {
            let (elems, tail) = Self::list(rest, op)?;
            let mut names = Vec::new();
            Self::names(&elems, &mut names);
            let anchor = names.first().copied().ok_or_else(|| bad("a clause without a variable"))?;
            clauses.push(Self::Group { anchor, elems });
            let tail = tail.trim_start();
            match tail.strip_prefix('|') {
                Some(next) => rest = next,
                None => return Ok((Self::OiList(clauses), tail.strip_prefix(')').ok_or_else(|| bad("expected `)`"))?)),
            }
        }
    }

    fn anchor(group: &'f str) -> Option<&'f str> {
        let (mut depth, mut quoted) = (0usize, false);
        for (i, c) in group.char_indices() {
            match c {
                '`' => quoted = !quoted,
                _ if quoted => {}
                '(' => depth += 1,
                ')' if depth == 0 => return None,
                ')' => depth -= 1,
                '^' if depth == 0 => {
                    let pre = &group[..i];
                    // `type($x)^`, `qualified(type($x))^`: `x`
                    let pre = pre.trim_end_matches(')');
                    return pre.rfind('$').map(|s| &pre[s + 1..]);
                }
                _ => {}
            }
        }
        None
    }

    fn flatten<'x>(elems: &'x [Self], out: &mut Vec<&'x Self>) {
        for e in elems {
            match e {
                Self::Group { elems, .. } | Self::Custom { parts: elems, .. } | Self::Native { args: elems, .. } | Self::OiList(elems) => Self::flatten(elems, out),
                Self::Either { then, other, .. } => {
                    Self::flatten(then, out);
                    Self::flatten(other, out);
                }
                e => out.push(e),
            }
        }
    }

    pub(crate) fn names(elems: &[Self], out: &mut Vec<&'f str>) {
        for e in elems {
            match e {
                Self::Var(n) | Self::QVar(n) => out.push(n),
                Self::Zip { integers, values } => out.extend([integers, values]),
                Self::Group { elems, .. } | Self::Custom { parts: elems, .. } | Self::Native { args: elems, .. } | Self::OiList(elems) => Self::names(elems, out),
                Self::Either { then, other, .. } => {
                    Self::names(then, out);
                    Self::names(other, out);
                }
                _ => {}
            }
        }
    }

    /// The variables `elems` name, those of nested elements too
    pub fn all_names(elems: &[Self]) -> Vec<&'f str> {
        let mut out = Vec::new();
        Self::names(elems, &mut out);
        out
    }

    #[inline]
    pub fn check(src: &'f str, op: &str) -> Result<(), Error> {
        let (_, rest) = Self::list(src, op)?;
        if rest.trim().is_empty() { Ok(()) } else { Err(Error(format!("{op}: format: unexpected `{rest}`"))) }
    }

    fn custom(after: &'f str, op: &str) -> Result<(Self, &'f str), Error> {
        let bad = |m: String| Error(format!("{op}: format: {m}"));
        let (name, tail) = after.split_once('>').ok_or_else(|| bad("`custom<` without its `>`".into()))?;
        let tail = tail.trim_start().strip_prefix('(').ok_or_else(|| bad(format!("`custom<{name}>` without `(`")))?;
        let end = Self::close(tail).ok_or_else(|| bad(format!("`custom<{name}>(` without `)`")))?;
        let mut args = Vec::new();
        for piece in Self::pieces(&tail[..end]) {
            // a C++ expression (`"{}"`, a delimiter) the directive takes as it is
            if let Some(text) = piece.trim().strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
                args.push(Self::Lit(text));
                continue;
            }
            let (mut elems, rest) = Self::list(piece, op)?;
            match (elems.pop(), elems.is_empty() && rest.trim().is_empty()) {
                (Some(e), true) => args.push(e),
                _ => return Err(bad(format!("`custom<{name}>`: `{piece}` is not one element"))),
            }
        }
        let rest = &tail[end + 1..];
        // one of Rust code (MLIR's own or a plugin's, found as the op is read and printed), or
        // one that is a format of others
        match crate::syntax::expand(name, &args) {
            Some(parts) if crate::directives::find(name).is_none() => Ok((Self::Custom { name, parts: parts? }, rest)),
            _ => Ok((Self::Native { name, args }, rest)),
        }
    }

    fn close(s: &str) -> Option<usize> {
        let (mut depth, mut lit) = (0i32, false);
        for (i, c) in s.char_indices() {
            match c {
                '`' => lit = !lit,
                _ if lit => {}
                '(' => depth += 1,
                ')' if depth == 0 => return Some(i),
                ')' => depth -= 1,
                _ => {}
            }
        }
        None
    }

    fn pieces(s: &'f str) -> Vec<&'f str> {
        let (mut out, mut depth, mut lit, mut start) = (Vec::new(), 0i32, false, 0usize);
        for (i, c) in s.char_indices() {
            match c {
                '`' => lit = !lit,
                _ if lit => {}
                '(' => depth += 1,
                ')' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(&s[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        if !s[start..].trim().is_empty() || !out.is_empty() {
            out.push(&s[start..]);
        }
        out
    }
}
