//! An op's declaration: `Op`, its spec, traits and interfaces; the context (`MlirOpt`), plugins and
//! the syntax several dialects share

#![allow(clippy::too_many_arguments, clippy::type_complexity, clippy::doc_lazy_continuation, clippy::doc_overindented_list_items)]

#[allow(unused_imports)]
use crate::ir::*;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::TypeId;
use core::fmt;
use smallvec::SmallVec;
use serde::Serialize;
use serde::de::DeserializeOwned;
pub use crate::print::Printer;
use crate::BlockId;
use crate::RegionId;
use crate::ValueId;
pub use crate::parse::Fields;
pub use crate::parse::Parser;
pub use crate::parse::R;
use alloc::collections::BTreeMap;
use core::any::Any;
use crate::ApInt;
use crate::Attribute;
pub use crate::ir::Str;
use crate::Type;
use crate::OpId;
use crate::AffineMap;
use crate::Error;
use crate::Signedness;
use alloc::sync::Arc;
use crate::Source;
use alloc::vec;
use crate::ir::Dim;
use crate::ir::Extended;
use crate::ir::NamedAttr;
use crate::parse::Slots;
use crate::parse::View;
pub use crate::print::Sep;
use alloc::string::ToString;
use core::fmt::Write;
use crate::ir::Operation;
pub use crate::dialects::builtin;
pub use crate::print::Emit;
pub use crate::print::IdText;
pub use crate::print::Ids;
pub use crate::print::IntoStatic;
pub use crate::print::Reborrow;
pub use crate::print::Signature;
pub use crate::print::Spacer;
pub use crate::print::Untyped;
pub use crate::parse::Read;

#[cfg(feature = "dialect.affine")]
pub use crate::dialects::affine;
#[cfg(feature = "dialect.arith")]
pub use crate::dialects::arith;
#[cfg(feature = "dialect.bufferization")]
pub use crate::dialects::bufferization;
#[cfg(feature = "dialect.tosa")]
pub use crate::dialects::tosa;
#[cfg(feature = "dialect.transform")]
pub use crate::dialects::transform;
#[cfg(feature = "dialect.spirv")]
pub use crate::dialects::spirv;
#[cfg(feature = "dialect.wasmssa")]
pub use crate::dialects::wasmssa;
#[cfg(feature = "dialect.omp")]
pub use crate::dialects::omp;
#[cfg(feature = "dialect.scf")]
pub use crate::dialects::scf;
#[cfg(feature = "dialect.vector")]
pub use crate::dialects::vector;
#[cfg(feature = "dialect.gpu")]
pub use crate::dialects::gpu;
#[cfg(feature = "dialect.llvm")]
pub use crate::dialects::llvm;
#[cfg(feature = "dialect.linalg")]
pub use crate::dialects::linalg;
#[cfg(feature = "dialect.cf")]
pub use crate::dialects::cf;
#[cfg(feature = "dialect.complex")]
pub use crate::dialects::complex;
#[cfg(feature = "dialect.emitc")]
pub use crate::dialects::emitc;
#[cfg(feature = "dialect.func")]
pub use crate::dialects::func;
#[cfg(feature = "dialect.index")]
pub use crate::dialects::index;
#[cfg(feature = "dialect.math")]
pub use crate::dialects::math;
#[cfg(feature = "dialect.memref")]
pub use crate::dialects::memref;
#[cfg(feature = "dialect.pdl")]
pub use crate::dialects::pdl;
#[cfg(feature = "dialect.async")]
pub use crate::dialects::r#async;
#[cfg(feature = "dialect.shape")]
pub use crate::dialects::shape;
#[cfg(feature = "dialect.tensor")]
pub use crate::dialects::tensor;
#[cfg(feature = "dialect.ub")]
pub use crate::dialects::ub;
#[cfg(feature = "dialect.x86")]
pub use crate::dialects::x86;
#[cfg(feature = "dialect.amdgpu")]
pub use crate::dialects::amdgpu;
#[cfg(feature = "dialect.arm_neon")]
pub use crate::dialects::arm_neon;
#[cfg(feature = "dialect.arm_sme")]
pub use crate::dialects::arm_sme;
#[cfg(feature = "dialect.arm_sve")]
pub use crate::dialects::arm_sve;
#[cfg(feature = "dialect.nvgpu")]
pub use crate::dialects::nvgpu;
#[cfg(feature = "dialect.nvvm")]
pub use crate::dialects::nvvm;
#[cfg(feature = "dialect.rocdl")]
pub use crate::dialects::rocdl;
#[cfg(feature = "dialect.xegpu")]
pub use crate::dialects::xegpu;
#[cfg(feature = "dialect.xevm")]
pub use crate::dialects::xevm;
#[cfg(feature = "dialect.acc")]
pub use crate::dialects::acc;
#[cfg(feature = "dialect.irdl")]
pub use crate::dialects::irdl;
#[cfg(feature = "dialect.ml_program")]
pub use crate::dialects::ml_program;
#[cfg(feature = "dialect.mpi")]
pub use crate::dialects::mpi;
#[cfg(feature = "dialect.pdl_interp")]
pub use crate::dialects::pdl_interp;
#[cfg(feature = "dialect.ptr")]
pub use crate::dialects::ptr;
#[cfg(feature = "dialect.quant")]
pub use crate::dialects::quant;
#[cfg(feature = "dialect.shard")]
pub use crate::dialects::shard;
#[cfg(feature = "dialect.smt")]
pub use crate::dialects::smt;
#[cfg(feature = "dialect.sparse_tensor")]
pub use crate::dialects::sparse_tensor;
#[cfg(feature = "dialect.vcix")]
pub use crate::dialects::vcix;

// ---- common.rs (an op's declaration) ----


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
    /// The names the custom form gives the op's values (`#[mlir::op(.., asm_name = "..")]`)
    pub asm: AsmNames,
}

/// Names of values, each `None` where it has none of its own
pub type AsmNamed = Vec<Option<String>>;

/// The names the custom form gives an op's values (MLIR's `OpAsmOpInterface`): mlir-opt prints
/// them in place of numbers, `%alloc`, `%c0_i32`, `^bb0(%in: f32, %out: f32)`
#[derive(Debug, Clone, Copy, Default)]
pub struct AsmNames {
    /// The name of the first result
    pub name: Option<&'static str>,
    /// Each result's name, where one starts a group of results (`getAsmResultNames`)
    pub results: Option<fn(&Operation<'_>) -> AsmNamed>,
    /// The names of the entry arguments of the op's region (its index, how many it has)
    /// (`getAsmBlockArgumentNames`)
    pub args: Option<fn(&Operation<'_>, usize, usize) -> AsmNamed>,
}

impl AsmNames {
    /// The names `op`'s results take: its own (`results`), else its first result's (`name`)
    pub fn of_results(&self, op: &Operation<'_>) -> AsmNamed {
        match (self.results, self.name) {
            (Some(f), _) => f(op),
            (None, Some(n)) if !op.results.is_empty() => alloc::vec![Some(String::from(n))],
            _ => Vec::new(),
        }
    }

    /// The names the entry arguments of `op`'s region `region` (`args` of them) take
    pub fn of_args(&self, op: &Operation<'_>, region: usize, args: usize) -> AsmNamed {
        self.args.map_or_else(Vec::new, |f| f(op, region, args))
    }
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
    /// `custom<Name>(args)` read and printed by Rust code of its own (`crate::op`)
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
        match crate::op::expand(name, &args) {
            Some(parts) if crate::op::find(name).is_none() => Ok((Self::Custom { name, parts: parts? }, rest)),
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

// ---- traits.rs ----

// The traits and memory effects an op declares on its `#[mlir::op(..)]`

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectKind {
    Read,
    Write,
    Allocate,
    Free,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectOn {
    Op,
    Operand(u32),
    Result(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effect {
    pub kind: EffectKind,
    pub on: EffectOn,
    pub resource: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effects {
    Unknown,
    Known(&'static [Effect]),
    Custom,
}

macro_rules! trait_set {
    ($($(#[$m:meta])* $field:ident),* $(,)?) => {
        /// The traits of an op that take no parameter (ODS `NativeOpTrait`s and the structural
        /// ones), one flag each, as `#[mlir::op(.., traits(..))]` declares them
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
        pub struct TraitSet {
            $($(#[$m])* pub $field: bool,)*
        }

        impl TraitSet {
            /// No trait
            pub const EMPTY: Self = Self { $($field: false,)* };
        }
    };
}

trait_set! {
    affine_scope,
    always_speculatable_impl_trait,
    attr_sized_operand_segments,
    attr_sized_result_segments,
    automatic_allocation_scope,
    conditionally_speculatable,
    constant_expr_op_trait,
    constant_expression_initializer_op_trait,
    constant_like,
    distinct_objects_trait,
    elementwise,
    functional_style_transform_op_trait,
    has_default_dlti_data_layout,
    has_only_graph_region,
    has_parallel_region,
    has_recursive_memory_effects,
    is_commutative,
    is_idempotent,
    is_involution,
    is_isolated_from_above,
    is_terminator,
    linalg_op,
    mem_refs_normalizable,
    navigation_transform_op_trait,
    no_region_arguments,
    no_terminator,
    param_producer_transform_op_trait,
    possible_top_level_transform_op_trait,
    recursively_speculatable_impl_trait,
    report_tracking_listener_failures_op_trait,
    results_are_float_like,
    results_broadcastable_shape,
    return_like,
    same_operands_and_result_element_type,
    same_operands_and_result_rank,
    same_operands_and_result_shape,
    same_operands_and_result_type,
    same_operands_element_type,
    same_operands_shape,
    same_type_operands,
    scalarizable,
    signed_op,
    single_block,
    single_op_matcher_op_trait,
    at_most_one_op_matcher_op_trait,
    stage_with_sort_sparse_op,
    symbol_table,
    tensorizable,
    token_consumer_trait,
    token_producer_trait,
    tosa_elementwise_operator,
    tosa_op,
    tosa_resolvable_shape_operands,
    tosa_shape_operator,
    tosa_shape_operator_with_same_ranks,
    transform_each_op_trait,
    unsigned_op,
    usable_in_spec_constant_op,
    vectorizable,
    x86_intrinsic_op,
}

/// An op struct, named by its spec: a parameter of a trait (`SingleBlockImplicitTerminator<T>`,
/// `HasParent<A, B>`), checked when the op declaring it compiles
pub type OpRef = fn() -> &'static crate::OpSpec;

/// What `#[mlir::op(.., traits(..), effects(..))]` declares of an op: its traits without a
/// parameter, those with one and their parameters, and its memory effects
#[derive(Debug, Clone, Copy)]
pub struct Traits {
    pub set: TraitSet,
    /// `SingleBlockImplicitTerminator<T>`: the terminator the op's regions leave out of the text
    pub implicit_terminator: Option<OpRef>,
    /// `HasParent<A, B, ..>`: the ops this one may be directly inside (empty: any)
    pub parents: &'static [OpRef],
    /// `HasAncestor<A>`: an op this one must be somewhere inside
    pub ancestor: Option<OpRef>,
    /// `AtMostOneChildOf<A, B, ..>`: of these, at most one may be among the op's children
    pub at_most_one_child_of: &'static [OpRef],
    /// `NVVMRequiresSM<..>`: the SM versions the op needs, one of them
    pub requires_sm: &'static [u32],
    pub effects: Effects,
}

impl Traits {
    /// No trait, effects unknown: an op that declares none
    pub const NONE: Self = Self { set: TraitSet::EMPTY, implicit_terminator: None, parents: &[], ancestor: None, at_most_one_child_of: &[], requires_sm: &[], effects: Effects::Unknown };

    /// The name of the implicit terminator, if the op has one
    #[inline]
    pub fn implicit_terminator_name(&self) -> Option<&'static str> {
        self.implicit_terminator.map(|t| t().name)
    }
}

/// The traits of an op struct, written by `#[mlir::op]`
///
/// `#[mlir::op]` checks a declaration against the struct: an op of `SameOperandsAndResultType`
/// takes its operands and results of one type variable, so this does not compile:
///
/// ```compile_fail
/// use mlirformat::{mlir, Type, ValueId};
///
/// #[mlir::op("demo.add", format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($result)", results(result), traits(SameOperandsAndResultType))]
/// pub struct Add<'a> {
///     #[slot(lhs_ty)]
///     pub lhs: ValueId,
///     #[slot(lhs_ty)]
///     pub rhs: ValueId,
///     pub lhs_ty: Type<'a>,
///     pub result: Type<'a>,
/// }
/// ```
///
/// and with one type variable it does:
///
/// ```
/// use mlirformat::{mlir, Type, ValueId};
///
/// #[mlir::op("demo.add", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(SameOperandsAndResultType))]
/// pub struct Add<'a> {
///     #[slot(result)]
///     pub lhs: ValueId,
///     #[slot(result)]
///     pub rhs: ValueId,
///     pub result: Type<'a>,
/// }
/// ```
pub trait OpTraits {
    const TRAITS: Traits;
}

// ---- interfaces/mod.rs ----

/// What every op interface is: an op struct's
pub trait OpInterface<'a>: Op<'a> {}

impl<'a, T: Op<'a>> OpInterface<'a> for T {}

/// The IR an interface method sees, named by a type of no lifetime of its own (`TypeId` asks
/// for `'static`): `Ir<'a>` is what a method reads the op's IR from, `Builder<'r, 'a>` what one
/// that makes IR (an `OpBuilder`, a `RewriterBase` in C++) makes it with, and `DataLayout` what
/// answers the size and alignment of a type (`mlir::DataLayout`).
pub trait Context: 'static {
    type Ir<'a>: ?Sized;
    type Builder<'r, 'a: 'r>: ?Sized;
    type DataLayout: ?Sized;
    /// RewritePatternSet: the rewrite patterns a pattern descriptor adds to
    type Patterns: ?Sized;
    /// The conversion patterns a conversion pattern descriptor adds to
    type ConversionPatterns<'a>: ?Sized;
    type TypeConverter<'a>: ?Sized;
    type ConversionTarget<'a>: ?Sized;
}

/// An interface trait, as a key of [`Implementations`]: implemented for `dyn I<'static, C>`, with
/// `Dyn<'a>` the trait object of any lifetime
pub trait Interface: 'static {
    type Dyn<'a>: ?Sized + 'a;
}

/// How an op struct, seen as `dyn Op`, is seen as the interface `I`
pub type Cast<I> = for<'s, 'a> fn(&'s (dyn Op<'a> + 'a)) -> Option<&'s <I as Interface>::Dyn<'a>>;

/// The interfaces each op struct implements: for an op struct's key and an interface, how to
/// see the one as the other
#[derive(Default)]
pub struct Implementations {
    casts: BTreeMap<(TypeId, TypeId), Box<dyn Any + Send + Sync>>,
}

impl Implementations {
    pub fn new() -> Self {
        Self::default()
    }

    /// Records that the op struct whose key is `op` implements `I`, seen so by `cast`. Use
    /// [`implement!`](crate::implement), which writes `cast`.
    pub fn implement<I: Interface + ?Sized>(&mut self, op: TypeId, cast: Cast<I>) -> &mut Self {
        self.casts.insert((op, TypeId::of::<I>()), Box::new(cast));
        self
    }

    /// `op` as the interface `I`, if its struct implements it:
    /// `cast::<dyn BranchOpInterface<'static, C>>(op)`
    pub fn cast<'s, 'a, I: Interface + ?Sized>(&self, op: &'s (dyn Op<'a> + 'a)) -> Option<&'s I::Dyn<'a>> {
        let cast = self.casts.get(&(op.type_key(), TypeId::of::<I>()))?;
        cast.downcast_ref::<Cast<I>>()?(op)
    }

    /// Whether the op struct whose key is `op` implements `I`
    pub fn implements<I: Interface + ?Sized>(&self, op: TypeId) -> bool {
        self.casts.contains_key(&(op, TypeId::of::<I>()))
    }
}

/// Records in `$reg` (an [`Implementations`]) that op struct `$op` implements each interface
/// trait `$i` over context `$c` (names in scope):
/// `implement!(reg, Pass, CondBr: BranchOpInterface, WeightedBranchOpInterface);`
#[macro_export]
macro_rules! implement {
    ($reg:expr, $c:ty, $op:ident: $($i:ident),+ $(,)?) => {{
        let key = <$op<'static> as $crate::Op<'static>>::static_key();
        $(
            $reg.implement::<dyn $i<'static, $c>>(key, |op| {
                $crate::downcast_ref::<$op<'_>>(op).map(|o| o as &dyn $i<'_, $c>)
            });
        )+
    }};
}

// ---- interfaces/types.rs ----

/// An operand slot: the op and the operand's index in it (`OpOperand`)
pub type Operand = (OpId, usize);

/// An index known as a constant, or a value (`OpFoldResult`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ofr {
    C(i64),
    V(ValueId),
}

/// Where control comes from in a region branch op: the op itself, or a terminator in one of
/// its regions (`RegionBranchPoint`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Point {
    Parent,
    Terminator(OpId),
}

/// Where control goes in a region branch op: back to the op, or into its `n`th region
/// (`RegionSuccessor`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Succ {
    Parent,
    Region(usize),
}

/// The operands a branch passes to a successor (`SuccessorOperands`): the successor's first
/// `produced` arguments the op makes itself, the rest are the operands at `operands`. Those
/// are the op's operand group `group`, or, with `split`, the `k`th part of it the segment
/// attribute `split.0` cuts (`split.1` = `k`), as C++'s `MutableOperandRange` keeps its
/// `OperandSegment`: what an edit of them resizes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuccessorOperands<'a> {
    pub produced: usize,
    pub operands: core::ops::Range<usize>,
    pub group: usize,
    pub split: Option<(Str<'a>, usize)>,
}

/// How often a region runs each time its op does (`InvocationBounds`); `upper` unknown when `None`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvocationBounds {
    pub lower: u32,
    pub upper: Option<u32>,
}

/// What a region's blocks are (`RegionKind`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionKind {
    SsaCfg,
    Graph,
}

/// Whether an op can be run where it may not have been (`Speculation::Speculatability`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speculatability {
    NotSpeculatable,
    Speculatable,
    RecursivelySpeculatable,
}

/// Where a buffer's allocation may move (`HoistingKind`, a bit mask): out of loops
/// ([`LOOP`](Self::LOOP)), up to a dominating block ([`BLOCK`](Self::BLOCK))
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HoistingKind(pub u8);

impl HoistingKind {
    pub const NONE: Self = Self(0);
    pub const LOOP: Self = Self(1);
    pub const BLOCK: Self = Self(2);

    pub fn contains(self, k: Self) -> bool {
        self.0 & k.0 != 0
    }
}

impl core::ops::BitOr for HoistingKind {
    type Output = Self;

    fn bitor(self, o: Self) -> Self {
        Self(self.0 | o.0)
    }
}

/// A symbol's visibility (`SymbolTable::Visibility`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Public,
    Private,
    Nested,
}

/// A use of a symbol: the op that names it and the path it names it by (`SymbolTable::SymbolUse`)
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolUse<'a> {
    pub user: OpId,
    pub path: Vec<Str<'a>>,
}

/// What a call calls: a symbol, or a value (`CallInterfaceCallable`)
#[derive(Debug, Clone, PartialEq)]
pub enum Callable<'a> {
    Symbol(Vec<Str<'a>>),
    Value(ValueId),
}

/// The memory a side effect is on
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resource {
    Default,
    AutomaticAllocationScope,
    Test,
    TestNonAddressable,
    TestNonAddressableSubA,
    TestNonAddressableSubB,
    TestNonAddressableA,
    TestNonAddressableB,
    AccRuntimeCounters,
    AccConstruct,
    AccCurrentDeviceId,
}

impl Resource {
    const TABLE: &[(&str, Resource)] = &[
        ("DefaultResource", Resource::Default),
        ("AutomaticAllocationScopeResource", Resource::AutomaticAllocationScope),
        ("TestResource", Resource::Test),
        ("RuntimeCounters", Resource::AccRuntimeCounters),
        ("ConstructResource", Resource::AccConstruct),
        ("CurrentDeviceIdResource", Resource::AccCurrentDeviceId),
    ];

    pub fn parent(self) -> Option<Self> {
        match self {
            Resource::Default => None,
            Resource::TestNonAddressableA => Some(Resource::TestNonAddressableSubA),
            Resource::TestNonAddressableB => Some(Resource::TestNonAddressableSubB),
            _ => Some(Resource::Default),
        }
    }

    pub fn addressable(self) -> bool {
        !matches!(
            self,
            Resource::TestNonAddressable
                | Resource::TestNonAddressableSubA
                | Resource::TestNonAddressableSubB
                | Resource::TestNonAddressableA
                | Resource::TestNonAddressableB
                | Resource::AccRuntimeCounters
                | Resource::AccConstruct
                | Resource::AccCurrentDeviceId
        )
    }

    pub fn under(self, other: Self) -> bool {
        core::iter::successors(Some(self), |r| r.parent()).any(|r| r == other)
    }

    pub fn disjoint(self, other: Self) -> bool {
        !self.under(other) && !other.under(self)
    }
}

impl From<&str> for Resource {
    fn from(name: &str) -> Self {
        Self::TABLE.iter().find(|(n, _)| *n == name).map_or(Resource::Default, |(_, r)| *r)
    }
}

/// A memory effect of an op (`SideEffects::EffectInstance<MemoryEffects::Effect>`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectInstance {
    pub kind: EffectKind,
    pub value: Option<ValueId>,
    pub resource: Resource,
}

impl EffectInstance {
    pub const fn on(kind: EffectKind, value: Option<ValueId>) -> Self {
        Self { kind, value, resource: Resource::Default }
    }

    pub fn conflicts(&self, read: &EffectInstance) -> bool {
        !self.resource.disjoint(read.resource)
            && !(read.value.is_some() && !self.resource.addressable())
            && !(self.value.is_some() && !read.resource.addressable())
    }
}

/// A slot of memory an allocation makes: its pointer and the type it holds (`MemorySlot`)
#[derive(Debug, Clone, PartialEq)]
pub struct MemorySlot<'a> {
    pub ptr: ValueId,
    pub elem: Type<'a>,
}

/// A memory slot made of parts, each reached by an index attribute (`DestructurableMemorySlot`)
#[derive(Debug, Clone, PartialEq)]
pub struct DestructurableMemorySlot<'a> {
    pub slot: MemorySlot<'a>,
    pub subelements: Vec<(Attribute<'a>, Type<'a>)>,
}

/// Whether a memory op goes once its slot is promoted (`DeletionKind`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deletion {
    Keep,
    Delete,
}

/// A size in bits, scaled by the vector length when `scalable` (`llvm::TypeSize`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeSize {
    pub bits: u64,
    pub scalable: bool,
}

/// A range of a loop's iteration space: offset, size and stride (`Range`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub offset: Ofr,
    pub size: Ofr,
    pub stride: Ofr,
}

/// A loop of a tiled op's iteration space (`utils::IteratorType`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IteratorType {
    Parallel,
    Reduction,
}

/// How a reduction is tiled (`ReductionTilingStrategy`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReductionTilingStrategy {
    FullReduction,
    PartialReductionOuterReduction,
    PartialReductionOuterParallel,
}

/// How an inner tile lines up with the dimension it tiles (`InnerTileAlignment`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InnerTileAlignment {
    Aligned,
    Unaligned,
    Unknown,
}

/// What tiling an op made: the tiled ops, the values for its results, and the slices it
/// took of its operands (`TilingResult`)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TilingResult {
    pub tiled_ops: Vec<OpId>,
    pub tiled_values: Vec<ValueId>,
    pub generated_slices: Vec<OpId>,
}

/// What merging partial reductions made (`MergeResult`)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MergeResult {
    pub merge_ops: Vec<OpId>,
    pub replacements: Vec<ValueId>,
}

/// A slice of a hyperrectangle: offsets, sizes and strides (`HyperrectangularSlice`)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HyperrectangularSlice {
    pub offsets: Vec<Ofr>,
    pub sizes: Vec<Ofr>,
    pub strides: Vec<Ofr>,
}

/// The integer range of a value, both signed and unsigned (`ConstantIntRanges`)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstantIntRanges {
    pub umin: ApInt,
    pub umax: ApInt,
    pub smin: ApInt,
    pub smax: ApInt,
}

/// The integer range of a value, if one is known (`IntegerValueRange`)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IntegerValueRange(pub Option<ConstantIntRanges>);

/// What a value is known to be divisible by (`IntegerDivisibility`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntegerDivisibility {
    pub unsigned: u64,
    pub signed: u64,
}

/// The ranges of a strided memref's offset, sizes and strides (`StridedMetadataRange`)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StridedMetadataRange {
    pub offsets: Vec<ConstantIntRanges>,
    pub sizes: Vec<ConstantIntRanges>,
    pub strides: Vec<ConstantIntRanges>,
}

/// What a shaped result's type is known to be: its dims (dynamic as `None`), element type and
/// attribute, any of which may be unknown (`ShapedTypeComponents`)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShapedTypeComponents<'a> {
    pub dims: Option<Vec<Option<i64>>>,
    pub element: Option<Type<'a>>,
    pub attr: Option<Attribute<'a>>,
}

/// What a transform IR value is associated with: payload ops for an op handle, payload values
/// for a value handle, attributes for a parameter
#[derive(Clone, Debug, PartialEq)]
pub enum TransformPayload<'a> {
    Ops(Vec<OpId>),
    Values(Vec<ValueId>),
    Params(Vec<Attribute<'a>>),
}

impl<'a> TransformPayload<'a> {
    pub fn ops(&self) -> &[OpId] {
        match self {
            TransformPayload::Ops(o) => o,
            _ => &[],
        }
    }

    pub fn values(&self) -> &[ValueId] {
        match self {
            TransformPayload::Values(v) => v,
            _ => &[],
        }
    }

    pub fn params(&self) -> &[Attribute<'a>] {
        match self {
            TransformPayload::Params(p) => p,
            _ => &[],
        }
    }

    pub fn len(&self) -> usize {
        match self {
            TransformPayload::Ops(o) => o.len(),
            TransformPayload::Values(v) => v.len(),
            TransformPayload::Params(p) => p.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// DiagnosedSilenceableFailure: success, a failure the enclosing transform may recover from, or
/// one it may not, with the op the message is about
#[derive(Clone, Debug, PartialEq)]
pub enum Diagnosed {
    Success,
    Silenceable(Option<OpId>, String),
    Definite(Option<OpId>, String),
}

impl Diagnosed {
    pub fn succeeded(&self) -> bool {
        matches!(self, Diagnosed::Success)
    }
}

/// TransformState: the payload each transform IR value in scope is associated with
#[derive(Clone, Debug, Default)]
pub struct TransformState<'a> {
    pub mapping: BTreeMap<ValueId, TransformPayload<'a>>,
}

impl<'a> TransformState<'a> {
    pub fn payload(&self, v: ValueId) -> Option<&TransformPayload<'a>> {
        self.mapping.get(&v)
    }

    pub fn payload_ops(&self, v: ValueId) -> &[OpId] {
        self.mapping.get(&v).map_or(&[], TransformPayload::ops)
    }

    pub fn payload_values(&self, v: ValueId) -> &[ValueId] {
        self.mapping.get(&v).map_or(&[], TransformPayload::values)
    }

    pub fn params(&self, v: ValueId) -> &[Attribute<'a>] {
        self.mapping.get(&v).map_or(&[], TransformPayload::params)
    }

    pub fn set(&mut self, v: ValueId, p: TransformPayload<'a>) {
        self.mapping.insert(v, p);
    }

    /// Drops the erased payload op `op` from every handle
    pub fn forget(&mut self, op: OpId) {
        for p in self.mapping.values_mut() {
            if let TransformPayload::Ops(o) = p {
                o.retain(|x| *x != op);
            }
        }
    }

    /// Points every handle to `old` at `new` instead
    pub fn replace(&mut self, old: OpId, new: OpId) {
        for p in self.mapping.values_mut() {
            if let TransformPayload::Ops(o) = p {
                for x in o.iter_mut().filter(|x| **x == old) {
                    *x = new;
                }
            }
        }
    }
}

/// TransformResults: the payload of each result of the transform op applied, by result
#[derive(Clone, Debug, Default)]
pub struct TransformResults<'a> {
    pub results: BTreeMap<ValueId, TransformPayload<'a>>,
}

impl<'a> TransformResults<'a> {
    pub fn set(&mut self, result: ValueId, p: TransformPayload<'a>) {
        self.results.insert(result, p);
    }
}

// ---- interfaces/alignment_attr_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/AlignmentAttrInterface.td: do not edit.

/// An interface for operations that carry an optional alignment attribute and
/// want to expose it as an `llvm::MaybeAlign` helper.
///
pub trait AlignmentAttrOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the alignment encoded on the operation as an `llvm::MaybeAlign`.
    /// Operations providing a differently named accessor can override the
    /// default implementation.
    ///
    fn get_maybe_align(&self, cx: &C::Ir<'a>, op: OpId) -> Option<u64>;
}

impl<C: Context> Interface for dyn AlignmentAttrOpInterface<'static, C> {
    type Dyn<'a> = dyn AlignmentAttrOpInterface<'a, C> + 'a;
}

// ---- interfaces/allocation_op_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Dialect/Bufferization/IR/AllocationOpInterface.td: do not edit.

/// This interface provides general allocation-related methods that are
/// designed for allocation operations. For example, it offers the ability to
/// construct associated deallocation and clone operations that are compatible
/// with the current allocation operation.
///
pub trait AllocationOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Builds a deallocation operation using the provided builder and the
    /// current allocation value (which refers to the current Op implementing
    /// this interface). The allocation value is a result of the current
    /// operation implementing this interface. If there is no compatible
    /// deallocation operation, this method can return ::std::nullopt.
    ///
    fn build_dealloc(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, alloc: ValueId) -> Option<OpId>;

    /// Builds a clone operation using the provided builder and the current
    /// allocation value (which refers to the current Op implementing this
    /// interface). The allocation value is a result of the current operation
    /// implementing this interface. If there is no compatible clone operation,
    /// this method can return ::std::nullopt.
    ///
    fn build_clone(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, alloc: ValueId) -> Option<ValueId>;

    /// Returns the kind of hoisting supported for the buffer allocated by this
    /// operation.
    ///
    fn get_hoisting_kind(&self, cx: &C::Ir<'a>, op: OpId) -> HoistingKind;

    /// Builds a stack allocation operation using the provided builder and the
    /// current allocation value (which refers to the current Op implementing this
    /// interface). The allocation value is a result of the current
    /// operation implementing this interface. If there is no compatible
    /// stack allocation operation, this method can return ::std::nullopt.
    ///
    fn build_promoted_alloc(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, alloc: ValueId) -> Option<OpId>;
}

impl<C: Context> Interface for dyn AllocationOpInterface<'static, C> {
    type Dyn<'a> = dyn AllocationOpInterface<'a, C> + 'a;
}

// ---- interfaces/arith_ops_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Dialect/Arith/IR/ArithOpsInterfaces.td: do not edit.

/// Access to operation fastmath flags.
///
pub trait ArithFastMathInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns a FastMathFlagsAttr attribute for the operation
    fn get_fast_math_flags_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Returns the name of the FastMathFlagsAttr attribute
    ///                          for the operation
    fn get_fast_math_attr_name(&self, cx: &C::Ir<'a>, op: OpId) -> String;
}

impl<C: Context> Interface for dyn ArithFastMathInterface<'static, C> {
    type Dyn<'a> = dyn ArithFastMathInterface<'a, C> + 'a;
}

/// Access to op integer overflow flags.
///
pub trait ArithIntegerOverflowFlagsInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns an IntegerOverflowFlagsAttr attribute for the operation
    fn get_overflow_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Returns whether the operation has the No Unsigned Wrap keyword
    fn has_no_unsigned_wrap(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns whether the operation has the No Signed Wrap keyword
    fn has_no_signed_wrap(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns the name of the IntegerOverflowFlagsAttr attribute
    ///                          for the operation
    fn get_integer_overflow_attr_name(&self, cx: &C::Ir<'a>, op: OpId) -> String;
}

impl<C: Context> Interface for dyn ArithIntegerOverflowFlagsInterface<'static, C> {
    type Dyn<'a> = dyn ArithIntegerOverflowFlagsInterface<'a, C> + 'a;
}

/// Access to op non-negative (nneg) flag.
///
pub trait ArithNonNegFlagInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns whether the operation has the nneg flag set
    fn get_non_neg(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Set the nneg flag for the operation
    fn set_non_neg(&mut self, non_neg: bool);

    /// Returns the name of the NonNeg flag attribute for
    ///                          the operation
    fn get_non_neg_flag_attr_name(&self, cx: &C::Ir<'a>, op: OpId) -> String;
}

impl<C: Context> Interface for dyn ArithNonNegFlagInterface<'static, C> {
    type Dyn<'a> = dyn ArithNonNegFlagInterface<'a, C> + 'a;
}

/// Access to op rounding mode.
///
pub trait ArithRoundingModeInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns a RoundingModeAttr attribute for the operation
    fn get_rounding_mode_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Attribute<'a>>;

    /// Returns the name of the RoundingModeAttr attribute for
    ///                          the operation
    fn get_rounding_mode_attr_name(&self, cx: &C::Ir<'a>, op: OpId) -> String;
}

impl<C: Context> Interface for dyn ArithRoundingModeInterface<'static, C> {
    type Dyn<'a> = dyn ArithRoundingModeInterface<'a, C> + 'a;
}

// ---- interfaces/call_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/CallInterfaces.td: do not edit.

/// An operation that has argument and result attributes. This interface
/// provides functions to access and modify the argument and result
/// attributes of the operation.
///
pub trait ArgAndResultAttrsOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Get the array of argument attribute dictionaries. The method should
    /// return an array attribute containing only dictionary attributes equal in
    /// number to the number of arguments. Alternatively, the method can
    /// return null to indicate that there are no argument attributes.
    ///
    fn get_arg_attrs_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Get the array of result attribute dictionaries. The method should return
    /// an array attribute containing only dictionary attributes equal in number
    /// to the number of results. Alternatively, the method can return
    /// null to indicate that there are no result attributes.
    ///
    fn get_res_attrs_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Set the array of argument attribute dictionaries.
    ///
    fn set_arg_attrs_attr(&mut self, attrs: Attribute<'a>);

    /// Set the array of result attribute dictionaries.
    ///
    fn set_res_attrs_attr(&mut self, attrs: Attribute<'a>);

    /// Remove the array of argument attribute dictionaries. This is the same as
    /// setting all argument attributes to an empty dictionary. The method should
    /// return the removed attribute.
    ///
    fn remove_arg_attrs_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Remove the array of result attribute dictionaries. This is the same as
    /// setting all result attributes to an empty dictionary. The method should
    /// return the removed attribute.
    ///
    fn remove_res_attrs_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;
}

impl<C: Context> Interface for dyn ArgAndResultAttrsOpInterface<'static, C> {
    type Dyn<'a> = dyn ArgAndResultAttrsOpInterface<'a, C> + 'a;
}

/// A call-like operation is one that transfers control from one sub-routine to
/// another. These operations may be traditional direct calls `call @foo`, or
/// indirect calls to other operations `call_indirect %foo`. An operation that
/// uses this interface, must *not* also provide the `CallableOpInterface`.
///
pub trait CallOpInterface<'a, C: Context>: OpInterface<'a> + ArgAndResultAttrsOpInterface<'a, C> {
    /// Returns the callee of this call-like operation. A `callee` is either a
    /// reference to a symbol, via SymbolRefAttr, or a reference to a defined
    /// SSA value. If the reference is an SSA value, the SSA value corresponds
    /// to a region of a lambda-like operation.
    ///
    fn get_callable_for_callee(&self, cx: &C::Ir<'a>, op: OpId) -> Callable<'a>;

    /// Sets the callee of this call-like operation. A `callee` is either a
    /// reference to a symbol, via SymbolRefAttr, or a reference to a defined
    /// SSA value. The type of the `callee` is expected to be the same as the
    /// return type of `getCallableForCallee`, e.g., `callee` should be
    /// SymbolRefAttr for `func.call`.
    ///
    fn set_callee_from_callable(&mut self, callee: Callable<'a>);

    /// Returns the operands within this call that are used as arguments to the
    /// callee.
    ///
    fn get_arg_operands(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<ValueId>;

    /// Returns the operands within this call that are used as arguments to the
    /// callee as a mutable range.
    ///
    fn get_arg_operands_mutable(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Operand>;

    /// Resolve the callable operation for given callee to a
    /// CallableOpInterface, or nullptr if a valid callable was not resolved.
    /// `symbolTable` parameter allow for using a cached symbol table for symbol
    /// lookups instead of performing an O(N) scan.
    ///
    fn resolve_callable_in_table(&self, cx: &C::Ir<'a>, op: OpId) -> Option<OpId>;

    /// Resolve the callable operation for given callee to a
    /// CallableOpInterface, or nullptr if a valid callable was not resolved.
    ///
    fn resolve_callable(&self, cx: &C::Ir<'a>, op: OpId) -> Option<OpId>;
}

impl<C: Context> Interface for dyn CallOpInterface<'static, C> {
    type Dyn<'a> = dyn CallOpInterface<'a, C> + 'a;
}

/// A callable operation is one who represents a potential sub-routine, and may
/// be a target for a call-like operation (those providing the CallOpInterface
/// above). These operations may be traditional functional operation
/// `func @foo(...)`, as well as function producing operations
/// `%foo = dialect.create_function(...)`. These operations may only contain a
/// single region, or subroutine.
///
pub trait CallableOpInterface<'a, C: Context>: OpInterface<'a> + ArgAndResultAttrsOpInterface<'a, C> {
    /// Returns the region on the current operation that is callable. This may
    /// return null in the case of an external callable object, e.g. an external
    /// function.
    ///
    fn get_callable_region(&self, cx: &C::Ir<'a>, op: OpId) -> Option<RegionId>;

    /// Returns the callable's argument types based exclusively on the type (to
    /// allow for this method may be called on function declarations).
    ///
    fn get_argument_types(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Type<'a>>;

    /// Returns the callable's result types based exclusively on the type (to
    /// allow for this method may be called on function declarations).
    ///
    fn get_result_types(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Type<'a>>;
}

impl<C: Context> Interface for dyn CallableOpInterface<'static, C> {
    type Dyn<'a> = dyn CallableOpInterface<'a, C> + 'a;
}

// ---- interfaces/cast_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/CastInterfaces.td: do not edit.

/// A cast-like operation is one that converts from a set of input types to a
/// set of output types. The arity of the inputs may be from 0-N, whereas the
/// arity of the outputs may be anything from 1-N. Cast-like operations are
/// trivially removable in cases where they produce an No-op, i.e when the
/// input types and output types match 1-1.
///
pub trait CastOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns true if the given set of input and result types are compatible
    /// to cast using this cast operation.
    ///
    fn are_cast_compatible(&self, cx: &C::Ir<'a>, op: OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool;
}

impl<C: Context> Interface for dyn CastOpInterface<'static, C> {
    type Dyn<'a> = dyn CastOpInterface<'a, C> + 'a;
}

// ---- interfaces/control_flow_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/ControlFlowInterfaces.td: do not edit.

/// This interface provides information for branching terminator operations,
/// i.e. terminator operations with successors.
///
/// This interface is meant to model well-defined cases of control-flow of
/// value propagation, where what occurs along control-flow edges is assumed to
/// be side-effect free. For example, corresponding successor operands and
/// successor block arguments may have different types. In such cases,
/// `areTypesCompatible` can be implemented to compare types along control-flow
/// edges. By default, type equality is used.
///
pub trait BranchOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the operands that correspond to the arguments of the successor
    /// at the given index. It consists of a number of operands that are
    /// internally produced by the operation, followed by a range of operands
    /// that are forwarded. An example operation making use of produced
    /// operands would be:
    ///
    /// ```mlir
    /// invoke %function(%0)
    ///     label ^success ^error(%1 : i32)
    ///
    /// ^error(%e: !error, %arg0: i32):
    ///     ...
    /// ```
    ///
    /// The operand that would map to the `^error`s `%e` operand is produced
    /// by the `invoke` operation, while `%1` is a forwarded operand that maps
    /// to `%arg0` in the successor.
    ///
    /// Produced operands always map to the first few block arguments of the
    /// successor, followed by the forwarded operands. Mapping them in any
    /// other order is not supported by the interface.
    ///
    /// By having the forwarded operands last allows users of the interface
    /// to append more forwarded operands to the branch operation without
    /// interfering with other successor operands.
    ///
    fn get_successor_operands(&self, cx: &C::Ir<'a>, op: OpId, index: u32) -> SuccessorOperands<'a>;

    /// Returns the `BlockArgument` corresponding to operand `operandIndex` in
    /// some successor, or std::nullopt if `operandIndex` isn't a successor operand
    /// index.
    ///
    fn get_successor_block_argument(&self, cx: &C::Ir<'a>, op: OpId, operand_index: u32) -> Option<ValueId>;

    /// Returns the successor that would be chosen with the given constant
    /// operands. Returns nullptr if a single successor could not be chosen.
    ///
    fn get_successor_for_operands(&self, cx: &C::Ir<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Option<BlockId>;

    /// This method is called to compare types along control-flow edges. By
    /// default, the types are checked as equal.
    ///
    fn are_types_compatible(&self, cx: &C::Ir<'a>, op: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool;
}

impl<C: Context> Interface for dyn BranchOpInterface<'static, C> {
    type Dyn<'a> = dyn BranchOpInterface<'a, C> + 'a;
}

/// This interface provides information for region-holding operations that
/// exhibit branching behavior between held regions. It models the control flow
/// edges between regions (and between the op and its regions), as well as the
/// data flow (value propagation) that occurs along those control flow edges.
///
/// This interface is meant to model well-defined cases of control-flow and
/// value propagation, where what occurs along control-flow edges is assumed to
/// be side-effect free.
///
/// A "region branch point" indicates the point from which a branch (edge)
/// originates. It can indicate:
/// 1. A `RegionBranchTerminatorOpInterface` terminator in any of the
///    immediately nested regions of this op.
/// 2. `RegionBranchPoint::parent()`: the branch originates from outside of the
///    op, i.e., when first executing this op.
///
/// When branching from a region branch point to a region successor, the
/// "successor operands" to be forwarded from the region branch point can be
/// specified with `getEntrySuccessorOperands` /
/// `RegionBranchTerminatorOpInterface::getSuccessorOperands`.
///
/// A "region successor" indicates the target of a branch. It can indicate:
/// 1. A region of this op.
/// 2. A parent operation, i.e., the control flow leaves/resumes after that op.
///
/// The SSA values to which successor operands are forwarded are called
/// "successor inputs".
///
/// By default, successor operands and successor block arguments/successor
/// results must have the same type. `areTypesCompatible` can be implemented to
/// allow non-equal types.
///
///
/// Note: This interface works in conjunction with
/// `RegionBranchTerminatorOpInterface`. All immediately nested block
/// terminators that model branching between regions must implement the
/// `RegionBranchTerminatorOpInterface`. Otherwise, analyses/transformations
/// may miss control flow edges and produce incorrect results. Not every block
/// terminator is necessarily a region branch terminator: e.g., in the presence
/// of unstructured control flow, a block terminator could indicate a branch to
/// a different block within the same region.
///
/// Example:
///
/// ```text
/// %r = scf.for %iv = %lb to %ub step %step iter_args(%a = %b)
///     -> tensor<5xf32> {
///   ...
///   scf.yield %c : tensor<5xf32>
/// }
/// ```
///
/// `scf.for` has one region. There are two region branch points with two
/// identical region successors:
/// * parent => op(%r), region0(%a)
/// * `scf.yield` => op(%r), region0(%a)
///
/// `%a` and %r are successor inputs. `%b` is an entry successor operand. `%c`
/// is a successor operand.
///
pub trait RegionBranchOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the operands of this operation that are forwarded to the
    /// successor inputs when branching to `successor`. `successor` is
    /// guaranteed to be among the successors that are returned by
    /// `getEntrySuccessorRegions`/`getSuccessorRegions(parent())`.
    ///
    /// Example: In the above example, this method returns the operand %b of the
    /// `scf.for` op, regardless of the value of `successor`. I.e., this op always
    /// forwards the same operands, regardless of whether the loop has 0 or more
    /// iterations.
    ///
    fn get_entry_successor_operands(&self, cx: &C::Ir<'a>, op: OpId, successor: Succ) -> Vec<ValueId>;

    /// Returns all potential region successors when first executing the op.
    ///
    /// Unlike `getSuccessorRegions`, this method also receives the constant
    /// operands of this op (one entry per operand, "null" if the operand has
    /// no/unknown constant value). The implementation may use this information
    /// to filter out successors. By default, it simply dispatches to
    /// `getSuccessorRegions`.
    ///
    /// Note: The control flow does not necessarily have to enter any region of
    /// this op.
    ///
    /// Example: In the above example, this method may return two region
    /// region successors: the single region of the `scf.for` op and the
    /// `scf.for` operation (that implements this interface). If %lb, %ub, %step
    /// are constants and it can be determined the loop does not have any
    /// iterations, this method may choose to return only this operation.
    /// Similarly, if it can be determined that the loop has at least one
    /// iteration, this method may choose to return only the region of the loop.
    ///
    fn get_entry_successor_regions(&self, cx: &C::Ir<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<Succ>;

    /// Returns all potential region successors when branching from `point`.
    /// These are the regions that may be selected during the flow of control.
    ///
    /// When `point = RegionBranchPoint::parent()`, this method returns the
    /// region successors when entering the operation. Otherwise, this method
    /// returns the successor regions when branching from the region indicated
    /// by `point`.
    ///
    /// Example: In the above example, this method returns the region of the
    /// `scf.for` and `parent` for either region branch point. An implementation
    /// may choose to filter out region successors when it is statically known
    /// (e.g., by examining the operands of this op) that those successors are
    /// not branched to.
    ///
    fn get_successor_regions(&self, cx: &C::Ir<'a>, op: OpId, point: Point) -> Vec<Succ>;

    /// Returns all potential region successors when branching from any
    /// terminator in `region`.
    ///
    fn get_successor_regions_with_region(&self, cx: &C::Ir<'a>, op: OpId, region: RegionId) -> Vec<Succ>;

    /// Return all successor inputs for the given region successor. If the
    /// given region successor is a region, then the returned values are block
    /// arguments. Otherwise, if the given region successor is an operation,
    /// the returned values are op results.
    ///
    fn get_successor_inputs(&self, cx: &C::Ir<'a>, op: OpId, successor: Succ) -> Vec<ValueId>;

    /// Returns all potential branching points (predecessors) for a given
    /// region successor.
    ///
    fn get_predecessors(&self, cx: &C::Ir<'a>, op: OpId, successor: Succ) -> Vec<Point>;

    /// Returns all potential values across all (predecessors) for a given successor
    /// input, modeled by its index (its position in the list of values).
    ///
    fn get_predecessor_values(&self, cx: &C::Ir<'a>, op: OpId, successor: Succ, index: i32) -> Vec<ValueId>;

    /// Populates `invocationBounds` with the minimum and maximum number of
    /// times this operation will invoke the attached regions (assuming the
    /// regions yield normally, i.e. do not abort or invoke an infinite loop).
    /// The minimum number of invocations is at least 0. If the maximum number
    /// of invocations cannot be statically determined, then it will be set to
    /// `InvocationBounds::getUnknown()`.
    ///
    /// This method also passes along the constant operands of this op.
    /// `operands` contains an entry for every operand of this op, with a null
    /// attribute if the operand has no constant value.
    ///
    /// This method may be called speculatively on operations where the provided
    /// operands are not necessarily the same as the operation's current
    /// operands. This may occur in analyses that wish to determine "what would
    /// be the region invocations if these were the operands?"
    ///
    fn get_region_invocation_bounds(&self, cx: &C::Ir<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<InvocationBounds>;

    /// This method is called to compare types along control-flow edges. By
    /// default, the types are checked as equal.
    ///
    fn are_types_compatible(&self, cx: &C::Ir<'a>, op: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool;
}

impl<C: Context> Interface for dyn RegionBranchOpInterface<'static, C> {
    type Dyn<'a> = dyn RegionBranchOpInterface<'a, C> + 'a;
}

/// This interface provides information for branching terminator operations
/// in the presence of a parent `RegionBranchOpInterface` implementation. It
/// acts as a marker for valid region branch points and specifies which
/// operands are passed to which region successor.
///
/// Note: If an operation does not implement the
/// `RegionBranchTerminatorOpInterface`, then that op has no region successors.
/// (However, there may be other block terminators in the same region that
/// implement the `RegionBranchTerminatorOpInterface`, so the enclosing region
/// may have region successors.)
///
pub trait RegionBranchTerminatorOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns a mutable range of operands that are semantically "returned" by
    /// passing them to the region successor indicated by `point`.
    ///
    fn get_mutable_successor_operands(&self, cx: &C::Ir<'a>, op: OpId, point: Succ) -> Vec<Operand>;

    /// Returns all potential region successors that are branched to after this
    /// terminator based on the given constant operands.
    ///
    /// This method also receives the constant operands of this op (one entry
    /// per operand, "null" if the operand has no/unknown constant value). The
    /// implementation may use this information to filter out successors.
    /// By default, it simply dispatches to the parent
    /// `RegionBranchOpInterface`'s `getSuccessorRegions` implementation.
    ///
    fn get_successor_regions(&self, cx: &C::Ir<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<Succ>;
}

impl<C: Context> Interface for dyn RegionBranchTerminatorOpInterface<'static, C> {
    type Dyn<'a> = dyn RegionBranchTerminatorOpInterface<'a, C> + 'a;
}

/// This interface provides information for select-like operations, i.e.,
/// operations that forward specific operands to the output, depending on a
/// binary condition.
///
/// If the value of the condition is 1, then the `true` operand is returned,
/// and the third operand is ignored, even if it was poison.
///
/// If the value of the condition is 0, then the `false` operand is returned,
/// and the second operand is ignored, even if it was poison.
///
/// If the condition is poison, then poison is returned.
///
/// Implementing operations can also accept shaped conditions, in which case
/// the operation works element-wise.
///
pub trait SelectLikeOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the operand that would be chosen for a false condition.
    ///
    fn get_false_value(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Returns the operand that would be chosen for a true condition.
    ///
    fn get_true_value(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Returns the condition operand.
    ///
    fn get_condition(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;
}

impl<C: Context> Interface for dyn SelectLikeOpInterface<'static, C> {
    type Dyn<'a> = dyn SelectLikeOpInterface<'a, C> + 'a;
}

/// This interface provides weight information for branching terminator
/// operations, i.e. terminator operations with successors.
///
/// This interface provides methods for getting/setting integer weights of each
/// branch. The probability of executing a branch is computed as the ratio
/// between the branch's weight and the total sum of the weights (which cannot
/// be zero). The weights are optional. If they are provided, then their number
/// must match the number of successors of the operation.
///
/// Note that the branch weight use an i32 representation but they are to be
/// interpreted as unsigned integers.
///
/// The default implementations of the methods expect the operation
/// to have an attribute of type DenseI32ArrayAttr named branch_weights.
///
pub trait WeightedBranchOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the branch weights
    fn get_weights(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<i32>;

    /// Sets the branch weights
    fn set_weights(&mut self, weights: &[i32]);
}

impl<C: Context> Interface for dyn WeightedBranchOpInterface<'static, C> {
    type Dyn<'a> = dyn WeightedBranchOpInterface<'a, C> + 'a;
}

/// This interface provides weight information for region operations
/// that exhibit branching behavior between held regions.
///
/// This interface provides methods for getting/setting integer weights of each
/// branch. The probability of executing a region is computed as the ratio
/// between the region branch's weight and the total sum of the weights (which
/// cannot be zero). The weights are optional. If they are provided, then their
/// number must match the number of regions held by the operation (including
/// empty regions).
///
/// The weights specify the probability of branching to a particular
/// region when first executing the operation.
/// For example, for loop-like operations with a single region
/// the weight specifies the probability of entering the loop.
///
/// Note that the branch weight use an i32 representation but they are to be
/// interpreted as unsigned integers.
///
/// The default implementations of the methods expect the operation
/// to have an attribute of type DenseI32ArrayAttr named branch_weights.
///
pub trait WeightedRegionBranchOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the region weights
    fn get_weights(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<i32>;

    /// Sets the region weights
    fn set_weights(&mut self, weights: &[i32]);
}

impl<C: Context> Interface for dyn WeightedRegionBranchOpInterface<'static, C> {
    type Dyn<'a> = dyn WeightedRegionBranchOpInterface<'a, C> + 'a;
}

// ---- interfaces/data_layout_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/DataLayoutInterfaces.td: do not edit.

/// Interface for operations that can have a data layout specification attached.
///
/// The `DataLayout` object, which can be used for data layout queries, can be
/// constructed for such operations. The absence of a data layout specification
/// must be handled without failing.
///
/// Concrete operations must implement the hook returning the data layout
/// specification. They may optionally override the methods used in data layout
/// queries, default implementations of which provide predefined answers for
/// built-in types and dispatch to the type interface for all other types. These
/// methods must be idempotent, that is return the same result on repeated
/// queries with the same parameters. They are declared static and therefore
/// have no access to the operation or its attributes. Instead, they receive a
/// list of data layout entries relevant to the request. The entries are known
/// to have passed the spec and entry verifier.
///
pub trait DataLayoutOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the data layout specification for this op, or null if it does not exist.
    fn get_data_layout_spec(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Returns the target system desc specification for this op, or null if it does not exist.
    fn get_target_system_spec(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Returns the size of the given type computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_type_size(&self, cx: &C::Ir<'a>, op: OpId, type_: Type<'a>, data_layout: &C::DataLayout, params: &[Attribute<'a>]) -> TypeSize;

    /// Returns the size of the given type in bits computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_type_size_in_bits(&self, cx: &C::Ir<'a>, op: OpId, type_: Type<'a>, data_layout: &C::DataLayout, params: &[Attribute<'a>]) -> TypeSize;

    /// Returns the alignment required by the ABI for the given type computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_type_abi_alignment(&self, cx: &C::Ir<'a>, op: OpId, type_: Type<'a>, data_layout: &C::DataLayout, params: &[Attribute<'a>]) -> u64;

    /// Returns the alignment preferred by the given type computed using the relevant entries. The data layoutobject can be used for recursive queries.
    fn get_type_preferred_alignment(&self, cx: &C::Ir<'a>, op: OpId, type_: Type<'a>, data_layout: &C::DataLayout, params: &[Attribute<'a>]) -> u64;

    /// Returns the bitwidth that should be used when performing index computations for the type computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_index_bitwidth(&self, cx: &C::Ir<'a>, op: OpId, type_: Type<'a>, data_layout: &C::DataLayout, params: &[Attribute<'a>]) -> Option<u64>;

    /// Returns the endianness used by the ABI computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_endianness(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the memory space used by the ABI computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_default_memory_space(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the memory space used by the ABI computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_alloca_memory_space(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the mangling mode computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_mangling_mode(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the memory space used by the ABI computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_program_memory_space(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the memory space used by the ABI computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_global_memory_space(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the natural stack alignment in bits computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_stack_alignment(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> u64;

    /// Returns the function pointer alignment in bits computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_function_pointer_alignment(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the legal int widths, each width in bits computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_legal_int_widths(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the value of the property, if the property is defined. Otherwise, it returns std::nullopt.
    fn get_device_property_value(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Option<Attribute<'a>>;
}

impl<C: Context> Interface for dyn DataLayoutOpInterface<'static, C> {
    type Dyn<'a> = dyn DataLayoutOpInterface<'a, C> + 'a;
}

// ---- interfaces/destination_style_op_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/DestinationStyleOpInterface.td: do not edit.

/// Ops that are in destination style have designated "init" operands, which act
/// as initial tensor values for the results of the operation or the init
/// buffers to which the results of the op will be written.
///
/// Init operands must be tensors or memrefs. Input operands can have any type.
/// All non-init operands are DPS inputs.
///
/// The init operands of this op are specified by the MutableOperandRange that
/// the `getDpsInitsMutable` interface methods returns. This implies that the
/// init operands must be a consecutive range of operands.
///
/// Each tensor init operand is tied to a corresponding tensor OpResult in a
/// 1-to-1 fashion. The i-th init tensor is tied to the i-th OpResult. The op
/// may not have any additional OpResults. Init operands and their tied
/// OpResults have the same type. Dynamic dimension sizes also match at runtime.
///
/// Note: This implies that a destination style op without any tensor inits must
/// not have any OpResults.
///
/// An op has "pure tensor semantics" if it has at least one tensor operand and
/// no buffer (memref) operands. It has "pure buffer semantics" if it has at
/// least one buffer (memref) operand and no tensor operands.
///
/// Destination-passing style abstraction makes certain transformations easier.
/// For example, tiling implementation can extract/insert slices from/into the
/// destination of an op and use the resulting shaped value as an iter_arg in
/// the surrounding loop structure. As another example, bufferization does not
/// have to allocate new buffers for destinations (in case of in-place
/// bufferization) and can directly reuse the existing destination buffer.
///
/// Example of a destination style op: `%r = tensor.insert_slice %t into %d`,
/// where `%t` is the single input and `%d` is the single init. `%d` is tied
/// to `%r`.
///
/// Example of an op that is not in destination style: `%r = tensor.pad %t`.
/// This op is not in destination style because `%r` and `%t` have different
/// shape.
///
pub trait DestinationStyleOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return start and end indices of the init operands range.
    fn get_dps_inits_mutable(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Operand>;
}

impl<C: Context> Interface for dyn DestinationStyleOpInterface<'static, C> {
    type Dyn<'a> = dyn DestinationStyleOpInterface<'a, C> + 'a;
}

// ---- interfaces/function_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/FunctionInterfaces.td: do not edit.

/// This interfaces provides support for interacting with operations that
/// behave like functions. In particular, these operations:
///
///   - must be symbols, i.e. have the `Symbol` trait.
///   - must have a single region, that may be comprised with multiple blocks,
///     that corresponds to the function body.
///     * when this region is empty, the operation corresponds to an external
///       function.
///     * leading arguments of the first block of the region are treated as
///       function arguments.
///
/// The function, aside from implementing the various interface methods,
/// should have the following ODS arguments:
///
///   - `function_type` (required)
///     * A TypeAttr that holds the signature type of the function.
///
///   - `arg_attrs` (optional)
///     * An ArrayAttr of DictionaryAttr that contains attribute dictionaries
///       for each of the function arguments.
///
///   - `res_attrs` (optional)
///     * An ArrayAttr of DictionaryAttr that contains attribute dictionaries
///       for each of the function results.
///
pub trait FunctionOpInterface<'a, C: Context>: OpInterface<'a> + SymbolOpInterface<'a, C> + CallableOpInterface<'a, C> {
    /// Returns the type of the function.
    ///
    fn get_function_type(&self, cx: &C::Ir<'a>, op: OpId) -> Type<'a>;

    /// Set the type of the function. This method should perform an unsafe
    /// modification to the function type; it should not update argument or
    /// result attributes.
    ///
    fn set_function_type_attr(&mut self, type_: Attribute<'a>);

    /// Returns a clone of the function type with the given argument and
    /// result types.
    ///
    /// Note: The default implementation assumes the function type has
    ///       an appropriate clone method:
    ///         `Type clone(ArrayRef<Type> inputs, ArrayRef<Type> results)`
    ///
    fn clone_type_with(&self, cx: &C::Ir<'a>, op: OpId, inputs: &[Type<'a>], results: &[Type<'a>]) -> Type<'a>;

    /// Verify the contents of the body of this function.
    ///
    /// Note: The default implementation merely checks that if the entry block
    /// exists, it has the same number and type of arguments as the function type.
    ///
    fn verify_body(&self, cx: &C::Ir<'a>, op: OpId) -> Result<(), Error>;

    /// Verify the type attribute of the function for derived op-specific
    /// invariants.
    ///
    fn verify_type(&self, cx: &C::Ir<'a>, op: OpId) -> Result<(), Error>;
}

impl<C: Context> Interface for dyn FunctionOpInterface<'static, C> {
    type Dyn<'a> = dyn FunctionOpInterface<'a, C> + 'a;
}

// ---- interfaces/indexing_map_op_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/IndexingMapOpInterface.td: do not edit.

/// Interface for operations that connect an iteration domain to operands via
/// affine maps. Provides methods to access indexing maps between iteration
/// domain and operand index spaces.
///
pub trait IndexingMapOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the indexing maps attribute within the current operation.
    ///
    fn get_indexing_maps(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Return the indexing maps within the current operation.
    ///
    fn get_indexing_maps_array(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<AffineMap>;

    /// Return the input or output indexing map for `opOperand`.
    ///
    fn get_matching_indexing_map(&self, cx: &C::Ir<'a>, op: OpId, op_operand: Operand) -> AffineMap;

    /// Hook to provide a custom AffineMap used to compute all the operand
    /// subshapes given loop bounds. This is used to answer the question: "given
    /// an iteration space over the codomain, what are the subshapes of the
    /// operands involved in the computation".
    /// The default behavior is to just concatenate all the indexing maps.
    /// A custom AffineMap allows providing a map that can be used to
    /// compute subshapes even in cases where the concatenation of indexing maps
    /// (i.e. the data traversal order) is not a simple permutation of the loop
    /// traversal order. It is then possible to define ops with skewed data
    /// traversal order for which we can still easily compute hyperrectangular
    /// loop bounds and subviews.
    ///
    fn get_loops_to_shapes_map(&self, cx: &C::Ir<'a>, op: OpId) -> AffineMap;

    /// Hook to provide a custom AffineMap used to construct the
    /// hyperrectangular loop iteration space given all the operand subshapes.
    /// This is used to answer the question:
    /// "Given a list of operand ranges, what is the subportion of the iteration
    /// space involved in the computation".
    /// This is the inverse problem of `getLoopsToShapesMap`.
    /// Return the empty AffineMap when such an AffineMap cannot be constructed.
    /// The default behavior is based on a very simple inference procedure that
    /// only works with permutation affine maps.
    /// A more advanced Tensor-Comprehension like inference is possible but has
    /// proven to be ambiguous in unfavorable case.
    /// A safer and more robust alternative is to allow each op to define
    /// its own AffineMap.
    ///
    fn get_shapes_to_loops_map(&self, cx: &C::Ir<'a>, op: OpId) -> AffineMap;

    /// Returns the static shape of the underlying operand (note this is
    /// op-specific behavior).
    /// Returns ShapedType::kDynamic for non-statically-known loop ranges.
    ///
    fn get_static_operand_shape(&self, cx: &C::Ir<'a>, op: OpId, op_operand: Operand) -> Vec<i64>;

    /// Returns loop ranges by composing `getShapesToLoopsMap()` with the
    /// flattened list of operand shapes.
    /// Returns ShapedType::kDynamic for non-statically-known loop ranges.
    ///
    fn get_static_loop_ranges(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<i64>;
}

impl<C: Context> Interface for dyn IndexingMapOpInterface<'static, C> {
    type Dyn<'a> = dyn IndexingMapOpInterface<'a, C> + 'a;
}

// ---- interfaces/infer_int_divisibility_op_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/InferIntDivisibilityOpInterface.td: do not edit.

/// Allows operations to participate in integer divisibility analysis.
///
pub trait InferIntDivisibilityOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Infer the divisibility of the results of this op given the
    /// divisibility of its arguments. For each result value, the method
    /// should call `setResultDivs` with that `Value` as an argument.
    ///
    fn infer_result_divisibility(&self, cx: &C::Ir<'a>, op: OpId, arg_divs: &[IntegerDivisibility], set_result_divs: &mut dyn FnMut(ValueId, IntegerDivisibility));
}

impl<C: Context> Interface for dyn InferIntDivisibilityOpInterface<'static, C> {
    type Dyn<'a> = dyn InferIntDivisibilityOpInterface<'a, C> + 'a;
}

// ---- interfaces/infer_int_range_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/InferIntRangeInterface.td: do not edit.

/// Allows operations to participate in range analysis for scalar integer values by
/// providing a methods that allows them to specify lower and upper bounds on their
/// result(s) given lower and upper bounds on their input(s) if known.
///
pub trait InferIntRangeInterface<'a, C: Context>: OpInterface<'a> {
    ///  Infer the bounds on the results of this op given the bounds on its arguments.
    ///  For each result value or block argument (that isn't a branch argument,
    ///  since the dataflow analysis handles those case), the method should call
    ///  `setValueRange` with that `Value` as an argument. When implemented,
    ///  `setValueRange` should be called on all result values for the operation.
    ///  When operations take non-integer inputs, the
    /// `inferResultRangesFromOptional` method should be implemented instead.
    ///
    ///  When called on an op that also implements the RegionBranchOpInterface
    ///  or BranchOpInterface, this method should not attempt to infer the values
    ///  of the branch results, as this will be handled by the analyses that use
    ///  this interface.
    ///
    ///  This function will only be called when at least one result of the op is a
    ///  scalar integer value or the op has a region.
    ///
    fn infer_result_ranges(&self, cx: &C::Ir<'a>, op: OpId, arg_ranges: &[ConstantIntRanges], set_result_ranges: &mut dyn FnMut(ValueId, ConstantIntRanges));

    /// Infer the bounds on the results of this op given the lattice representation
    /// of the bounds for its arguments. For each result value or block argument
    /// (that isn't a branch argument, since the dataflow analysis handles
    /// those case), the method should call `setValueRange` with that `Value`
    /// as an argument. When implemented, `setValueRange` should be called on
    /// all result values for the operation.
    ///
    /// This method allows for more precise implementations when operations
    /// want to reason about inputs which may be undefined during the analysis.
    ///
    fn infer_result_ranges_from_optional(&self, cx: &C::Ir<'a>, op: OpId, arg_ranges: &[IntegerValueRange], set_result_ranges: &mut dyn FnMut(ValueId, IntegerValueRange));
}

impl<C: Context> Interface for dyn InferIntRangeInterface<'static, C> {
    type Dyn<'a> = dyn InferIntRangeInterface<'a, C> + 'a;
}

// ---- interfaces/infer_strided_metadata_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/InferStridedMetadataInterface.td: do not edit.

/// Allows operations to participate in strided metadata analysis by providing
/// methods that allow them to specify bounds on offsets, sizes, and strides
/// of their result(s) given bounds on their input(s) if known.
///
pub trait InferStridedMetadataOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Infer the strided metadata bounds on the results of this op given
    /// the bounds on its operands.
    /// For each result value or block argument of interest, the method should
    /// call `setMetadata` with that `Value` as an argument.
    /// The `operands` parameter contains the strided metadata ranges for all the
    /// operands of the operation in order.
    /// The `getIntRange` callback is provided for obtaining the int-range
    /// analysis result for a given value.
    ///
    fn infer_strided_metadata_ranges(&self, cx: &C::Ir<'a>, op: OpId, operands: &[StridedMetadataRange], get_int_range: &dyn Fn(ValueId) -> IntegerValueRange, set_metadata: &mut dyn FnMut(ValueId, StridedMetadataRange), index_bitwidth: i32);
}

impl<C: Context> Interface for dyn InferStridedMetadataOpInterface<'static, C> {
    type Dyn<'a> = dyn InferStridedMetadataOpInterface<'a, C> + 'a;
}

// ---- interfaces/infer_type_op_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/InferTypeOpInterface.td: do not edit.

/// Interface to infer the return types for an operation that could be used
/// during op construction, verification or type inference.
///
pub trait InferTypeOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Infer the return types that an op would generate.
    ///
    /// ```text
    ///   The method takes an optional location which, if set, will be used to
    ///   report errors on. The operands and attributes correspond to those with
    ///   which an Operation would be created (e.g., as used in Operation::create)
    ///   and the regions of the op. Be aware that this method is supposed to be
    ///   called with valid arguments, e.g., operands are verified, or it may result
    ///   in an undefined behavior.
    ///
    ///   The inferred result types may be less precise than what may be specified
    ///   directly or produced by refinement, but are required to be compatible
    ///   (as defined by the op's compatibility function).
    /// ```
    fn infer_return_types(&self, cx: &C::Ir<'a>, op: OpId, location: Option<Option<Str<'a>>>, operands: &[ValueId], attributes: Attribute<'a>, properties: Attribute<'a>, regions: &[RegionId]) -> Result<Vec<Type<'a>>, Error>;

    /// Refine the return types that an op would generate.
    ///
    /// ```text
    ///   This method computes the return types as `inferReturnTypes` does but
    ///   additionally takes the existing result types as input. The existing
    ///   result types can be checked as part of inference to provide more
    ///   op-specific error messages as well as part of inference to merge
    ///   additional information, attributes, during inference. It is called during
    ///   verification for ops implementing this trait with default behavior
    ///   reporting mismatch with current and inferred types printed.
    ///
    ///   The operands and attributes correspond to those with which an Operation
    ///   would be created (e.g., as used in Operation::create) and the regions of
    ///   the op. The method takes an optional location which, if set, will be used
    ///   to report errors on.
    ///
    ///   The return types may be elided or specific elements be null for elements
    ///   that should just be returned but not verified.
    ///
    ///   This method may be called from within different stages of IR verification,
    ///   implementations should not assume the arguments to represent fully valid
    ///   IR and are responsible for checking inputs for validity to the degree
    ///   necessary to perform the return type inference.
    /// ```
    fn refine_return_types(&self, cx: &C::Ir<'a>, op: OpId, location: Option<Option<Str<'a>>>, operands: &[ValueId], attributes: Attribute<'a>, properties: Attribute<'a>, regions: &[RegionId]) -> Result<Vec<Type<'a>>, Error>;

    /// Returns whether two type ranges are compatible result types.
    fn is_compatible_return_types(&self, cx: &C::Ir<'a>, op: OpId, lhs: &[Type<'a>], rhs: &[Type<'a>]) -> bool;
}

impl<C: Context> Interface for dyn InferTypeOpInterface<'static, C> {
    type Dyn<'a> = dyn InferTypeOpInterface<'a, C> + 'a;
}

/// Interface to infer the components of a ShapedType returned by an operation
/// that could be used during op construction, verification or shape inference.
///
/// The components consists of element type, shape and raw attribute.
///
pub trait InferShapedTypeOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Infer the components of return type of shape containter.
    ///
    /// ```text
    ///   The method takes an optional location which, if set, will be used to
    ///   report errors on. The operands and attributes correspond to those with
    ///   which an Operation would be created (e.g., as used in Operation::create)
    ///   and the regions of the op.
    ///
    ///   Unknown (e.g., unranked) shape and nullptrs for element type and attribute
    ///   may be returned by this function while returning success. E.g., partial
    ///   population of components is not error condition.
    ///
    ///   Because this method can be called from within different stages of IR
    ///   verification, implementations should not assume the arguments to
    ///   represent fully valid IR and are responsible for checking inputs for
    ///   validity to the degree necessary to perform the return type inference.
    /// ```
    fn infer_return_type_components(&self, cx: &C::Ir<'a>, op: OpId, location: Option<Option<Str<'a>>>, operands: &[ValueId], attributes: Attribute<'a>, properties: Attribute<'a>, regions: &[RegionId]) -> Result<Vec<ShapedTypeComponents<'a>>, Error>;

    /// Reify the shape computation for the operation.
    ///
    /// ```text
    ///   Insert operations using the given OpBuilder that computes the
    ///   result shape. This interface is supposed to be workable during dialect
    ///   conversion (e.g. convert from tensor world to buffer world),
    ///   where `getOperand` may be invalid. For example, some ops (e.g.
    ///   dynamic_reshape(input, target_shape)) may depend on their operands
    ///   to calculate the result shape. When the `matchAndRewrite ` method
    ///   of a conversion pattern is called, the operands of the op to convert
    ///   may have been converted into other types, which makes it invalid to
    ///   call the `getOperand` method of such op directly inside the
    ///   conversion pattern.  To solve this problem, this interface follows
    ///   the design of the conversion pattern, that is, accepting passed in
    ///   operands to avoid calling `getOperand` directly inside the interface
    ///   implementation.
    /// ```
    fn reify_return_type_shapes(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, operands: &[ValueId]) -> Result<Vec<ValueId>, Error>;
}

impl<C: Context> Interface for dyn InferShapedTypeOpInterface<'static, C> {
    type Dyn<'a> = dyn InferShapedTypeOpInterface<'a, C> + 'a;
}

/// Interface to compute the shape of the result of an operation when
/// the result is a ranked shape type, i.e. `RankedTensorType` or
/// `MemRefType`.
///
pub trait ReifyRankedShapedTypeOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Reify the shapes of all the result of an operation (typically in terms
    /// of the shape of its operands).
    ///
    /// `reifiedReturnShapes` is populated with one vector per op result. Each
    /// of those vectors contains an OpFoldResult for each dimension of the
    /// shaped type. The given builder may be used to insert ops that compute
    /// result shapes.
    ///
    /// If the shape of a particular result cannot be computed it in terms of
    /// its operands it must be left empty. If any dimension of the result cannot
    /// be computed it must be set to OpFoldResult().
    ///
    fn reify_result_shapes(&self, rw: &mut C::Builder<'_, 'a>, op: OpId) -> Result<Vec<Vec<Ofr>>, Error>;

    /// Reify the shape of a single result of an operation (typically in terms
    /// of the shape of its operands).
    ///
    /// Returns the shape of a single result of the operation as a
    /// `SmallVector<OpFoldResult>`, one per dimension of the shaped type. The
    /// given builder may be used to insert ops that compute result shapes.
    ///
    /// If any dimension of the result cannot be computed it must be set to
    /// OpFoldResult().
    ///
    fn reify_shape_of_result(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, result_index: i32) -> Result<Vec<Ofr>, Error>;

    /// Reify the shape of a dimension of a given result of an operation
    /// (typically in terms of the shape of its operands).
    ///
    /// Returns the shape of a specific dimension of a result of the operation as
    /// an OpFoldResult. The given builder may be used to insert ops that compute
    /// the shapes.
    ///
    /// If the dimension of the result cannot be computed the method must return
    /// `failure()`.
    ///
    fn reify_dim_of_result(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, result_index: i32, dim: i32) -> Result<Ofr, Error>;
}

impl<C: Context> Interface for dyn ReifyRankedShapedTypeOpInterface<'static, C> {
    type Dyn<'a> = dyn ReifyRankedShapedTypeOpInterface<'a, C> + 'a;
}

// ---- interfaces/loop_like_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/LoopLikeInterface.td: do not edit.

/// Contains helper functions to query properties and perform transformations
/// of a loop. Operations that implement this interface will be considered by
/// loop-invariant code motion.
///
/// Loop-carried variables can be exposed through this interface. There are
/// 3 components to a loop-carried variable.
/// - The "region iter_arg" is the block argument of the entry block that
///   represents the loop-carried variable in each iteration.
/// - The "init value" is an operand of the loop op that serves as the initial
///   region iter_arg value for the first iteration (if any).
/// - The "yielded" value is the value that is forwarded from one iteration to
///   serve as the region iter_arg of the next iteration.
///
/// If one of the respective interface methods is implemented, so must the other
/// two. The interface verifier ensures that the number of region iter_args,
/// init values and yielded values match. Note: the types are not required to
/// strictly match; if the op also implements `RegionBranchOpInterface`, type
/// compatibility is deferred to that interface's `areTypesCompatible` hook.
///
/// Optionally, "loop results" can be exposed through this interface. These are
/// the values that are returned from the loop op when there are no more
/// iterations. The number and types of the loop results must match with the
/// region iter_args. Note: Loop results are optional because some loops
/// (e.g., `scf.while`) may produce results that do match 1-to-1 with the
/// region iter_args.
///
pub trait LoopLikeOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns true if the given value is defined outside of the loop.
    /// A sensible implementation could be to check whether the value's defining
    /// operation lies outside of the loops body region. If the loop uses
    /// explicit capture of dependencies, an implementation could check whether
    /// the value corresponds to a captured dependency.
    ///
    fn is_defined_outside_of_loop(&self, cx: &C::Ir<'a>, op: OpId, value: ValueId) -> bool;

    /// Returns the regions that make up the body of the loop and should be
    /// inspected for loop-invariant operations.
    ///
    fn get_loop_regions(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<RegionId>;

    /// Moves the given loop-invariant operation out of the loop.
    ///
    fn move_out_of_loop(&self, cx: &C::Ir<'a>, op: OpId, op_: OpId);

    /// Promotes the loop body to its containing block if the loop is known to
    /// have a single iteration. Returns "success" if the promotion was
    /// successful.
    ///
    fn promote_if_single_iteration(&self, rw: &mut C::Builder<'_, 'a>, op: OpId) -> Result<(), Error>;

    /// Return all induction variables, if they exist. If the op has no notion of
    /// induction variable, then return std::nullopt. If it does have
    /// a notion but an instance doesn't have induction variables, then
    /// return empty vector.
    ///
    fn get_loop_induction_vars(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Vec<ValueId>>;

    /// Return all lower bounds, if they exist. If the op has no notion of
    /// lower bounds, then return std::nullopt. If it does have
    /// a notion but an instance doesn't have lower bounds, then
    /// return empty vector.
    ///
    fn get_loop_lower_bounds(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Vec<Ofr>>;

    /// Return all steps, if they exist. If the op has no notion of
    /// steps, then return std::nullopt. If it does have
    /// a notion but an instance doesn't have steps, then
    /// return empty vector.
    ///
    fn get_loop_steps(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Vec<Ofr>>;

    /// Return all upper bounds, if they exist. If the op has no notion of
    /// lower bounds, then return std::nullopt. If it does have
    /// a notion but an instance doesn't have lower bounds, then
    /// return empty vector.
    ///
    fn get_loop_upper_bounds(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Vec<Ofr>>;

    /// Return the mutable "init" operands that are used as initialization
    /// values for the region "iter_args" of this loop.
    ///
    fn get_inits_mutable(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Operand>;

    /// Return the region "iter_args" (block arguments) that correspond to the
    /// "init" operands. If the op has multiple regions, return the
    /// corresponding block arguments of the entry region.
    ///
    fn get_region_iter_args(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<ValueId>;

    /// Return the mutable operand range of values that are yielded to the next
    /// iteration by the loop terminator.
    ///
    /// For loop operations that dont yield a value, this should return
    /// std::nullopt.
    ///
    fn get_yielded_values_mutable(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Vec<Operand>>;

    /// Return the range of results that are return from this loop and
    /// correspond to the "init" operands.
    ///
    /// Note: This interface method is optional. If loop results are not
    /// exposed via this interface, "std::nullopt" should be returned.
    /// Otherwise, the number and types of results must match with the
    /// region iter_args, inits and yielded values that are exposed via this
    /// interface. If loop results are exposed but this loop op has no
    /// loop-carried variables, an empty result range (and not "std::nullopt")
    /// should be returned.
    ///
    fn get_loop_results(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Vec<ValueId>>;

    /// Append the specified additional "init" operands: replace this loop with
    /// a new loop that has the additional init operands. The loop body of
    /// this loop is moved over to the new loop.
    ///
    /// `newInitOperands` specifies the additional "init" operands.
    /// `newYieldValuesFn` is a function that returns the yielded values (which
    /// can be computed based on the additional region iter_args). If
    /// `replaceInitOperandUsesInLoop` is set, all uses of the additional init
    /// operands inside of this loop are replaced with the corresponding, newly
    /// added region iter_args.
    ///
    /// Note: Loops that do not support init/iter_args should return "failure".
    ///
    fn replace_with_additional_yields(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, new_init_operands: &[ValueId], replace_init_operand_uses_in_loop: bool, new_yield_values_fn: &mut dyn FnMut(&mut C::Builder<'_, 'a>, Option<Str<'a>>, &[ValueId]) -> Vec<ValueId>) -> Result<OpId, Error>;

    /// Compute the static trip count if possible.
    ///
    fn get_static_trip_count(&self, cx: &C::Ir<'a>, op: OpId) -> Option<ApInt>;

    /// Check if the given type is supported as a loop induction variable.
    /// By default, only IndexType is supported.
    ///
    fn is_valid_induction_var_type(&self, cx: &C::Ir<'a>, op: OpId, type_: Type<'a>) -> bool;

    /// Update the loop lower bounds. Returns failure if the loop doesn't
    /// support updating bounds or if the number of bounds doesn't match.
    ///
    fn set_loop_lower_bounds(&self, cx: &C::Ir<'a>, op: OpId, bounds: &[Ofr]) -> Result<(), Error>;

    /// Update the loop upper bounds. Returns failure if the loop doesn't
    /// support updating bounds or if the number of bounds doesn't match.
    ///
    fn set_loop_upper_bounds(&self, cx: &C::Ir<'a>, op: OpId, bounds: &[Ofr]) -> Result<(), Error>;

    /// Update the loop steps. Returns failure if the loop doesn't support
    /// updating steps or if the number of steps doesn't match.
    ///
    fn set_loop_steps(&self, cx: &C::Ir<'a>, op: OpId, steps: &[Ofr]) -> Result<(), Error>;
}

impl<C: Context> Interface for dyn LoopLikeOpInterface<'static, C> {
    type Dyn<'a> = dyn LoopLikeOpInterface<'a, C> + 'a;
}

// ---- interfaces/maskable_op_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Dialect/Vector/Interfaces/MaskableOpInterface.td: do not edit.

/// The 'MaskableOpInterface' defines an operation that can be masked using a
/// MaskingOpInterface (e.g., `vector.mask`) and provides information about its
/// masking constraints and semantics.
///
pub trait MaskableOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns true if the operation is masked by a MaskingOpInterface.
    fn is_masked(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns the MaskingOpInterface masking this operation.
    fn get_masking_op(&self, cx: &C::Ir<'a>, op: OpId) -> Option<OpId>;

    /// Returns true if the operation can have a passthru argument when masked.
    fn supports_passthru(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns the mask type expected by this operation. Mostly used for verification purposes. It requires the operation to be vectorized.
    fn get_expected_mask_type(&self, cx: &C::Ir<'a>, op: OpId) -> Type<'a>;
}

impl<C: Context> Interface for dyn MaskableOpInterface<'static, C> {
    type Dyn<'a> = dyn MaskableOpInterface<'a, C> + 'a;
}

// ---- interfaces/masking_op_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Dialect/Vector/Interfaces/MaskingOpInterface.td: do not edit.

/// The 'MaskingOpInterface' defines an vector operation that can apply masking
/// to its own or other vector operations.
///
pub trait MaskingOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the mask value of this masking operation.
    fn get_mask(&self, cx: &C::Ir<'a>, op: OpId) -> Option<ValueId>;

    /// Returns the operation masked by this masking operation.
    fn get_maskable_op(&self, cx: &C::Ir<'a>, op: OpId) -> Option<OpId>;

    /// Returns true if the masking operation has a passthru value.
    fn has_passthru(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns the passthru value of this masking operation.
    fn get_passthru(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;
}

impl<C: Context> Interface for dyn MaskingOpInterface<'static, C> {
    type Dyn<'a> = dyn MaskingOpInterface<'a, C> + 'a;
}

// ---- interfaces/mem_op_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/MemOpInterfaces.td: do not edit.

/// An interface for operations that can consume memory-space cast-like
/// operations.
///
/// This interface can be used to bubble-down memory-space cast operations,
/// see the `bubble-down-memory-space-casts` pass for an example.
///
pub trait MemorySpaceCastConsumerOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Attempt to bubble-down the incoming cast-like operands. On success
    /// returns a `std::optional<SmallVector<Value>>`, otherwise it returns
    /// failure. If the optional is `std::nullopt` then the cast was performed
    /// in place, otherwise the method returns a list of replacement values.
    /// If new results are produced, these must be compatible with the original
    /// operation results.
    ///
    /// If the operation was not modified in place, then the interface
    /// guarantees it is valid to erase the original operation.
    /// If the operation was modified in place, then the interface must
    /// guarantee no operations were created by the method, and that no further
    /// IR modification is necessary.
    ///
    /// Any implementations of this method must not erase/replace the original
    /// operation, instead it is the caller responsibility to erase or replace
    /// the op with the results provided by the method.
    ///
    /// Finally, any implementations of this method have to guarantee that the
    /// IR remains valid at all times.
    ///
    fn bubble_down_casts(&self, rw: &mut C::Builder<'_, 'a>, op: OpId) -> Result<Option<Vec<ValueId>>, Error>;
}

impl<C: Context> Interface for dyn MemorySpaceCastConsumerOpInterface<'static, C> {
    type Dyn<'a> = dyn MemorySpaceCastConsumerOpInterface<'a, C> + 'a;
}

/// An interface for operations that perform memory-space casts. This
/// interface assumes that the cast operation is `pure`.
///
/// These operations expect to have a well-defined ptr-like operand, and
/// a well-defined target ptr-like result.
///
/// This interface also allows to determine whether a cast can be bubbled-down
/// by the `MemorySpaceCastConsumerOpInterface`, allowing control over which
/// casts can be bubbled-down or not.
///
pub trait MemorySpaceCastOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the source ptr-like value.
    ///
    fn get_source_ptr(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Returns the target ptr-like value.
    ///
    fn get_target_ptr(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Returns whether the memory space cast specified by `tgt` and `src`
    /// is supported.
    ///
    fn is_valid_memory_space_cast(&self, cx: &C::Ir<'a>, op: OpId, tgt: Type<'a>, src: Type<'a>) -> bool;

    /// Clones the memory space cast op with the given source and target type.
    ///
    fn clone_memory_space_cast_op(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, tgt: Type<'a>, src: ValueId) -> OpId;

    /// Returns whether the source pointer of the memory-space cast can be used
    /// by the `MemorySpaceCastConsumerOpInterface::bubbleDownCasts` method to
    /// promote the source pointer and bubble down the cast.
    ///
    /// For example, a cast operation might decide that all casts to the generic
    /// memory-space can be promoted.
    ///
    fn is_source_promotable(&self, cx: &C::Ir<'a>, op: OpId) -> bool;
}

impl<C: Context> Interface for dyn MemorySpaceCastOpInterface<'static, C> {
    type Dyn<'a> = dyn MemorySpaceCastOpInterface<'a, C> + 'a;
}

// ---- interfaces/memory_slot_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/MemorySlotInterfaces.td: do not edit.

/// Describes an operation allocating a memory slot that can be promoted into
/// SSA values.
///
pub trait PromotableAllocationOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns a list of memory slots for which promotion should be attempted.
    /// This only considers the local semantics of the allocator, ignoring
    /// whether the slot pointer is properly used or not. This allocator is the
    /// "owner" of the returned slots, meaning no two allocators should return
    /// the same slot. The content of the memory slot must only be reachable
    /// using loads and stores to the provided slot pointer, no aliasing is
    /// allowed.
    ///
    /// Promotion of the slot will lead to the slot pointer no longer being
    /// used, leaving the content of the memory slot unreachable.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn get_promotable_slots(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<MemorySlot<'a>>;

    /// Provides the default Value of this memory slot. The provided Value
    /// will be used as the reaching definition of loads done before any store.
    /// This Value must outlive the promotion and dominate all the uses of this
    /// slot's pointer. The provided builder can be used to create the default
    /// value on the fly.
    ///
    /// The builder is located at the beginning of the block where the slot
    /// pointer is defined.
    ///
    fn get_default_value(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &MemorySlot<'a>) -> ValueId;

    /// Hook triggered for every new block argument added to a block.
    /// This will only be called for slots declared by this operation.
    /// This function is called after removal of blocking uses, meaning
    /// only operations that will be deleted remain users of the slot.
    ///
    /// The builder is located at the beginning of the block on call. All IR
    /// mutations must happen through the builder.
    ///
    fn handle_block_argument(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, argument: ValueId);

    /// Hook triggered once the promotion of a slot is complete. This can
    /// also clean up the created default value if necessary. The default
    /// value may be a null value if no default value was created.
    /// This will only be called for slots declared by this operation.
    ///
    /// Must return a new promotable allocation op if this operation produced
    /// multiple promotable slots, nullopt otherwise.
    ///
    fn handle_promotion_complete(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, default_value: ValueId) -> Option<OpId>;
}

impl<C: Context> Interface for dyn PromotableAllocationOpInterface<'static, C> {
    type Dyn<'a> = dyn PromotableAllocationOpInterface<'a, C> + 'a;
}

/// Describes an operation that can load from memory slots and/or store
/// to memory slots.
///
/// For a memory operation on a slot to be valid, it must strictly operate
/// within the bounds of the slot.
///
/// If the same operation does both loads and stores on the same slot, the
/// load must semantically happen first.
///
pub trait PromotableMemOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Gets whether this operation loads from the specified slot.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn loads_from(&self, cx: &C::Ir<'a>, op: OpId, slot: &MemorySlot<'a>) -> bool;

    /// Gets whether this operation stores to the specified slot.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn stores_to(&self, cx: &C::Ir<'a>, op: OpId, slot: &MemorySlot<'a>) -> bool;

    /// Gets the value stored to the provided memory slot, or returns a null
    /// value if this operation does not store to this slot. An operation
    /// storing a value to a slot must always be able to provide the value it
    /// stores. This method is only called once per slot promotion, and only
    /// on operations that store to the slot according to the `storesTo` method.
    ///
    /// The returned value must dominate the memory operation. This ensures
    /// that new uses inserted by `visitReplacedValues` after the memory
    /// operation are properly dominated.
    ///
    /// The builder is positioned immediately before the memory operation on
    /// call. No IR deletion is allowed in this method. IR mutations must not
    /// introduce new uses of the memory slot. Existing control flow must not
    /// be modified.
    ///
    fn get_stored(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, reaching_def: ValueId, data_layout: &C::DataLayout) -> ValueId;

    /// Checks that this operation can be promoted to no longer use the provided
    /// blocking uses, in the context of promoting `slot`.
    ///
    /// If the removal procedure of the use will require that other uses get
    /// removed, that dependency should be added to the `newBlockingUses`
    /// argument. Dependent uses must only be uses of results of this operation.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn can_uses_be_removed(&self, cx: &C::Ir<'a>, op: OpId, slot: &MemorySlot<'a>, blocking_uses: &[Operand], datalayout: &C::DataLayout) -> (bool, Vec<Operand>);

    /// Transforms IR to ensure that the current operation does not use the
    /// provided memory slot anymore. `reachingDefinition` contains the value
    /// currently stored in the provided memory slot, immediately before the
    /// current operation.
    ///
    /// During the transformation, *no operation should be deleted*.
    /// The operation can only schedule its own deletion by returning the
    /// appropriate `DeletionKind`. The deletion must be legal assuming the
    /// blocking uses passed through the `newBlockingUses` list in
    /// `canUseBeRemoved` have been removed.
    ///
    /// After calling this method, the blocking uses should have disappeared
    /// or this operation should have scheduled its own deletion.
    ///
    /// This method will only be called after ensuring promotion is allowed via
    /// `canUseBeRemoved`. The requested blocking use removal may or may not
    /// have been done at the point of calling this method, but it will be done
    /// eventually.
    ///
    /// The builder is located after the promotable operation on call.
    ///
    fn remove_blocking_uses(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, blocking_uses: &[Operand], reaching_definition: ValueId, data_layout: &C::DataLayout) -> Deletion;
}

impl<C: Context> Interface for dyn PromotableMemOpInterface<'static, C> {
    type Dyn<'a> = dyn PromotableMemOpInterface<'a, C> + 'a;
}

/// Describes an operation that can be transformed or deleted so it no longer
/// uses a provided value (blocking use), in case this would allow the promotion
/// of a memory slot.
///
pub trait PromotableOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Checks that this operation can be promoted to no longer use the provided
    /// blocking uses, in order to allow optimization.
    ///
    /// If the removal procedure of the use will require that other uses get
    /// removed, that dependency should be added to the `newBlockingUses`
    /// argument. Dependent uses must only be uses of results of this operation.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn can_uses_be_removed(&self, cx: &C::Ir<'a>, op: OpId, blocking_uses: &[Operand], datalayout: &C::DataLayout) -> (bool, Vec<Operand>);

    /// Transforms IR to ensure that the current operation does not use the
    /// provided blocking uses anymore. In contrast to
    /// `PromotableMemOpInterface`, operations implementing this interface
    /// must not need access to the reaching definition of the content of the
    /// slot.
    ///
    /// During the transformation, *no operation should be deleted*.
    /// The operation can only schedule its own deletion by returning the
    /// appropriate `DeletionKind`. The deletion must be legal assuming the
    /// blocking uses passed through the `newBlockingUses` list in
    /// `canUseBeRemoved` have been removed.
    ///
    /// After calling this method, the blocking uses should have disappeared
    /// or this operation should have scheduled its own deletion.
    ///
    /// This method will only be called after ensuring promotion is allowed via
    /// `canUseBeRemoved`. The requested blocking use removal may or may not
    /// have been done at the point of calling this method, but it will be done
    /// eventually.
    ///
    /// The builder is located after the promotable operation on call.
    ///
    fn remove_blocking_uses(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, blocking_uses: &[Operand]) -> Deletion;

    /// Indicates whether the promoted operation needs to visit the SSA values
    /// that replace the memory slot.
    ///
    /// If true, `visitReplacedValues` will be called once for this operation
    /// after all reaching definitions have been computed but before any
    /// blocking uses are removed.
    ///
    /// This should only return true if the intended transformation applies
    /// to all replaced values. Replaced values must not be deleted.
    ///
    fn requires_replaced_values(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Transforms the IR using the SSA values replacing the memory slot.
    ///
    /// Called after all reaching definitions for the slot have been computed
    /// but before any blocking uses are removed, provided
    /// `requiresReplacedValues` returns true. `mutatedDefs` contains the
    /// replacing values. Any new uses of a load result created here will be
    /// automatically redirected to its reaching definition when the load is
    /// replaced.
    ///
    /// The builder is positioned after the promotable operation.
    /// No operations may be deleted during this transformation.
    ///
    fn visit_replaced_values(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, mutated_defs: &[(OpId, ValueId)]);
}

impl<C: Context> Interface for dyn PromotableOpInterface<'static, C> {
    type Dyn<'a> = dyn PromotableOpInterface<'a, C> + 'a;
}

/// Describes an operation that creates a transparent alias of a memory slot
/// accessed through one of its operands. Mem2Reg traverses chains of these
/// aliases to project slot values across them. This allows load and store
/// operations on the alias to be promoted as if they were directly accessing
/// the underlying slot.
///
/// Since an alias remains a blocking use of the underlying slot pointer, the
/// operation must also implement either `PromotableOpInterface` or
/// `PromotableMemOpInterface`. This ensures that mem2reg can remove the alias
/// after the slot has been promoted.
///
pub trait PromotableAliaserInterface<'a, C: Context>: OpInterface<'a> {
    /// Populates `newMemorySlots` with the memory slots this operation
    /// exposes by aliasing `parentSlot` (accessed via
    /// `aliasedSlotPointerOperand`). Each new slot's pointer must be a
    /// result of this operation, and its element type may differ from the
    /// parent's. Leave the vector empty if no alias is exposed. An operation
    /// can expose multiple aliases for the same parent slot.
    ///
    /// `parentSlot` is provided so that aliasers using opaque pointers can
    /// derive the new slot's element type from `parentSlot.elemType`.
    ///
    /// Exposing an alias requires implementing the two projection methods
    /// below to bridge values between the parent and new slot element types.
    /// If these projections cannot be performed, `newMemorySlots` must be left
    /// empty.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn get_promotable_slot_aliases(&self, cx: &C::Ir<'a>, op: OpId, aliased_slot_pointer_operand: Operand, parent_slot: &MemorySlot<'a>) -> Vec<MemorySlot<'a>>;

    /// Extracts the value of `aliasSlot` from `slotValue` (the value of
    /// `parentSlot`). Mem2Reg invokes this method when a load on the new slot
    /// requires the parent's value to be materialized with the new slot's
    /// element type.
    ///
    fn project_slot_value_to_alias_value(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, aliased_slot_pointer_operand: Operand, parent_slot: &MemorySlot<'a>, alias_slot: &MemorySlot<'a>, slot_value: ValueId) -> ValueId;

    /// Reconstructs the value of `parentSlot` from `aliasValue` (a store to
    /// `aliasSlot`) and `reachingDef` (the parent slot's value immediately
    /// preceding the store). For full aliases, `reachingDef` can be ignored.
    /// For partial sub-aliases, it allows the result to be constructed by
    /// inserting `aliasValue` into `reachingDef`.
    ///
    fn project_alias_value_to_slot_value(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, aliased_slot_pointer_operand: Operand, parent_slot: &MemorySlot<'a>, alias_slot: &MemorySlot<'a>, alias_value: ValueId, reaching_def: ValueId) -> ValueId;
}

impl<C: Context> Interface for dyn PromotableAliaserInterface<'static, C> {
    type Dyn<'a> = dyn PromotableAliaserInterface<'a, C> + 'a;
}

/// Describes an operation for which memory slots can be promoted to SSA values
/// within the operation's regions.
///
pub trait PromotableRegionOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns true when the provided region of the operation can be analyzed
    /// for promotion. The provided region must be a child of the operation's
    /// region.
    /// The `hasValueStores` flag indicates whether the region contains
    /// store-like operations that write to the memory slot.
    ///
    fn is_region_promotable(&self, cx: &C::Ir<'a>, op: OpId, slot: &MemorySlot<'a>, region: RegionId, has_value_stores: bool) -> bool;

    /// Called before processing the nested regions in the operation.
    ///
    /// Based on the `reachingDef` value representing the value in the memory
    /// slot at the entry into the operation, `setupPromotion` fills in the
    /// `regionsToProcess` with the reaching definition at the entry of
    /// all its promotable regions.
    ///
    /// `setupPromotion` is allowed to mutate
    /// the operation in place, including its nested regions, but cannot
    /// delete existing operations or modify successor-bearing terminators.
    /// Other mutations are not allowed.
    ///
    /// The `hasValueStores` flag indicates whether the regions contain
    /// `store`-like operations that write to the memory slot. This field can be
    /// used to reduce the amount of book-keeping required to track the reaching
    /// definitions.
    ///
    fn setup_promotion(&mut self, slot: &MemorySlot<'a>, reaching_def: ValueId, has_value_stores: bool) -> Vec<(RegionId, ValueId)>;

    /// Called once the reaching definitions have been computed for all the
    /// regions, but before the actual removal of the blocking uses.
    ///
    /// Returns the new reaching definition at the exit of the operation. For
    /// this purpose, mutation of the operation is allowed under the following
    /// constraints:
    /// 1. If a region is deleted, all of its content must have been moved out
    ///    (not copied) to a new empty region that remains valid after the
    ///    deletion.
    /// 2. Mutation must not change control flow within or between existing or
    ///    moved regions. This includes adding, removing or reordering blocks.
    /// 3. Mutation must not modify or add operations that interact with the
    ///    value of the slot.
    ///
    /// As an example, in order to add new results to the region operation, it
    /// is allowed to clone the operation without regions, move (without
    /// copying) the old region content into the new regions, and delete the
    /// original operation.
    ///
    /// The `entryReachingDef` is the reaching definition at the entry of the
    /// region operation.
    ///
    /// The `reachingAtBlockEnd` map contains the reaching definitions after all
    /// the terminators within the regions of the operation. If a block of the
    /// region is not present in the map, it is either dead code or within a
    /// region that does not interact with the value of the slot.
    ///
    /// The `hasValueStores` flag indicates whether the regions contain
    /// `store`-like operations that write to the memory slot. This field can be
    /// used to reduce the amount of book-keeping required to track the reaching
    /// definitions.
    ///
    fn finalize_promotion(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, entry_reaching_def: ValueId, has_value_stores: bool, reaching_at_block_end: &[(BlockId, ValueId)]) -> ValueId;
}

impl<C: Context> Interface for dyn PromotableRegionOpInterface<'static, C> {
    type Dyn<'a> = dyn PromotableRegionOpInterface<'a, C> + 'a;
}

/// Describes operations allocating memory slots of aggregates that can be
/// destructured into multiple smaller allocations.
///
pub trait DestructurableAllocationOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the list of slots for which destructuring should be attempted,
    /// specifying in which way the slot should be destructured into subslots.
    /// The subslots are indexed by attributes. This computes the type of the
    /// pointer for each subslot to be generated. The type of the memory slot
    /// must implement `DestructurableTypeInterface`.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn get_destructurable_slots(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<DestructurableMemorySlot<'a>>;

    /// Destructures this slot into multiple subslots. The newly generated slots
    /// may belong to a different allocator. The original slot must still exist
    /// at the end of this call. Only generates subslots for the indices found in
    /// `usedIndices` since all other subslots are unused.
    ///
    /// The builder is located at the beginning of the block where the slot
    /// pointer is defined.
    ///
    fn destructure(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &DestructurableMemorySlot<'a>, used_indices: &[Attribute<'a>]) -> (Vec<(Attribute<'a>, MemorySlot<'a>)>, Vec<OpId>);

    /// Hook triggered once the destructuring of a slot is complete, meaning the
    /// original slot is no longer being referred to and could be deleted.
    /// This will only be called for slots declared by this operation.
    ///
    /// Must return a new destructurable allocation op if this hook creates
    /// a new destructurable op, nullopt otherwise.
    ///
    fn handle_destructuring_complete(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &DestructurableMemorySlot<'a>) -> Option<OpId>;
}

impl<C: Context> Interface for dyn DestructurableAllocationOpInterface<'static, C> {
    type Dyn<'a> = dyn DestructurableAllocationOpInterface<'a, C> + 'a;
}

/// Describes operations using memory slots in a safe manner.
///
pub trait SafeMemorySlotAccessOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns whether all accesses in this operation to the provided slot are
    /// done in a safe manner. To be safe, the access must only access the slot
    /// inside the bounds that its type implies.
    ///
    /// If the safety of the accesses depends on the safety of the accesses to
    /// further memory slots, the result of this method will be conditioned to
    /// the safety of the accesses to the slots added by this method to
    /// `mustBeSafelyUsed`.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn ensure_only_safe_accesses(&self, cx: &C::Ir<'a>, op: OpId, slot: &MemorySlot<'a>, data_layout: &C::DataLayout) -> Result<Vec<MemorySlot<'a>>, Error>;
}

impl<C: Context> Interface for dyn SafeMemorySlotAccessOpInterface<'static, C> {
    type Dyn<'a> = dyn SafeMemorySlotAccessOpInterface<'a, C> + 'a;
}

/// Describes operations that can access a sub-element of a destructurable slot.
///
pub trait DestructurableAccessorOpInterface<'a, C: Context>: OpInterface<'a> {
    /// For a given destructurable memory slot, returns whether this operation can
    /// rewire its uses of the slot to use the slots generated after
    /// destructuring. This may involve creating new operations.
    ///
    /// This method must also register the indices it will access within the
    /// `usedIndices` set. If the accessor generates new slots mapping to
    /// subelements, they must be registered in `mustBeSafelyUsed` to ensure
    /// they are used in a safe manner.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn can_rewire(&self, cx: &C::Ir<'a>, op: OpId, slot: &DestructurableMemorySlot<'a>, data_layout: &C::DataLayout) -> (bool, Vec<Attribute<'a>>, Vec<MemorySlot<'a>>);

    /// Rewires the use of a slot to the generated subslots, without deleting
    /// any operation. Returns whether the accessor should be deleted.
    ///
    /// Deletion of operations is not allowed, only the accessor can be
    /// scheduled for deletion by returning the appropriate value.
    ///
    fn rewire(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, slot: &DestructurableMemorySlot<'a>, data_layout: &C::DataLayout) -> (Deletion, Vec<(Attribute<'a>, MemorySlot<'a>)>);
}

impl<C: Context> Interface for dyn DestructurableAccessorOpInterface<'static, C> {
    type Dyn<'a> = dyn DestructurableAccessorOpInterface<'a, C> + 'a;
}

// ---- interfaces/op_asm_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/IR/OpAsmInterface.td: do not edit.

/// This interface provides hooks to interact with the AsmPrinter and AsmParser
/// classes.
///
pub trait OpAsmOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Get a special name to use when printing the results of this operation.
    /// The given callback is invoked with a specific result value that starts a
    /// result "pack", and the name to give this result pack. To signal that a
    /// result pack should use the default naming scheme, a None can be passed
    /// in instead of the name.
    ///
    /// For example, if you have an operation that has four results and you want
    /// to split these into three distinct groups you could do the following:
    ///
    /// ```c++
    ///   setNameFn(getResult(0), "first_result");
    ///   setNameFn(getResult(1), "middle_results");
    ///   setNameFn(getResult(3), ""); // use the default numbering.
    /// ```
    ///
    /// This would print the operation as follows:
    ///
    /// ```mlir
    ///   %first_result, %middle_results:2, %0 = "my.op" ...
    /// ```
    ///
    fn get_asm_result_names(&self, cx: &C::Ir<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str));

    /// Get a special name to use when printing the block arguments for a region
    /// immediately nested under this operation.
    ///
    fn get_asm_block_argument_names(&self, cx: &C::Ir<'a>, op: OpId, region: RegionId, set_name_fn: &mut dyn FnMut(ValueId, &str));

    /// Get the name to use for a given block inside a region attached to this
    /// operation.
    ///
    /// For example if this operation has multiple blocks:
    ///
    /// ```mlir
    ///   some.op() ({
    ///     ^bb0:
    ///       ...
    ///     ^bb1:
    ///       ...
    ///   })
    /// ```
    ///
    /// the method will be invoked on each of the blocks allowing the op to
    /// print:
    ///
    /// ```mlir
    ///   some.op() ({
    ///     ^custom_foo_name:
    ///       ...
    ///     ^custom_bar_name:
    ///       ...
    ///   })
    /// ```
    ///
    fn get_asm_block_names(&self, cx: &C::Ir<'a>, op: OpId, set_name_fn: &mut dyn FnMut(BlockId, &str));

    /// Return the default dialect used when printing/parsing operations in
    /// regions nested under this operation. This allows for eliding the dialect
    /// prefix from the operation name, for example it would be possible to omit
    /// the `spirv.` prefix from all operations within a SpirV module if this method
    /// returned `spv`. The default implementation returns an empty string which
    /// is ignored.
    ///
    fn get_default_dialect(&self, cx: &C::Ir<'a>, op: OpId) -> String;
}

impl<C: Context> Interface for dyn OpAsmOpInterface<'static, C> {
    type Dyn<'a> = dyn OpAsmOpInterface<'a, C> + 'a;
}

// ---- interfaces/parallel_combining_op_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/ParallelCombiningOpInterface.td: do not edit.

/// An in parallel op is an op with a region.
///
/// This is useful as a terminator to parallel operations that iterate over
/// some set and return tensors while avoiding tight coupling between the
/// iterating op, the combining op and the individual subtensor producing ops.
///
pub trait InParallelOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return `idx`^th result of the parent operation.
    ///
    fn get_parent_result(&self, cx: &C::Ir<'a>, op: OpId, idx: i64) -> ValueId;

    /// Return the contained ops that yield subvalues that this op combines to
    /// yield to its parent.
    ///
    fn get_yielding_ops(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<OpId>;
}

impl<C: Context> Interface for dyn InParallelOpInterface<'static, C> {
    type Dyn<'a> = dyn InParallelOpInterface<'a, C> + 'a;
}

/// A parallel combining op is an operation that models parallel contributions
/// to result tensors within the context of a parent iterating operation.
///
/// This interface is designed for operations that need to coordinate parallel
/// insertions or contributions to tensors that are being constructed across
/// multiple parallel iterations. The destination refers to a tensor value that
/// is assembled by aggregating results from parallel computations; each
/// parallel iteration may contribute a slice, element, or region to the final
/// result. No in-place mutation of tensors is implied.
///
/// One significant use case for this interface is `tensor.parallel_insert_slice`
/// which allows parallel insertion of slices that are aggregated into a
/// destination tensor. With this interface, other operations that express
/// similar parallel contributions can also be defined.
///
/// This op works within an op implementing the `InParallelOpInterface` that
/// specifies how the parallel results are combined.
///
/// Key semantics:
/// - The operation identifies destination tensors to which iterations
///   contribute through the `getUpdatedDestinations` method
/// - Each parallel iteration may produce elements or regions that are
///   incorporated into the destination tensor
/// - The parent iterating operation manages the coordination and ensures
///   proper synchronization of these contributions
///
/// Note: This interface does not verify itself, it is up to the implementing operation
/// to verify the correctness of the op.
///
pub trait ParallelCombiningOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the list of destination values this op contributes to.
    ///
    fn get_updated_destinations(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Operand>;

    /// Returns the iterating parent for this op.
    ///
    fn get_iterating_parent(&self, cx: &C::Ir<'a>, op: OpId) -> Option<OpId>;
}

impl<C: Context> Interface for dyn ParallelCombiningOpInterface<'static, C> {
    type Dyn<'a> = dyn ParallelCombiningOpInterface<'a, C> + 'a;
}

// ---- interfaces/region_kind_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/IR/RegionKindInterface.td: do not edit.

/// Interface for operations to describe the abstract semantics of
/// their regions. Currently, two kinds of regions are
/// supported. RegionKind::Graph represents a graph region without
/// control flow semantics. RegionKind::SSACFG represents an
/// [SSA-style control flow](../LangRef.md/#modeling-control-flow) region
/// with basic blocks, sequential semantics, and reachability.
///
pub trait RegionKindInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the kind of the region with the given index inside this operation.
    ///
    fn get_region_kind(&self, cx: &C::Ir<'a>, op: OpId, index: u32) -> RegionKind;

    /// Return true if the kind of the given region requires the SSA-Dominance property
    fn has_ssa_dominance(&self, cx: &C::Ir<'a>, op: OpId, index: u32) -> bool;
}

impl<C: Context> Interface for dyn RegionKindInterface<'static, C> {
    type Dyn<'a> = dyn RegionKindInterface<'a, C> + 'a;
}

// ---- interfaces/shaped_op_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/ShapedOpInterfaces.td: do not edit.

/// An interface for ops that return the dimension of a shaped value (such as a
/// tensor or a memref).  It provides access to the source shaped value and to
/// the dimension.
///
pub trait ShapedDimOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the shaped value operand. This is the value that the dimension
    /// is taken from.
    ///
    fn get_shaped_value(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Return the dimension operand. This can be a constant or an SSA value.
    ///
    fn get_dimension(&self, cx: &C::Ir<'a>, op: OpId) -> Ofr;
}

impl<C: Context> Interface for dyn ShapedDimOpInterface<'static, C> {
    type Dyn<'a> = dyn ShapedDimOpInterface<'a, C> + 'a;
}

// ---- interfaces/side_effect_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/SideEffectInterfaces.td: do not edit.

/// An interface used to query information about the memory effects applied by
/// an operation.
///
pub trait MemoryEffectOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Collects all of the operation's effects into `effects`.
    ///
    fn get_effects(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<EffectInstance>;
}

impl<C: Context> Interface for dyn MemoryEffectOpInterface<'static, C> {
    type Dyn<'a> = dyn MemoryEffectOpInterface<'a, C> + 'a;
}

/// An interface used to query information about the speculability of an
/// operation.
///
pub trait ConditionallySpeculatable<'a, C: Context>: OpInterface<'a> {
    /// Returns value indicating whether the specific operation in question can
    /// be speculatively executed.  Please see the documentation on the
    /// Speculatability enum to know how to interpret the return value.
    ///
    fn get_speculatability(&self, cx: &C::Ir<'a>, op: OpId) -> Speculatability;
}

impl<C: Context> Interface for dyn ConditionallySpeculatable<'static, C> {
    type Dyn<'a> = dyn ConditionallySpeculatable<'a, C> + 'a;
}

// ---- interfaces/subset_op_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/SubsetOpInterface.td: do not edit.

/// This interface can be implemented by ops that operate on tensor subsets. A
/// "subset" is a part of a tensor. This interface describes the subset that
/// an implementing op operates on. Only the specified subset may be accessed by
/// the op.
///
/// Subset ops come in two flavours and ops that implement the
/// `SubsetOpInterface` must also implement one of the respective interfaces.
/// - Insertion flavor: Ops that insert a source value into a destination
///   tensor at the specified subset. Such ops return an updated destination
///   tensor and usually implement the `DestinationStyleOpInterface`. Insertion
///   ops must implement the `SubsetInsertionOpInterface`.
/// - Extraction flavor: Ops that extract at a subset. Extraction ops must
///   implement the `SubsetExtractionOpInterface`.
///
/// How the subset is specified is up to the implementing op. E.g.:
/// - `tensor.extract_slice/insert_slice` describe the subset as a
///   hyperrectangular slice.
/// - `tensor.gather/scatter` describe the subset as list of indices. (Not
///   implemented yet.)
///
pub trait SubsetOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return "true" if this op and the given candidate subset op operate on
    /// equivalent subsets. Return "false" if the two subsets are disjoint
    /// or cannot be proven to be equivalent.
    ///
    /// This interface method does not have to be implemented if
    /// `getAccessedHyperrectangularSlice` is implemented.
    ///
    fn operates_on_equivalent_subset(&self, cx: &C::Ir<'a>, op: OpId, candidate: OpId, equivalence_fn: &dyn Fn(ValueId, ValueId) -> bool) -> bool;

    /// Return "true" if this op and the given candidate subset op operate on
    /// disjoint subsets. Return "false" if the two subsets are equivalent,
    /// overlapping or cannot be proven to be disjoint.
    ///
    /// This interface method does not have to be implemented if
    /// `getAccessedHyperrectangularSlice` is implemented.
    ///
    fn operates_on_disjoint_subset(&self, cx: &C::Ir<'a>, op: OpId, candidate: OpId, equivalence_fn: &dyn Fn(ValueId, ValueId) -> bool) -> bool;

    /// If this op operates on a hyperrectangular subset, return a
    /// description of the subset in terms of offsets, sizes and strides.
    /// Otherwise, return "failure".
    ///
    /// This interface method is a convenience method for the most common case
    /// of hyperrectangular subset ops. It is optional. If it is implemented,
    /// `operatesOnEquivalentSubset` and `operatesOnDisjointSubset` do not
    /// have to be implemented.
    ///
    fn get_accessed_hyperrectangular_slice(&self, cx: &C::Ir<'a>, op: OpId) -> Result<HyperrectangularSlice, Error>;
}

impl<C: Context> Interface for dyn SubsetOpInterface<'static, C> {
    type Dyn<'a> = dyn SubsetOpInterface<'a, C> + 'a;
}

/// This interface can be implemented by ops that extract a value from
/// a source tensor at a specified subset. The elements in the source tensor
/// that are read by this extraction are called "subset".
///
/// Extraction ops must have a single result value.
///
pub trait SubsetExtractionOpInterface<'a, C: Context>: OpInterface<'a> + SubsetOpInterface<'a, C> {
    /// Return the source tensor operand.
    ///
    fn get_source_operand(&self, cx: &C::Ir<'a>, op: OpId) -> Operand;
}

impl<C: Context> Interface for dyn SubsetExtractionOpInterface<'static, C> {
    type Dyn<'a> = dyn SubsetExtractionOpInterface<'a, C> + 'a;
}

/// This interface can be implemented by ops that insert a source value into
/// a destination tensor at a specified subset. The elements in the destination
/// tensor that are overwritten by this insertion are called "subset". The
/// updated destination tensor is returned.
///
/// This interface provides helper methods for efficient bufferization of
/// subset-based tensor IR. Tensor subsets can bufferize to buffer "views"/
/// "aliases" (in contrast to one or multiple less efficient buffer allocation).
///
/// This interface is queried by One-Shot Bufferize to detect cases where a
/// seeming read-after-write is not actually a conflict because the respective
/// ops are operating on equivalent subsets. More details can be found in the
/// documentation of One-Shot Analysis (see `areNonConflictingSubsets`).
///
pub trait SubsetInsertionOpInterface<'a, C: Context>: OpInterface<'a> + SubsetOpInterface<'a, C> {
    /// Return the source operand. The source operand can have any type.
    ///
    fn get_source_operand(&self, cx: &C::Ir<'a>, op: OpId) -> Operand;

    /// Return the destination operand. The destination operand must be a
    /// tensor.
    ///
    /// This function does not have to be implemented for destination style
    /// ops that have exactly one "init" operand.
    ///
    fn get_destination_operand(&self, cx: &C::Ir<'a>, op: OpId) -> Operand;

    /// Return the updated destination result.
    ///
    /// This function does not have to be implemented for destination style
    /// ops.
    ///
    fn get_updated_destination(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Return "true" if this operation inserts into a subset that is
    /// equivalent to the subset defined by `candidate`.
    ///
    /// Two subsets are "equivalent" and "same" if they can bufferize to the
    /// same buffer views/aliases. If they are "equivalent", the tensor IR
    /// may be expressed in terms of different SSA values (but they could
    /// bufferize to MemRef SSA values that can CSE without breaking
    /// correctness). `equivalenceFn` should return "true" if the two given
    /// values are equivalent.
    ///
    /// Example:
    /// ```text
    /// // The subset of the SubsetInsertionOpInterface op %1 is equivalent to
    /// // the subset defined by %2 (but not "same"):
    /// %0 = arith.select %c, %t, %t : tensor<?xf32>
    /// %1 = tensor.insert_slice %x into %0[0][5][1]
    ///     : tensor<5xf32> into tensor<?xf32>
    /// %2 = tensor.extract_slice %t[0][5][1] : tensor<?xf32> to tensor<5xf32>
    ///
    /// // The subset of the SubsetInsertionOpInterface op %1 is equivalent to
    /// // and "same" as the subset defined by %2.
    /// %1 = tensor.insert_slice %x into %t[0][5][1]
    ///     : tensor<5xf32> into tensor<?xf32>
    /// %2 = tensor.extract_slice %t[0][5][1] : tensor<?xf32> to tensor<5xf32>
    /// ```
    ///
    /// Note: By default, this function calls
    /// `SubsetOpInterface::operatesOnEquivalentSubset`.
    ///
    fn is_equivalent_subset(&self, cx: &C::Ir<'a>, op: OpId, candidate: ValueId, equivalence_fn: &dyn Fn(ValueId, ValueId) -> bool) -> bool;

    /// Return the subset of the destination tensor that this operation
    /// inserts into.
    ///
    /// Example:
    /// ```text
    /// // SubsetOpInterface op:
    /// %0 = tensor.insert_slice %t0 into %t1[%pos][5][1]
    ///     : tensor<5xf32> into tensor<?xf32>
    /// // Subset (built by this function):
    /// %1 = tensor.extract_slice %t1[%pos][5][1]
    ///     : tensor<?xf32> to tensor<5xf32>
    /// ```
    ///
    /// Note: Implementations do not necessarily have to build new IR. They
    /// may return existing SSA values.
    ///
    fn build_subset_extraction(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, loc: Option<Str<'a>>) -> Option<ValueId>;

    /// Return all SSA values that are needed (i.e., must be in scope) at the
    /// insertion of the builder when calling `buildSubsetExtraction`. Users
    /// of `buildSubsetExtraction` can use this helper method to find a
    /// suitable insertion point.
    ///
    /// Example: The SSA values needed to build the subset in the example of
    /// `buildSubsetExtraction` are %t1 and %pos.
    ///
    fn get_values_needed_to_build_subset_extraction(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<ValueId>;
}

impl<C: Context> Interface for dyn SubsetInsertionOpInterface<'static, C> {
    type Dyn<'a> = dyn SubsetInsertionOpInterface<'a, C> + 'a;
}

// ---- interfaces/symbol_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/IR/SymbolInterfaces.td: do not edit.

/// This interface describes an operation that may define a `Symbol`. A `Symbol`
/// operation resides immediately within a region that defines a `SymbolTable`.
/// See [Symbols and SymbolTables](../SymbolsAndSymbolTables.md) for more details
/// and constraints on `Symbol` operations.
///
pub trait SymbolOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the name of this symbol.
    fn get_name_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Str<'a>;

    /// Sets the name of this symbol.
    fn set_name(&mut self, name: Str<'a>);

    /// Gets the visibility of this symbol.
    fn get_visibility(&self, cx: &C::Ir<'a>, op: OpId) -> Visibility;

    /// Returns true if this symbol has nested visibility.
    fn is_nested(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns true if this symbol has private visibility.
    fn is_private(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns true if this symbol has public visibility.
    fn is_public(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Sets the visibility of this symbol.
    fn set_visibility(&mut self, vis: Visibility);

    /// Sets the visibility of this symbol to be nested.
    fn set_nested(&mut self);

    /// Sets the visibility of this symbol to be private.
    fn set_private(&mut self);

    /// Sets the visibility of this symbol to be public.
    fn set_public(&mut self);

    /// Get all of the uses of the current symbol that are nested within the
    /// given operation 'from'.
    /// Note: See mlir::SymbolTable::getSymbolUses for more details.
    ///
    fn get_symbol_uses(&self, cx: &C::Ir<'a>, op: OpId, from: OpId) -> Option<Vec<SymbolUse<'a>>>;

    /// Return if the current symbol is known to have no uses that are nested
    /// within the given operation 'from'.
    /// Note: See mlir::SymbolTable::symbolKnownUseEmpty for more details.
    ///
    fn symbol_known_use_empty(&self, cx: &C::Ir<'a>, op: OpId, from: OpId) -> bool;

    /// Attempt to replace all uses of the current symbol with the provided
    /// symbol 'newSymbol' that are nested within the given operation 'from'.
    /// Note: See mlir::SymbolTable::replaceAllSymbolUses for more details.
    ///
    fn replace_all_symbol_uses(&self, cx: &C::Ir<'a>, op: OpId, new_symbol: Str<'a>, from: OpId) -> Result<(), Error>;

    /// Returns true if this operation optionally defines a symbol based on the
    /// presence of the symbol name.
    ///
    fn is_optional_symbol(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns true if this operation can be discarded if it has no remaining
    /// symbol uses.
    ///
    fn can_discard_on_use_empty(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns true if this operation is a declaration of a symbol (as opposed
    /// to a definition).
    ///
    fn is_declaration(&self, cx: &C::Ir<'a>, op: OpId) -> bool;
}

impl<C: Context> Interface for dyn SymbolOpInterface<'static, C> {
    type Dyn<'a> = dyn SymbolOpInterface<'a, C> + 'a;
}

/// This interface describes an operation that may use a `Symbol`. This
/// interface allows for users of symbols to hook into verification and other
/// symbol related utilities that are either costly or otherwise disallowed
/// within an operation.
///
pub trait SymbolUserOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Verify the symbol uses held by this operation.
    fn verify_symbol_uses(&self, cx: &C::Ir<'a>, op: OpId) -> Result<(), Error>;
}

impl<C: Context> Interface for dyn SymbolUserOpInterface<'static, C> {
    type Dyn<'a> = dyn SymbolUserOpInterface<'a, C> + 'a;
}

// ---- interfaces/tiling_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/TilingInterface.td: do not edit.

/// This interface allows operations to expose information needed to tile them.
///
/// The intent of this interface is to separate the generation of the loop
/// structure (and constructs used for it) from the information needed from
/// the operation to be able to tile them. As a result an implementation of
/// the tiling algorithm (like `scf::tileUsingSCF`) can generate the inter-tile
/// loop structure, and call into the methods of the interface to be able to
/// tile any operation that implements the interface.
///
/// This interface is also meant to help with "tile and fuse", i.e. the process
/// of fusing a producer with a consumer by
///   a) Tiling the consumer
///   b) Based on the tile of the producer used by the tiled consumer,
///      materialize the tiled implementation of a producer to generate that
///      tile (and use it immediately in the consumer)
/// You could also fuse a consumer with a producer by
///   a) Tiling the producer
///   b) Based on the tile produced, materialize the tiled implementation of
///      a consumer that uses this tile.
/// Note that the tile and fuse does not make any calculation on whether it
/// is "profitable to do this", but simply provides a mechansim to implement
/// the transformation when such a fusion is needed by the caller.
///
/// For any operation to be tilable, an operation has to implement the
/// following two methods (see description below)
///   - `getLoopIteratorTypes`
///   - `getIterationDomain`
///   - `getTiledImplementation`
///   - `getResultTilePosition`
///
/// For an operation to be "tiled and fused" with its (already tiled) consumer,
/// an operation has to implement the following additional method (see
/// description below):
///   - `generateResultTileValue`
///   - `getIterationDomainTileFromResultTile`
///
/// For an operation to be "tiled and fused" with its (already tiled) producer,
/// an operation has to implement the following additional methods (see
/// description below):
///   - `getTiledImplementationFromOperandTiles`
///   - `getIterationDomainTileFromOperandTiles`.
///
/// `getTiledImplementation`, `generateResultTileValue`,
/// `getTiledImplementationFromOperandTiles` and
/// `getIterationDomainTileFromOperandTiles` each have a second, overloaded form
/// taking an extra `ArrayRef<InnerTileAlignment>` caller hint (see
/// `InnerTileAlignment` in TilingInterface.h). The hint-bearing overload
/// defaults to forwarding to the hint-less one, so only ops that opt in consult
/// it. Because the two forms share a source name, an implementer that defines
/// only the hint-less overload hides the inherited defaulted one (C++ name
/// hiding) and fails to compile when the interface forwards to it.
///
pub trait TilingInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns a list of iterator types that describe the number of loops.
    ///
    fn get_loop_iterator_types(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<IteratorType>;

    /// Returns a list of ranges that describe the loop bounds and
    /// step for the loops of the operation.
    ///
    fn get_iteration_domain(&self, rw: &mut C::Builder<'_, 'a>, op: OpId) -> Vec<Range>;

    /// Method to generate the tiled implementation of an operation.
    ///
    /// Given a tile of the iteration space (as returned by
    /// `getIterationDomain`), generate in-place the code that represents
    /// the computation corresponding to that tile of the iteration space.
    /// It is the responsibility of the implementation of this method in
    /// the operation to generate the slices of the operands needed for the
    /// tiled implementation.
    /// - `offsets` provides the offset of the tile in the coordinate system
    ///   of the original iteration space, i.e., if an iteration space
    ///   dimension had non-zero offset, it will be included in the offset
    ///   provided here (as opposed to zero-based offset "relative" to the
    ///   iteration space).
    /// - `sizes` provides the size of the tile.
    ///
    /// The returned `TilingResult` must return for each result of the
    /// untiled operation, a `Value` that is the result of the tiled
    /// operation.
    ///
    fn get_tiled_implementation(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, offsets: &[Ofr], sizes: &[Ofr]) -> Result<TilingResult, Error>;

    /// Variant of `getTiledImplementation` that additionally takes a
    /// per-iteration-domain `InnerTileAlignment` hint (see
    /// `InnerTileAlignment`) asserting how each loop tile size relates to a
    /// pack/unpack inner tile. The hint is consulted only by pack/unpack
    /// implementations and may be empty (all `Unknown`). The default
    /// implementation ignores it and forwards to the hint-less overload.
    ///
    fn get_tiled_implementation_with_inner_tile_alignments(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, offsets: &[Ofr], sizes: &[Ofr], inner_tile_alignments: &[InnerTileAlignment]) -> Result<TilingResult, Error>;

    /// Method to return the position of the result tile computed by the
    /// tiled operation.
    ///
    /// For operations that return a value (typically a value of type
    /// `RankedTensorType`), the generated tiled computation has to also
    /// recompute a replacement for the results of the original operation.
    /// The tiled implementation of the operation returns a tile of the
    /// result(s). This methods returns information about what part of the
    /// result tensor is computed by the tiled implementation. The manner in
    /// which these tiles get put together to get the final result is upto
    /// the surrounding loop construct. If an operation has no results, (for
    /// example an operation that operates only on memrefs), then this method
    /// need not be implemented by the operation.
    /// - `resultNumber` is the result number of the original operation
    ///   being processed.
    /// - `offsets` provides the offset of the tile in the coordinate system
    ///   of the original iteration space, i.e., if an iteration space
    ///   dimension had non-zero offset, it will be included in the offset
    ///   provided here (as opposed to zero-based offset "relative" to the
    ///   iteration space).
    /// - `sizes` provides the size of the tile.
    /// - `resultOffsets` is the offsets of the tile of the result generated
    ///   by the tiled implementation (returned by value).
    /// - `resultSizes` is the size of the tile of the result generated
    ///   by the tiled implementation (returned by value).
    ///
    /// Note: It is undefined behaviour if there is overlap between the
    /// tiles of the result generated by the tiled implementation.
    ///
    fn get_result_tile_position(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, result_number: u32, offsets: &[Ofr], sizes: &[Ofr]) -> Result<(Vec<Ofr>, Vec<Ofr>), Error>;

    /// Method to generate the code that produces a tile of the result.
    ///
    /// This method is required to allow operations to be "tiled and fused"
    /// with an (already tiled) consumer. Typically, for two operations with
    /// producer -> consumer relation ship, to compute a tile of the
    /// consumer a `slice` of the producer is needed. This method allows
    /// computing that slice of the producer in-place, thereby "fusing"
    /// the operations at tile-granularity. This method is different from
    /// `getTiledImplementation`, which produces a tiled implementation
    /// for a tile of the iteration space. This method produces a tiled
    /// implementation based on the tile of producer required.
    /// - `resultNumber` is the result of the producer used by the consumer.
    /// - `offsets` is the offset of the slice of the producer result used by
    ///   the tiled implementation of the consumer.
    /// - `sizes` is the size of the slice of the producer result used by the
    ///   consumer.
    /// If fusion of the producer with the consumer is not legal for the
    /// operation/result, this method should return failure.
    ///
    /// Note: This method only deals with the mechanism of implementing the
    /// fusion. In general the fusion might result in recomputation (based on
    /// the way the result is produced by the producer and the access pattern
    /// used in the consumer to access). This is upto the caller to handle
    /// appropriately.
    ///
    fn generate_result_tile_value(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, result_number: u32, offsets: &[Ofr], sizes: &[Ofr]) -> Result<TilingResult, Error>;

    /// Variant of `generateResultTileValue` that additionally takes a
    /// per-iteration-domain `InnerTileAlignment` hint (see
    /// `InnerTileAlignment`). The hint is consulted only by pack/unpack
    /// implementations and may be empty (all `Unknown`). The default
    /// implementation ignores it and forwards to the hint-less overload.
    ///
    fn generate_result_tile_value_with_inner_tile_alignments(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, result_number: u32, offsets: &[Ofr], sizes: &[Ofr], inner_tile_alignments: &[InnerTileAlignment]) -> Result<TilingResult, Error>;

    /// Method to generate the tiled implementation of an operation that uses
    /// the exact tiles of the given operands.
    ///
    /// This method is required to allow operations to be "tiled and fused"
    /// with an (already tiled) producer. Given tiles of the producer, this
    /// method generates the tile of the consumer that uses exactly these
    /// produced tiles. In some sense it is the "reverse" of
    /// `generateResultTileValue`.
    /// - `operandNumbers` is the list of operands whose tiles are "producers".
    /// - `allOffsets` is the offset of the slice of the producer used by the
    ///   tiled implementation of the consumer.
    /// - `allSizes` is the size of the slice of the producer used by the
    ///   consumer.
    /// If it is illegal to fuse with a producer along the given operand tiles for
    /// an operation, the implementation should return a failure.
    ///
    fn get_tiled_implementation_from_operand_tiles(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, operand_numbers: &[u32], all_offsets: &[Vec<Ofr>], all_sizes: &[Vec<Ofr>]) -> Result<TilingResult, Error>;

    /// Variant of `getTiledImplementationFromOperandTiles` that additionally
    /// takes a per-iteration-domain `InnerTileAlignment` hint (see
    /// `InnerTileAlignment`). The hint is consulted only by pack/unpack
    /// implementations and may be empty (all `Unknown`). The default
    /// implementation ignores it and forwards to the hint-less overload.
    ///
    fn get_tiled_implementation_from_operand_tiles_with_inner_tile_alignments(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, operand_numbers: &[u32], all_offsets: &[Vec<Ofr>], all_sizes: &[Vec<Ofr>], inner_tile_alignments: &[InnerTileAlignment]) -> Result<TilingResult, Error>;

    /// Method to return the tile of the iteration domain that uses a given
    /// tile of the operand.
    ///
    /// This method is required to allow operations to be "tiled and fused"
    /// with an (already tiled) producer. Given tiles of operands,
    /// returns the tile of the iteration space that uses these tiles.
    /// - `operandNumbers` is the list of operands whose tiles are "produced"
    ///   by the producer(s).
    /// - `allOffsets` is the offset of the slice of the producers used by
    ///   the tiled implementation of the consumer.
    /// - `allSizes` is the size of the slice of the producers used by the
    ///   consumer.
    /// If it is illegal to fuse with the producer slices for an operation,
    /// or if this mapping cannot be computed, the implementation should
    /// return a failure.
    ///
    /// Note that unlike the "tile consumer and fuse producer" case, the
    /// "tile producer and fuse consumer" requires an additional method to get
    /// the iteration tile space that encompasses all uses of the given operand
    /// tile. The reason for this is, consider
    /// ```mlir
    /// %1 = scf.for...  {
    ///   %2 = <tiled_producer_op>
    ///   %3 = tensor.insert_slice %2 into ...
    ///   scf.yield %3
    /// }
    /// %4 = <consumer_op>)(... %1... )
    /// ... <some_op>(... %4 ...)
    /// ```
    ///
    /// when fused this becomes
    /// ```text
    /// %1 = scf.for...  {
    ///   %2 = <tiled_producer_op>
    ///   %3 = <tiled_consumer_op>(... %2...)
    ///   %4 = tensor.insert_slice %3 into ...
    ///   scf.yield %4
    /// }
    /// ... <some_op>(... %1 ...)
    /// ```
    ///
    /// i.e, when fusing the consumer, the replacement for the result of the
    /// consumer needs to be returned to replace the uses of the consumer.
    /// For the tile+fuse algorithm to do this it needs information about
    /// which tile of the iteration space encompasses all uses of the tile
    /// produced and use that to compute what are the results produced. Note
    /// that this iteration space might be the entire iteration space of the
    /// operation, or multiple operand tiles might map to intersecting
    /// iteration spaces. It is upto the caller to make sure that it is still
    /// fusable with producer in this scenario, or it must return a failure.
    ///
    /// Note that this method is only used as a way to implement the
    /// transformation. It does not provide guarantees on whether such a
    /// transformation is profitable.
    ///
    /// For most cases `getTiledImplementationFromOperandTiles` could be a
    /// implemented using `getIterationDomainTileFromOperandTiles` +
    /// `getTiledImplementation` methods.
    ///
    fn get_iteration_domain_tile_from_operand_tiles(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, operand_numbers: &[u32], all_offsets: &[Vec<Ofr>], all_sizes: &[Vec<Ofr>]) -> Result<(Vec<Ofr>, Vec<Ofr>), Error>;

    /// Variant of `getIterationDomainTileFromOperandTiles` that additionally
    /// takes a per-iteration-domain `InnerTileAlignment` hint (see
    /// `InnerTileAlignment`). The hint is consulted only by pack/unpack
    /// implementations and may be empty (all `Unknown`). The default
    /// implementation ignores it and forwards to the hint-less overload.
    ///
    fn get_iteration_domain_tile_from_operand_tiles_with_inner_tile_alignments(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, operand_numbers: &[u32], all_offsets: &[Vec<Ofr>], all_sizes: &[Vec<Ofr>], inner_tile_alignments: &[InnerTileAlignment]) -> Result<(Vec<Ofr>, Vec<Ofr>), Error>;

    /// Method to return the tile of the iteration domain based
    /// on the given tile of the certain result.
    ///
    /// This method is required to allow operations to be "tiled and fused"
    /// with an (already tiled) consumer. Given a tile of an result,
    /// returns the tile of the iteration space that uses this tile.
    /// - `resultNumber` is the result of the producer used by the consumer.
    /// - `offsets` is the offset of the slice of the producer result used by
    ///   the tiled implementation of the consumer.
    /// - `sizes` is the size of the slice of the producer result used by the
    ///   consumer.
    /// If fusion of the producer with the consumer is not legal for the
    /// result, or if this mapping cannot be computed, the implementation
    /// should return a failure.
    ///
    /// For most cases `generateResultTileValue` could be a implemented using
    /// `getIterationDomainTileFromResultTile` + `getTiledImplementation`
    /// methods.
    ///
    fn get_iteration_domain_tile_from_result_tile(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, result_number: u32, offsets: &[Ofr], sizes: &[Ofr]) -> Result<(Vec<Ofr>, Vec<Ofr>), Error>;

    /// Generates the scalar implementation of the operation.
    ///
    /// Given the list `ivs` that represent points in the iteration space
    /// (as specified by `getIterationDomain()`) returns the scalar operations
    /// that represent the computation at that point in the iteration space.
    /// This method is typically used as the "exit path", i.e. once all
    /// transformations are done, this method can be used to lower to scalar
    /// code that can then be lowered to LLVM or SPIR-V dialects.
    ///
    fn generate_scalar_implementation(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, loc: Option<Str<'a>>, ivs: &[ValueId]) -> Result<(), Error>;

    /// Indicates whether it is possible to fuse this operation with the given
    /// result slice. This method is not allowed to generate any IR.
    ///
    fn is_op_fusable_with_consumer_slice(&self, cx: &C::Ir<'a>, op: OpId, result_number: u32, offsets: &[Ofr], sizes: &[Ofr]) -> bool;

    /// Indicates whether it is possible to fuse this operation with the given
    /// list of operand slices. This method is not allowed to generate any IR.
    ///
    fn is_op_fusable_with_producer_slices(&self, cx: &C::Ir<'a>, op: OpId, operand_numbers: &[u32], all_offsets: &[Vec<Ofr>], all_sizes: &[Vec<Ofr>]) -> bool;
}

impl<C: Context> Interface for dyn TilingInterface<'static, C> {
    type Dyn<'a> = dyn TilingInterface<'a, C> + 'a;
}

/// Interface for allowing operations to expose information needed to
/// tile reductions using partial reduction followed by merge. This
/// extends the `TilingInterface` to allow splitting a reduction
/// dimension into a parallel dimension and reduction dimension.
/// The materialized inter-tile loop could either be the reduction dimension
/// (i.e. `ReductionTilingStrategy::PartialReductionOuterReduction`) or
/// the parallel dimension (i.e
/// `ReductionTilingStrategy::PartialReductionOuterReduction`).
///
pub trait PartialReductionOpInterface<'a, C: Context>: OpInterface<'a> + TilingInterface<'a, C> {
    /// Method to generate a tensor initalized with the identity value of the
    /// reduction operator. The tensor shape is equal to operation result
    /// shape with new dimension for each non zero tile size.
    ///
    fn generate_initial_tensor_for_partial_reduction(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, loc: Option<Str<'a>>, tile_sizes: &[Ofr], reduction_dims: &[u32]) -> Result<Vec<ValueId>, Error>;

    /// Method to generate a tiled version of the operation where the tiled
    /// reduction dimension are converted to parallel dimensions with a size
    /// less or equal to the tile size. This is meant to be used with
    /// `mergeReductions` method which will combine the partial reductions.
    /// The method receives the `offset` and `sizes` for all iteration space
    /// dimensions, as well as the iteration number of the tiled reduction
    /// dimensions (which is the induction variable of the inter-tile loop
    /// for the reduction dimension divided by the step of the loop) in
    /// `splitReductionIvs`.
    ///
    fn tile_to_partial_reduction(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, loc: Option<Str<'a>>, tiling_strategy: ReductionTilingStrategy, init: &[ValueId], offsets: &[Ofr], sizes: &[Ofr], reduction_dims: &[u32], split_reduction_ivs: &[Ofr]) -> Result<TilingResult, Error>;

    /// Method to merge partial reductions for an operation that has been
    /// tiled along the reduction dimensions. This will only apply the
    /// reduction the operation.
    ///
    fn merge_reductions(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, loc: Option<Str<'a>>, partial_reduce: &[ValueId], reduction_dims: &[u32]) -> Result<MergeResult, Error>;

    /// Method to return the position of the partial result tile computed by
    /// the tiled operation. This is same as
    /// TilingInterface:::getResultTilePosition, but determines the result
    /// tile position for partial reduction.
    /// The method receives the `offset` and `sizes` for all iteration space
    /// dimensions, as well as the iteration number of the tiled reduction
    /// dimensions (which is the induction variable of the inter-tile loop
    /// for the reduction dimension divided by the tile size specified) in
    /// `splitReductionIvs`.
    ///
    fn get_partial_result_tile_position(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, result_number: u32, tiling_strategy: ReductionTilingStrategy, offsets: &[Ofr], sizes: &[Ofr], reduction_dims: &[u32], split_reduction_ivs: &[Ofr]) -> Result<(Vec<Ofr>, Vec<Ofr>), Error>;
}

impl<C: Context> Interface for dyn PartialReductionOpInterface<'static, C> {
    type Dyn<'a> = dyn PartialReductionOpInterface<'a, C> + 'a;
}

// ---- interfaces/transform_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Dialect/Transform/Interfaces/TransformInterfaces.td: do not edit.

/// This interface is to be implemented by operations that identify
/// transformations to be performed on other operations. The former are referred
/// to as transform IR operations. The latter are referred to as payload IR
/// operations. Such transform IR operations provide a fine-grain control
/// mechanism over how transformations are applied by using and defining
/// transform IR values, referred to as handles, that correspond to sets of
/// operations in the payload IR. Transformations are applied starting from the
/// operations identified by handles, but may affect other operations as well.
/// Further restrictions may be imposed by flows that rely on transform IR
/// operations to control transformations.
///
pub trait TransformOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Applies the transformation represented by the current operation. This
    /// accepts as arguments the object that must be populated with results of
    /// the current transformation and a transformation state object that can be
    /// used for queries, e.g., to obtain the list of operations on which the
    /// transformation represented by the current op is targeted. Returns a
    /// special status object indicating whether the transformation succeeded
    /// or failed, and, if it failed, whether the failure is recoverable or not.
    ///
    /// IR must be created, modified and deleted with the provided rewriter.
    /// implementations are responsible for setting the insertion point of the
    /// rewriter to the desired location.
    ///
    fn apply(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, transform_results: &mut TransformResults<'a>, state: &mut TransformState<'a>) -> Diagnosed;

    /// Indicates whether the op instance allows its handle operands to be
    /// associated with the same payload operations.
    ///
    fn allows_repeated_handle_operands(&self, cx: &C::Ir<'a>, op: OpId) -> bool;
}

impl<C: Context> Interface for dyn TransformOpInterface<'static, C> {
    type Dyn<'a> = dyn TransformOpInterface<'a, C> + 'a;
}

/// Interface for operations that satisfy normal forms. Such an operation
/// declares a list of normal forms it satisfies and the interface-level
/// verifier ensures this is the case by calling the corresponding checkers from
/// the normal form interfaces.
///
pub trait NormalFormCheckedOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the list of normal forms the operation satisfies.
    fn get_checked_normal_forms(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Attribute<'a>>;
}

impl<C: Context> Interface for dyn NormalFormCheckedOpInterface<'static, C> {
    type Dyn<'a> = dyn NormalFormCheckedOpInterface<'a, C> + 'a;
}

/// This interface is queried by the `TrackingListener` and can be implemented
/// by payload ops to indicate that the lookup should be continue with its
/// operands when looking for payload op replacements.
///
/// Example: Consider the case where a tracked "test.foo" payload op is replaced
/// with a new "test.foo" op, but wrapped in a "tensor.reshape" op. In that
/// case, the mapping of the original "test.foo" op should be updated with the
/// new "test.foo" op. A "tensor.reshape" is a metadata-only op that should be
/// skipped when inspecting the replacement values of the original "test.foo"
/// op. More details can be found at `TrackingListener` documentation.
///
/// Note: Ops that implement `CastOpInterface` do not need to implement this
/// interface. Such ops are skipped by default. This interface should be
/// implemented by cast-like/metadata-only ops that cannot implement
/// `CastOpInterface`.
///
pub trait FindPayloadReplacementOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the operands at which the lookup for replacement payload ops
    /// should continue.
    ///
    fn get_next_operands(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<ValueId>;
}

impl<C: Context> Interface for dyn FindPayloadReplacementOpInterface<'static, C> {
    type Dyn<'a> = dyn FindPayloadReplacementOpInterface<'a, C> + 'a;
}

/// This interface should be implemented by ops that select rewrite patterns of
/// a `transform.apply_patterns` op. It provides a method to populate a rewrite
/// pattern set with patterns.
///
/// Note: Conversion patterns are rewrite patterns in MLIR, but they should not
/// be populated with `PatternDescriptorOpInterface` because they cannot be
/// used in a greedy pattern rewrite.
///
pub trait PatternDescriptorOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Populate rewrite patterns into the given pattern set.
    ///
    fn populate_patterns(&self, cx: &C::Ir<'a>, op: OpId, patterns: &mut C::Patterns);

    /// Populate rewrite patterns into the given pattern set taking into account
    /// the transform state.
    ///
    fn populate_patterns_with_state(&self, cx: &C::Ir<'a>, op: OpId, patterns: &mut C::Patterns, state: &mut TransformState<'a>);
}

impl<C: Context> Interface for dyn PatternDescriptorOpInterface<'static, C> {
    type Dyn<'a> = dyn PatternDescriptorOpInterface<'a, C> + 'a;
}

/// This interface should be implemented by ops that specify a type converter
/// for a dialect conversion, or to populate a type converter with
/// conversions.
///
/// When such ops are intended to be used with "apply_conversion_patterns" or
/// other operations that expect a type converter, a non-default implementation
/// of `getTypeConverter` should be implemented. For use with "cast_and_call"
/// like ops that construct a type converter iteratively, non-default
/// `populateTypeMaterializations` should be implemented.
///
pub trait TypeConverterBuilderOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the type converter to be used with a dialect conversion.
    ///
    fn get_type_converter(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Box<C::TypeConverter<'a>>>;

    /// Return the type of type converter that this `getTypeConverter` returns.
    /// This function is used for op verification.
    ///
    fn get_type_converter_type(&self, cx: &C::Ir<'a>, op: OpId) -> String;

    /// Populate the given type converter with source/target materialization
    /// functions.
    ///
    fn populate_type_materializations(&self, cx: &C::Ir<'a>, op: OpId, converter: &mut C::TypeConverter<'a>);
}

impl<C: Context> Interface for dyn TypeConverterBuilderOpInterface<'static, C> {
    type Dyn<'a> = dyn TypeConverterBuilderOpInterface<'a, C> + 'a;
}

/// This interface should be implemented by ops that select conversion patterns
/// of a `transform.apply_patterns` op. It provides a method to populate a
/// rewrite pattern set with conversion patterns.
///
/// Note: Non-conversion rewrite patterns should not be populated with
/// `ConversionPatternDescriptorOpInterface` because it is not generally safe
/// to use non-conversion rewrite patterns as part of a dialect conversion.
///
pub trait ConversionPatternDescriptorOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Populate conversion patterns into the given pattern set with the
    /// given type converter.
    ///
    fn populate_patterns(&self, cx: &C::Ir<'a>, op: OpId, type_converter: &mut C::TypeConverter<'a>, patterns: &mut C::ConversionPatterns<'a>);

    /// Populate the ConversionTarget using the final TypeConverter. The default
    /// implementation is to do nothing. Overriding this method can be useful
    /// in order to setup the ConversionTarget for structural type conversions.
    /// In such a situation, an op's legality depends on using the TypeConverter
    /// to determine whether the op's operand and result types are legal
    /// (defined as converting to themselves).
    ///
    ///
    fn populate_conversion_target_rules(&self, cx: &C::Ir<'a>, op: OpId, type_converter: &C::TypeConverter<'a>, conversion_target: &mut C::ConversionTarget<'a>);

    /// Return the type converter to be used with this pattern set. If no
    /// type converter is specified, the default type converter of the enclosing
    /// "apply_conversion_patterns" op is used.
    ///
    fn get_type_converter(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Box<C::TypeConverter<'a>>>;

    /// Verify the default type converter that is provided by the enclosing
    /// "apply_conversion_patterns" op.
    ///
    fn verify_type_converter(&self, cx: &C::Ir<'a>, op: OpId, builder: OpId) -> Result<(), Error>;
}

impl<C: Context> Interface for dyn ConversionPatternDescriptorOpInterface<'static, C> {
    type Dyn<'a> = dyn ConversionPatternDescriptorOpInterface<'a, C> + 'a;
}

// ---- interfaces/vector_interfaces.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/VectorInterfaces.td: do not edit.

/// Encodes properties of an operation on vectors that can be unrolled.
///
pub trait VectorUnrollOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the shape ratio of unrolling to the target vector shape
    /// `targetShape`. Return `std::nullopt` if the op cannot be unrolled to the
    /// target vector shape.
    ///
    fn get_shape_for_unroll(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Vec<i64>>;
}

impl<C: Context> Interface for dyn VectorUnrollOpInterface<'static, C> {
    type Dyn<'a> = dyn VectorUnrollOpInterface<'a, C> + 'a;
}

/// Encodes properties of a `vector.transfer_read` or `vector.transfer_write`
/// operation. Vector transfer ops have:
///
/// - A shaped value that the op reads from/writes to: a memref or a tensor.
/// - A vector, either as a result or as an operand.
/// - Indices that describe where the transfer from/to the shaped value starts.
/// - An optional mask.
/// - An optional in_bounds array to indicate transfer dimensions that are
///   guaranteed to be in-bounds.
/// - A permutation map to indicate transposes and broadcasts.
///
/// The "vector rank" is the rank of the vector type. E.g.:
/// ```text
/// // Transfer with shaped value rank 2 and vector (transfer) rank 1.
/// %0 = vector.transfer_read %arg0[%c3, %c3], %f0
///     {permutation_map = affine_map<(d0, d1) -> (d0)>}
///     : memref<?x?xf32>, vector<128xf32>
/// ```
///
/// The "vector transfer rank" is the number of dimensions that participate in
/// the transfer and broadcasts, and matches the number of results in the
/// permutation map. In most cases, the vector rank matches the vector transfer
/// rank; the only exception is when a vector is flattened as part of the
/// transfer (see `getPermutationMap`).
///
pub trait VectorTransferOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the `in_bounds` attribute name.
    ///
    fn get_in_bounds_attr_name(&self, cx: &C::Ir<'a>, op: OpId) -> String;

    /// Return the `permutation_map` attribute name.
    ///
    fn get_permutation_map_attr_name(&self, cx: &C::Ir<'a>, op: OpId) -> String;

    /// Return the optional in_bounds attribute that specifies for each vector
    /// dimension whether it is in-bounds or not. (Broadcast dimensions are
    /// always in-bounds).
    ///
    fn get_in_bounds(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Return the memref or ranked tensor operand that this operation operates
    /// on. In case of a "read" operation, that's the source from which the
    /// operation reads. In case of a "write" operation, that's the destination
    /// into which the operation writes.
    /// TODO: Change name of operand, which is not accurate for xfer_write.
    ///
    fn get_base(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Return the vector that this operation operates on. In case of a "read",
    /// that's the vector OpResult. In case of a "write", that's the vector
    /// operand value that is written by the op.
    ///
    fn get_vector(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Return the type of the vector that this operation operates on.
    ///
    fn get_vector_type(&self, cx: &C::Ir<'a>, op: OpId) -> Type<'a>;

    /// Return the indices that specify the starting offsets into the source
    /// operand. The starting offsets are guaranteed to be in-bounds except
    /// when the transfer operation is masked or the `in_bounds` array doesn't
    /// specify that that dimension is not necessarily in bounds. It is undefinied
    /// behavior if these guarantees are violated.
    ///
    fn get_indices(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<ValueId>;

    /// Return the permutation map that describes the mapping of vector
    /// dimensions to source dimensions, as well as broadcast dimensions.
    ///
    /// The permutation result has one result per vector transfer dimension.
    /// Each result is either a dim expression, indicating the corresponding
    /// dimension in the source operand, or a constant "0" expression,
    /// indicating a broadcast dimension.
    ///
    /// Note: Nested vector dimensions that are flattened by this op are not
    /// accounted for in the permutation map. E.g.:
    /// ```text
    /// // Vector type has rank 4, but permutation map has only 2 results. That
    /// // is because there are only 2 transfer dimensions.
    /// %0 = vector.transfer_read %arg1[%c3, %c3], %vf0
    ///     {permutation_map = affine_map<(d0, d1) -> (d0, d1)>}
    ///     : memref<?x?xvector<4x3xf32>>, vector<1x1x4x3xf32>
    /// ```
    ///
    fn get_permutation_map(&self, cx: &C::Ir<'a>, op: OpId) -> AffineMap;

    /// Return the mask operand if the op has a mask. Otherwise, return an
    /// empty value.
    ///
    fn get_mask(&self, cx: &C::Ir<'a>, op: OpId) -> Option<ValueId>;

    /// Returns whether replacing the base operand with a shaped value of
    /// `newBaseType` and updating the permutation map according to
    /// `newPermutationMap`, where the replacement would adhere to the
    /// conditions specified by `updateStartingPosition`, passes any additional
    /// op-specific constraints.
    ///
    fn may_update_starting_position(&self, cx: &C::Ir<'a>, op: OpId, new_base_type: Type<'a>, new_permutation_map: AffineMap) -> Result<(), Error>;

    /// Updates the base of this transfer operation to `newBase`, the indices into
    /// that base into `newIndices`, and the permutation map to `newPermutationMap`.
    /// The new base, indices, and map must:
    /// - Keep the same element type as the base (this condition could be relaxed
    ///   in the future)
    /// - Preserve the number of transfer dimensions and avoid inserting new
    ///   dimensions unaccounted for in the permutation map - that is, if the transfer operation is
    ///   reading or writing a 4x2 vector to/from an Nx4x2 tensor or memref, it is
    ///   not valid to update that base to an Nx8 one, but updating in an N0xN1x4x2
    ///   base - or even an Nx16x32 one - is acceptable. Similarly, if the transfer
    ///   rank is 2 and the base is MxN, replacing it with a base that is Mx1xN or
    ///   MxKxN is only permitted if the permutation map is updated to skip the new
    ///   dimension. This restriction means that the updater does not need to reshape
    ///   or otherwise adjust the vector type of the transfer or other related attributes
    ///   like the inbounds attribute array.
    /// - Must not shrink the size of a transfer dimension such that an `inbounds`
    ///   annotation becomes incorrect.
    /// - Must pass any op-specific conditions in `mayUpdateStartingPosition`
    ///
    /// The update is performed in-place. Implementations of the interface
    /// should use `RewriterBase::modifyOpInPlace` to ensure proper pattern
    /// rewriter operation.
    ///
    fn update_starting_position(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, new_base: ValueId, new_indices: &[ValueId], new_permutation_map: Attribute<'a>);
}

impl<C: Context> Interface for dyn VectorTransferOpInterface<'static, C> {
    type Dyn<'a> = dyn VectorTransferOpInterface<'a, C> + 'a;
}

// ---- interfaces/view_like_interface.rs ----

// Generated by `mlirformat tblgen --interfaces` from mlir/Interfaces/ViewLikeInterface.td: do not edit.

/// A view-like operation "views" a buffer in a potentially different way. It
/// takes in a (view of) buffer (and potentially some other operands) and returns
/// another view of buffer.
///
pub trait ViewLikeOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the source buffer from which the view is created.
    fn get_view_source(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Returns the buffer which the view created.
    fn get_view_dest(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;
}

impl<C: Context> Interface for dyn ViewLikeOpInterface<'static, C> {
    type Dyn<'a> = dyn ViewLikeOpInterface<'a, C> + 'a;
}

/// Common interface for ops that allow specifying mixed dynamic and static
/// offsets, sizes and strides variadic operands.
/// Ops that implement this interface need to expose the following methods:
///   1. `getArrayAttrMaxRanks` to specify the length of static integer
///       attributes.
///   2. `offsets`, `sizes` and `strides` variadic operands.
///   3. `static_offsets`, resp. `static_sizes` and `static_strides` integer
///       array attributes.
///   4. `getOffsetSizeAndStrideStartOperandIndex` method that specifies the
///      starting index of the OffsetSizeAndStrideOpInterface operands
///
/// The invariants of this interface are:
///   1. `static_offsets`, `static_sizes` and `static_strides` have length
///       exactly `getArrayAttrMaxRanks()`[0] (resp. [1], [2]).
///   2. `offsets`, `sizes` and `strides` have each length at most
///      `getArrayAttrMaxRanks()`[0] (resp. [1], [2]).
///   3. if an entry of `static_offsets` (resp. `static_sizes`,
///      `static_strides`) is equal to a special sentinel value, namely
///      `ShapedType::kDynamic`, then the corresponding entry is a dynamic
///      offset (resp. size, stride).
///   4. a variadic `offset` (resp. `sizes`, `strides`) operand  must be present
///      for each dynamic offset (resp. size, stride).
///   5. `offsets`, `sizes` and `strides` operands are specified in this order
///      at operand index starting at `getOffsetSizeAndStrideStartOperandIndex`.
///   6. `offsets` and `sizes` operands are non-negative.
///
/// This interface is useful to factor out common behavior and provide support
/// for carrying or injecting static behavior through the use of the static
/// attributes.
///
pub trait OffsetSizeAndStrideOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the number of leading operands before the `offsets`, `sizes` and
    /// and `strides` operands.
    ///
    fn get_offset_size_and_stride_start_operand_index(&self, cx: &C::Ir<'a>, op: OpId) -> u32;

    /// Return the expected rank of each of the`static_offsets`, `static_sizes`
    /// and `static_strides` attributes.
    ///
    fn get_array_attr_max_ranks(&self, cx: &C::Ir<'a>, op: OpId) -> [u32; 3];

    /// Return the dynamic offset operands.
    ///
    fn get_offsets(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<ValueId>;

    /// Return the dynamic size operands.
    ///
    fn get_sizes(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<ValueId>;

    /// Return the dynamic stride operands.
    ///
    fn get_strides(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<ValueId>;

    /// Return the static offset attributes.
    ///
    fn get_static_offsets(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<i64>;

    /// Return the static size attributes.
    ///
    fn get_static_sizes(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<i64>;

    /// Return the dynamic stride attributes.
    ///
    fn get_static_strides(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<i64>;

    /// Return a vector of all the static or dynamic offsets of the op.
    ///
    fn get_mixed_offsets(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Ofr>;

    /// Return a vector of all the static or dynamic sizes of the op.
    ///
    fn get_mixed_sizes(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Ofr>;

    /// Return a vector of all the static or dynamic strides of the op.
    ///
    fn get_mixed_strides(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Ofr>;

    /// Return true if the offset `idx` is dynamic.
    fn is_dynamic_offset(&self, cx: &C::Ir<'a>, op: OpId, idx: u32) -> bool;

    /// Return true if the size `idx` is dynamic.
    fn is_dynamic_size(&self, cx: &C::Ir<'a>, op: OpId, idx: u32) -> bool;

    /// Return true if the stride `idx` is dynamic.
    fn is_dynamic_stride(&self, cx: &C::Ir<'a>, op: OpId, idx: u32) -> bool;

    /// Assert the offset `idx` is a static constant and return its value.
    ///
    fn get_static_offset(&self, cx: &C::Ir<'a>, op: OpId, idx: u32) -> i64;

    /// Assert the size `idx` is a static constant and return its value.
    ///
    fn get_static_size(&self, cx: &C::Ir<'a>, op: OpId, idx: u32) -> i64;

    /// Assert the stride `idx` is a static constant and return its value.
    ///
    fn get_static_stride(&self, cx: &C::Ir<'a>, op: OpId, idx: u32) -> i64;

    /// Assert the offset `idx` is dynamic and return the position of the
    /// corresponding operand.
    ///
    fn get_index_of_dynamic_offset(&self, cx: &C::Ir<'a>, op: OpId, idx: u32) -> u32;

    /// Assert the size `idx` is dynamic and return the position of the
    /// corresponding operand.
    ///
    fn get_index_of_dynamic_size(&self, cx: &C::Ir<'a>, op: OpId, idx: u32) -> u32;

    /// Assert the stride `idx` is dynamic and return the position of the
    /// corresponding operand.
    ///
    fn get_index_of_dynamic_stride(&self, cx: &C::Ir<'a>, op: OpId, idx: u32) -> u32;

    /// Assert the offset `idx` is dynamic and return its value.
    ///
    fn get_dynamic_offset(&self, cx: &C::Ir<'a>, op: OpId, idx: u32) -> ValueId;

    /// Assert the size `idx` is dynamic and return its value.
    ///
    fn get_dynamic_size(&self, cx: &C::Ir<'a>, op: OpId, idx: u32) -> ValueId;

    /// Assert the stride `idx` is dynamic and return its value.
    ///
    fn get_dynamic_stride(&self, cx: &C::Ir<'a>, op: OpId, idx: u32) -> ValueId;

    /// Return true if all `other`'s offsets, sizes and strides are the same.
    /// Takes a custom `cmp` comparison function on OpFoldResult to avoid taking
    /// a dialect dependence.
    ///
    fn is_same_as(&self, cx: &C::Ir<'a>, op: OpId, other: OpId, cmp: &dyn Fn(Ofr, Ofr) -> bool) -> bool;

    /// Return true if all strides are guaranteed to be 1.
    fn has_unit_stride(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Return true if all offsets are guaranteed to be 0.
    fn has_zero_offset(&self, cx: &C::Ir<'a>, op: OpId) -> bool;
}

impl<C: Context> Interface for dyn OffsetSizeAndStrideOpInterface<'static, C> {
    type Dyn<'a> = dyn OffsetSizeAndStrideOpInterface<'a, C> + 'a;
}

// ---- verifier/ods.rs ----

/// The signedness an integer constraint takes
#[derive(Debug, Clone, Copy)]
pub enum Sign {
    Signless,
    Signed,
    Unsigned,
    Any,
}

/// The element type of an array or elements constraint
#[derive(Debug, Clone, Copy)]
pub enum OdsElem {
    Int(u32),
    AnyInt(u32),
    Float(u32),
    Index,
}

/// The order of a dense array's values
#[derive(Debug, Clone, Copy)]
pub enum Order {
    Increasing,
    NonDecreasing,
}

/// What a type attribute must hold
#[derive(Debug, Clone, Copy)]
pub enum TypeOf {
    LlvmFunction,
    Function,
}

/// The ODS constraint of an attribute
#[derive(Debug, Clone, Copy)]
pub enum C<'s> {
    Int { width: u32, sign: Sign, min: Option<i64>, cases: Option<&'s [i64]> },
    AnyInt,
    Index,
    Float(u32),
    Bool,
    Str,
    Unit,
    Type(Option<TypeOf>),
    TypeArray,
    FlatSymbolRef,
    SymbolRef,
    DenseArray { elem: OdsElem, order: Option<Order>, min: Option<i64> },
    Elements { elem: OdsElem, shape: Option<&'s [i64]> },
    AnyOf(&'s [C<'s>]),
    Dialect(&'s str),
    DialectCases(&'s str, Pick<'s>),
}

/// The cases of a dialect enum attribute that are admitted
#[derive(Debug, Clone, Copy)]
pub enum Pick<'s> {
    OneOf(&'s [&'s str]),
    NoneOf(&'s [&'s str]),
}

impl Pick<'_> {
    fn admits(self, case: &str) -> bool {
        match self {
            Pick::OneOf(cs) => cs.contains(&case),
            Pick::NoneOf(cs) => !cs.contains(&case),
        }
    }
}

/// The kind of type an operand or result must be
#[derive(Debug, Clone, Copy)]
pub enum K {
    Any,
    Integer,
    Index,
    Float,
    Vector,
    Tensor,
    MemRef,
    Bool,
    BoolLike,
}

impl K {
    pub fn admits(self, t: &Type<'_>) -> bool {
        let shaped = |k: crate::ShapedKind| matches!(t, Type::Shaped(s) if s.kind == k);
        match (self, t) {
            (K::Any, _) => true,
            (_, Type::Extended(e)) if !e.name.contains('.') => true,
            (K::Integer, Type::Integer { .. }) | (K::Index, Type::Index) | (K::Float, Type::Float(_)) => true,
            (K::Vector, _) => shaped(crate::ShapedKind::Vector),
            (K::Tensor, _) => shaped(crate::ShapedKind::Tensor),
            (K::MemRef, _) => shaped(crate::ShapedKind::MemRef),
            (K::Bool, _) => *t == Type::I1,
            (K::BoolLike, Type::Shaped(s)) => s.kind == crate::ShapedKind::Vector && *s.elem == Type::I1 && s.shape.as_deref().is_some_and(|d| matches!(d, [crate::Dim::Static(2 | 3 | 4 | 8 | 16)])),
            (K::BoolLike, _) => *t == Type::I1,
            _ => false,
        }
    }
}

fn value(lit: &str) -> Option<i128> {
    let (neg, digits) = lit.strip_prefix('-').map_or((false, lit), |d| (true, d));
    let v = match digits.strip_prefix("0x") {
        Some(h) => i128::from_str_radix(h, 16).ok()?,
        None => digits.parse().ok()?,
    };
    Some(if neg { -v } else { v })
}

impl OdsElem {
    fn admits(self, t: &Type<'_>) -> bool {
        match (self, t) {
            (OdsElem::Int(w), Type::Integer { signedness: Signedness::Signless, width }) | (OdsElem::AnyInt(w), Type::Integer { width, .. }) => *width == w,
            (OdsElem::Float(w), Type::Float(_)) => t.bit_width() == Some(w),
            (OdsElem::Index, Type::Index) => true,
            _ => false,
        }
    }
}

impl Sign {
    #[inline]
    fn admits(self, s: Signedness) -> bool {
        matches!((self, s), (Sign::Any, _) | (Sign::Signless, Signedness::Signless) | (Sign::Signed, Signedness::Signed) | (Sign::Unsigned, Signedness::Unsigned))
    }
}

impl C<'_> {
    pub fn admits(&self, a: Option<&Attribute<'_>>) -> bool {
        let a = match a {
            None | Some(Attribute::Unit) => return matches!(self, C::Unit | C::AnyOf(_)) && self.admits_unit(),
            Some(a) => a,
        };
        match (self, a) {
            (C::Int { width, sign, min, cases }, Attribute::Int { lit, ty }) => {
                let (s, w) = match ty {
                    None => (Signedness::Signless, 64),
                    Some(Type::Integer { signedness, width }) => (*signedness, *width),
                    Some(_) => return false,
                };
                let Some(v) = value(lit) else { return true };
                let bits = |x: i128| if *width >= 128 { x } else { x & ((1i128 << width) - 1) };
                sign.admits(s) && w == *width && min.is_none_or(|m| v >= i128::from(m)) && cases.is_none_or(|cs| cs.iter().any(|c| bits(i128::from(*c)) == bits(v)))
            }
            (C::Int { width: 1, .. }, Attribute::Bool(_)) | (C::Bool, Attribute::Bool(_)) => true,
            (C::Index, Attribute::Int { ty: Some(Type::Index), .. }) => true,
            (C::AnyInt, Attribute::Int { ty: None | Some(Type::Integer { .. } | Type::Index), .. }) => true,
            (C::Float(w), Attribute::Float { ty, .. }) => ty.as_ref().map_or(Some(64), Type::bit_width) == Some(*w),
            (C::Str, Attribute::Str { ty: None, .. }) => true,
            (C::Type(None), Attribute::Type(_)) => true,
            (C::Type(Some(TypeOf::LlvmFunction)), Attribute::Type(Type::Extended(e))) => e.name == "llvm.func",
            (C::Type(Some(TypeOf::Function)), Attribute::Type(Type::Function(_))) => true,
            (C::TypeArray, Attribute::Array(xs)) => xs.iter().all(|x| matches!(x, Attribute::Type(_))),
            (C::FlatSymbolRef, Attribute::SymbolRef(s)) => s.len() == 1,
            (C::SymbolRef, Attribute::SymbolRef(_)) => true,
            (C::DenseArray { elem, order, min }, Attribute::DenseArray { ty, values }) => {
                let vs: Option<alloc::vec::Vec<i128>> = values.iter().map(|v| value(v)).collect();
                elem.admits(ty)
                    && vs.is_none_or(|vs| {
                        min.is_none_or(|m| vs.iter().all(|v| *v >= i128::from(m)))
                            && match order {
                                Some(Order::Increasing) => vs.windows(2).all(|p| p[0] < p[1]),
                                Some(Order::NonDecreasing) => vs.windows(2).all(|p| p[0] <= p[1]),
                                None => true,
                            }
                    })
            }
            (C::Elements { elem, shape }, Attribute::Builtin { name, ty: Some(t @ Type::Shaped(s)), .. }) if matches!(&**name, "dense" | "dense_resource" | "sparse") => {
                let dims = s.shape.as_ref().map(|d| d.iter().map(|d| if let crate::Dim::Static(n) = d { *n } else { -1 }).collect::<alloc::vec::Vec<i64>>());
                elem.admits(t.element_type()) && shape.is_none_or(|want| dims.as_deref() == Some(want))
            }
            (C::AnyOf(cs), a) => cs.iter().any(|c| c.admits(Some(a))),
            (C::Dialect(name), Attribute::Extended { ext, .. }) => ext.name == *name || !ext.name.contains('.'),
            (C::DialectCases(name, pick), Attribute::Extended { ext, .. }) => {
                !ext.name.contains('.') || (ext.name == *name && ext.body.as_deref().map(|b| b.trim_start_matches('<').trim_end_matches('>').trim()).is_some_and(|c| pick.admits(c)))
            }
            (_, Attribute::Extended { .. }) => true,
            _ => false,
        }
    }

    fn admits_unit(&self) -> bool {
        match self {
            C::Unit => true,
            C::AnyOf(cs) => cs.iter().any(|c| c.admits_unit()),
            _ => false,
        }
    }
}

// ---- mliropt.rs ----



















































#[derive(Clone)]
struct Loaded {
    dialect: Arc<dyn Dialect>,
    ops: Vec<&'static str>,
}

#[derive(Clone, Default)]
pub struct MlirOpt {
    dialects: BTreeMap<&'static str, Loaded>,
    ops: BTreeMap<&'static str, Template>,
    formats: BTreeMap<&'static str, Arc<Format<'static>>>,
    /// The `custom<..>` directives plugins brought, by name
    directives: BTreeMap<String, crate::op::Directive>,
    /// The rules plugins brought for their dialects
    rules: Vec<Arc<dyn crate::ir::DialectRules>>,
}

impl MlirOpt {
    #[inline]
    pub fn dialect(&self, ns: &str) -> Option<&dyn Dialect> {
        self.dialects.get(ns).map(|d| &*d.dialect)
    }

    /// The spec of the op struct registered for `name`: its fields, traits and effects
    #[inline]
    pub fn spec(&self, name: &str) -> Option<&'static crate::OpSpec> {
        self.ops.get(name).map(|t| (t.spec)())
    }

    /// The traits and effects `#[mlir::op]` declares for the op `name`
    #[inline]
    pub fn traits(&self, name: &str) -> Option<crate::Traits> {
        self.spec(name).map(|s| s.traits)
    }

    #[inline]
    pub fn knows_dialect(&self, ns: &str) -> bool {
        self.dialects.contains_key(ns)
    }

    #[inline]
    pub fn knows_dialect_of(&self, op: &str) -> bool {
        op.split_once('.').is_some_and(|(ns, _)| self.knows_dialect(ns))
    }

    #[inline]
    pub fn defaults(&self, op: &str) -> Vec<NamedAttr<'static>> {
        self.template(op).map_or_else(Vec::new, |t| (t.defaults)())
    }

    #[inline]
    pub const fn new() -> Self {
        Self { dialects: BTreeMap::new(), ops: BTreeMap::new(), formats: BTreeMap::new(), directives: BTreeMap::new(), rules: Vec::new() }
    }

    pub fn upstream() -> Self {
        let mut opt = Self::new();
        #[cfg(feature = "dialect.arith")]
        opt.load(arith::ArithDialect);
        #[cfg(feature = "dialect.func")]
        opt.load(func::FuncDialect);
        #[cfg(feature = "dialect.cf")]
        opt.load(cf::CfDialect);
        opt.load(builtin::BuiltinDialect);
        #[cfg(feature = "dialect.math")]
        opt.load(math::MathDialect);
        #[cfg(feature = "dialect.index")]
        opt.load(index::IndexDialect);
        #[cfg(feature = "dialect.ub")]
        opt.load(ub::UbDialect);
        #[cfg(feature = "dialect.complex")]
        opt.load(complex::ComplexDialect);
        #[cfg(feature = "dialect.affine")]
        opt.load(affine::AffineDialect);
        #[cfg(feature = "dialect.async")]
        opt.load(r#async::AsyncDialect);
        #[cfg(feature = "dialect.bufferization")]
        opt.load(bufferization::BufferizationDialect);
        #[cfg(feature = "dialect.emitc")]
        opt.load(emitc::EmitcDialect);
        #[cfg(feature = "dialect.gpu")]
        opt.load(gpu::GpuDialect);
        #[cfg(feature = "dialect.linalg")]
        opt.load(linalg::LinalgDialect);
        #[cfg(feature = "dialect.llvm")]
        opt.load(llvm::LlvmDialect);
        #[cfg(feature = "dialect.llvm")]
        opt.rules(crate::dialects::llvm::Rules);
        #[cfg(feature = "dialect.memref")]
        opt.load(memref::MemrefDialect);
        #[cfg(feature = "dialect.pdl")]
        opt.load(pdl::PdlDialect);
        #[cfg(feature = "dialect.scf")]
        opt.load(scf::ScfDialect);
        #[cfg(feature = "dialect.shape")]
        opt.load(shape::ShapeDialect);
        #[cfg(feature = "dialect.tensor")]
        opt.load(tensor::TensorDialect);
        #[cfg(feature = "dialect.spirv")]
        opt.load(spirv::SpirvDialect);
        #[cfg(feature = "dialect.spirv")]
        opt.rules(crate::dialects::spirv::Rules);
        #[cfg(feature = "dialect.tosa")]
        opt.load(tosa::TosaDialect);
        #[cfg(feature = "dialect.tosa")]
        opt.rules(crate::dialects::tosa::Rules);
        #[cfg(feature = "dialect.vector")]
        opt.load(vector::VectorDialect);
        #[cfg(feature = "dialect.x86")]
        opt.load(x86::X86Dialect);
        #[cfg(feature = "dialect.arm_neon")]
        opt.load(arm_neon::ArmNeonDialect);
        #[cfg(feature = "dialect.arm_sve")]
        opt.load(arm_sve::ArmSveDialect);
        #[cfg(feature = "dialect.arm_sve")]
        opt.rules(crate::dialects::arm_sve::Rules);
        #[cfg(feature = "dialect.arm_sme")]
        opt.load(arm_sme::ArmSmeDialect);
        #[cfg(feature = "dialect.nvgpu")]
        opt.load(nvgpu::NvgpuDialect);
        #[cfg(feature = "dialect.nvvm")]
        opt.load(nvvm::NvvmDialect);
        #[cfg(feature = "dialect.amdgpu")]
        opt.load(amdgpu::AmdgpuDialect);
        #[cfg(feature = "dialect.rocdl")]
        opt.load(rocdl::RocdlDialect);
        #[cfg(feature = "dialect.rocdl")]
        opt.rules(crate::dialects::rocdl::Rules);
        #[cfg(feature = "dialect.xegpu")]
        opt.load(xegpu::XegpuDialect);
        #[cfg(feature = "dialect.xegpu")]
        opt.rules(crate::dialects::xegpu::Rules);
        #[cfg(feature = "dialect.xevm")]
        opt.load(xevm::XevmDialect);
        #[cfg(feature = "dialect.acc")]
        opt.load(acc::AccDialect);
        #[cfg(feature = "dialect.acc")]
        opt.rules(crate::dialects::acc::Rules);
        #[cfg(feature = "dialect.irdl")]
        opt.load(irdl::IrdlDialect);
        #[cfg(feature = "dialect.ml_program")]
        opt.load(ml_program::MlProgramDialect);
        #[cfg(feature = "dialect.mpi")]
        opt.load(mpi::MpiDialect);
        #[cfg(feature = "dialect.omp")]
        opt.load(omp::OmpDialect);
        #[cfg(feature = "dialect.pdl_interp")]
        opt.load(pdl_interp::PdlInterpDialect);
        #[cfg(feature = "dialect.ptr")]
        opt.load(ptr::PtrDialect);
        #[cfg(feature = "dialect.ptr")]
        opt.rules(crate::dialects::ptr::Rules);
        #[cfg(feature = "dialect.quant")]
        opt.load(quant::QuantDialect);
        #[cfg(feature = "dialect.quant")]
        opt.rules(crate::dialects::quant::Rules);
        #[cfg(feature = "dialect.shard")]
        opt.load(shard::ShardDialect);
        #[cfg(feature = "dialect.smt")]
        opt.load(smt::SmtDialect);
        #[cfg(feature = "dialect.sparse_tensor")]
        opt.load(sparse_tensor::SparseTensorDialect);
        #[cfg(feature = "dialect.transform")]
        opt.load(transform::TransformDialect);
        #[cfg(feature = "dialect.vcix")]
        opt.load(vcix::VcixDialect);
        #[cfg(feature = "dialect.wasmssa")]
        opt.load(wasmssa::WasmssaDialect);
        #[cfg(feature = "dialect.llvm")]
        for t in llvm::LlvmHand::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.tosa")]
        for t in tosa::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.affine")]
        for t in affine::hand_templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.transform")]
        for t in transform::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.spirv")]
        for t in spirv::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.wasmssa")]
        for t in wasmssa::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.vector")]
        for t in vector::hand_templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.scf")]
        for t in scf::hand_templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.omp")]
        for t in omp::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.llvm")]
        for t in crate::dialects::llvm::templates() {
            opt.inject(t);
        }
        #[cfg(feature = "dialect.nvvm")]
        for t in crate::dialects::nvvm::templates() {
            opt.inject(t);
        }
        opt
    }

    /// Registers directive `custom<name>` for the formats of the ops loaded (a dialect's own
    /// C++ `parseName` / `printName`); MLIR's own directives cannot be replaced
    pub fn directive(&mut self, name: &str, d: crate::op::Directive) -> &mut Self {
        self.directives.insert(String::from(name), d);
        self
    }

    /// Registers the rules a dialect's types, attributes and ops are verified by
    pub fn rules(&mut self, r: impl crate::ir::DialectRules + 'static) -> &mut Self {
        self.rules.push(Arc::new(r));
        self
    }

    /// The rules a plugin registered for dialect `ns`
    pub fn dialect_rules(&self, ns: &str) -> Option<&dyn crate::ir::DialectRules> {
        self.rules.iter().rev().find(|r| r.namespace() == ns).map(|r| &**r)
    }

    /// Directive `custom<name>`: MLIR's own, or one a plugin registered
    pub fn find_directive(&self, name: &str) -> Option<crate::op::Directive> {
        crate::op::find(name).or_else(|| self.directives.get(name).copied())
    }

    pub fn load(&mut self, dialect: impl Dialect + 'static) -> &mut Self {
        let ns = dialect.namespace();
        self.unregister(ns);
        let templates = dialect.ops();
        let ops = templates.iter().map(|t| t.name).collect();
        for t in templates {
            self.inject(t);
        }
        self.dialects.insert(ns, Loaded { dialect: Arc::new(dialect), ops });
        self
    }

    #[inline]
    pub fn unregister(&mut self, ns: &str) -> bool {
        let Some(loaded) = self.dialects.remove(ns) else { return false };
        self.ops.retain(|name, _| !loaded.ops.contains(name));
        self.formats.retain(|name, _| !loaded.ops.contains(name));
        true
    }

    #[inline]
    pub fn inject(&mut self, t: Template) -> &mut Self {
        match (t.format)() {
            Some(f) => self.formats.insert(t.name, Arc::new(f)),
            None => self.formats.remove(t.name),
        };
        self.ops.insert(t.name, t);
        self
    }

    #[inline]
    pub fn eject(&mut self, name: &str) -> Option<Template> {
        self.formats.remove(name);
        self.ops.remove(name)
    }

    #[inline]
    pub fn format(&self, name: &str) -> Option<&Format<'static>> {
        self.formats.get(name).map(|f| &**f)
    }

    /// `op` as its op struct, or `op` back where no struct of its name takes it
    pub fn build<'a>(&self, op: Operation<'a>) -> Result<Box<dyn Op<'a> + 'a>, Operation<'a>> {
        match self.ops.get(&*op.name) {
            Some(t) => (t.build)(op).map_err(|(_, op)| op),
            None => Err(op),
        }
    }

    #[inline]
    pub fn template(&self, name: &str) -> Option<&Template> {
        self.ops.get(name)
    }

    #[inline]
    pub fn namespaces(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.dialects.keys().copied()
    }

    #[inline]
    pub fn op_names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.ops.keys().copied()
    }

    /// Reads the module `src`; its top-level ops are read as tasks of `x`
    #[inline]
    pub fn parse<'a, X: moremath::Executor + Sync>(&self, src: &'a str, x: &X) -> R<Module<'a>> {
        let segs = core::sync::atomic::AtomicU32::new(1);
        Parser::new(src, self).with_fork(x, &segs).all(Parser::module)
    }

    /// As [`parse`](Self::parse), the locations of `src` naming the file `name`
    #[inline]
    pub fn parse_file<'a, X: moremath::Executor + Sync>(&self, src: &'a str, name: &str, x: &X) -> R<Module<'a>> {
        let segs = core::sync::atomic::AtomicU32::new(1);
        Parser::new(src, self).with_file(name).with_fork(x, &segs).all(Parser::module)
    }

    pub const PARALLEL_BYTES: usize = 1 << 16;

    /// Reads one op, `src`, with the aliases `aliases` in scope
    #[inline]
    pub fn parse_op<'a, X: moremath::Executor + Sync>(&self, aliases: &[(String, String)], src: &'a str, x: &X) -> R<Module<'a>> {
        let segs = core::sync::atomic::AtomicU32::new(1);
        Parser::new(src, self).with_aliases(aliases).with_fork(x, &segs).all(Parser::lone_op)
    }

    /// `item` as text: the ids it holds named by the IR `source` (`None` for an item that holds
    /// its own, a module), the aliases `aliases` in scope, its top-level ops written as tasks of `x`
    #[inline]
    pub fn print<T: Emit + ?Sized, X: moremath::Executor + Sync>(&self, item: &T, source: Option<&(dyn Source + Sync)>, aliases: &[(String, String)], x: &X) -> Result<String, fmt::Error> {
        crate::print::text(self, item, source, aliases, x)
    }
}

impl Template {
    #[inline]
    pub fn of<O: Op<'static> + Parse>() -> Self {
        let s = O::spec();
        Self { name: s.name, custom: s.custom, parse: Self::parse_as::<O>, print: Self::print_as::<O>, defaults: Self::defaults_of::<O>, format: Self::format_of::<O>, schema: Schema::of::<O>, spec: O::spec, build: O::build, result_names: Self::names_of::<O> }
    }

    /// The [`Template::result_names`] of an op that names no result
    #[inline]
    pub fn no_names(_: &Operation<'_>) -> Vec<Option<String>> {
        Vec::new()
    }

    /// The [`Template::result_names`] of `O`: those its spec declares
    #[inline]
    fn names_of<O: Op<'static> + Parse>(op: &Operation<'_>) -> Vec<Option<String>> {
        O::spec().asm.of_results(op)
    }

    #[inline]
    fn format_of<O: Op<'static> + Parse>() -> Option<Format<'static>> {
        (O::spec().custom && !O::spec().format.is_empty()).then(|| Format::of::<O>().ok()).flatten()
    }

    #[inline]
    fn defaults_of<O: Op<'static> + Parse>() -> Vec<NamedAttr<'static>> {
        Schema::of::<O>().defaults()
    }

    #[inline]
    fn parse_as<'a, O: Op<'static> + Parse>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        if O::spec().custom && !O::spec().format.is_empty() {
            let opt = p.opt();
            return match opt.format(O::spec().name) {
                Some(f) => f.parse_op(p),
                None => Format::of::<O>().or_else(|e| p.err(e.0))?.parse_op(p),
            };
        }
        let op = O::parse(p)?;
        Operation::of_owned_op(op).or_else(|e| p.err(e.0))
    }

    fn print_as<O: Op<'static> + Parse>(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        O::spec().custom.then_some(())?;
        match O::spec().format {
            "" => {
                let typed = op.to_op::<O>().ok()?;
                p.attempt(|q| Some(typed.print(q)))
            }
            _ => {
                let opt = p.opt();
                let built;
                let format = match opt.format(O::spec().name) {
                    Some(f) => f,
                    None => {
                        built = Format::of::<O>().ok()?;
                        &built
                    }
                };
                p.attempt(|q| Some(format.print_op(op, q).map_err(|_| fmt::Error)))
            }
        }
    }
}

impl fmt::Debug for Template {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Template({})", self.name)
    }
}

impl fmt::Debug for MlirOpt {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MlirOpt").field("dialects", &self.dialects.keys()).field("ops", &self.ops.keys()).finish()
    }
}

// ---- plugin.rs ----

/// What an outside crate adds to mlirformat.
pub trait Plugin: Send + Sync {
    /// The plugin's name, for diagnostics ("sample").
    fn name(&self) -> &str;

    /// Adds the plugin's dialects (`MlirOpt::load`) to `opt`.
    fn register(&self, opt: &mut MlirOpt);
}

impl MlirOpt {
    /// Adds `plugin`'s dialects.
    pub fn plugin(&mut self, plugin: &dyn Plugin) -> &mut Self {
        plugin.register(self);
        self
    }
}

// ---- syntax.rs ----

crate::mlir::syntax! {
    DynamicIndexList($values, $integers) = "[" zip($integers, $values) "]";
}

// ---- directives.rs ----

/// A `custom<Name>(..)` directive: how it reads the fields its arguments name from the text into
/// the op's [`Slots`], and prints them from its [`View`]. MLIR's own are mlirformat's; a plugin
/// registers those of its dialects with [`crate::MlirOpt::directive`].
#[derive(Clone, Copy)]
pub struct Directive {
    pub parse: for<'a> fn(&Format<'_>, &[Elem<'_>], &mut Slots<'a>, &mut Parser<'a, '_>) -> R<()>,
    pub print: fn(&Format<'_>, &[Elem<'_>], &View<'_, '_>, &mut Printer<'_, '_>) -> Result<(), Error>,
    /// Whether the text at `p` begins the directive, for one anchoring an optional group (a
    /// C++ `parse` of an `OptionalParseResult`); `p`'s position is restored after
    pub ahead: fn(&Format<'_>, &[Elem<'_>], &mut Parser<'_, '_>) -> bool,
}

/// The [`Directive::ahead`] of a directive that anchors no group
pub fn never_ahead(_: &Format<'_>, _: &[Elem<'_>], _: &mut Parser<'_, '_>) -> bool {
    false
}

/// MLIR's own directives by name
const DIRECTIVES: &[(&str, Directive)] = &[
    ("AsyncDependencies", Directive { parse: async_parse, print: async_print, ahead: never_ahead }),
    ("Var", Directive { parse: var_parse, print: var_print, ahead: never_ahead }),
    ("AccVar", Directive { parse: acc_var_parse, print: acc_var_print, ahead: never_ahead }),
    ("VarPtrType", Directive { parse: var_ptr_type_parse, print: var_ptr_type_print, ahead: never_ahead }),
    ("RecipeSym", Directive { parse: recipe_parse, print: recipe_print, ahead: never_ahead }),
    ("DeviceTypeOperandsWithKeywordOnly", Directive { parse: keyword_only_parse, print: keyword_only_print, ahead: never_ahead }),
    ("OperandWithKeywordOnly", Directive { parse: operand_keyword_parse, print: operand_keyword_print, ahead: never_ahead }),
    ("OperandsWithKeywordOnly", Directive { parse: operands_keyword_parse, print: operands_keyword_print, ahead: never_ahead }),
    ("NumGangs", Directive { parse: segments_parse, print: segments_print, ahead: never_ahead }),
    ("DeviceTypeOperandsWithSegment", Directive { parse: segments_parse, print: segments_print, ahead: never_ahead }),
    ("WaitClause", Directive { parse: wait_parse, print: wait_print, ahead: never_ahead }),
    ("DeviceTypeOperands", Directive { parse: device_operands_parse, print: device_operands_print, ahead: never_ahead }),
    ("CombinedConstructsLoop", Directive { parse: combined_parse, print: combined_print, ahead: never_ahead }),
    ("GangClause", Directive { parse: gang_parse, print: gang_print, ahead: never_ahead }),
    ("LoopControl", Directive { parse: loop_control_parse, print: loop_control_print, ahead: never_ahead }),
    ("PackedOrDynamicIndexList", Directive { parse: packed_parse, print: packed_print, ahead: never_ahead }),
    ("InnerTileAlignmentArray", Directive { parse: alignments_parse, print: alignments_print, ahead: never_ahead }),
    ("DynamicIndexList", Directive { parse: index_list_parse, print: index_list_print, ahead: never_ahead }),
    ("AwaitResultType", Directive { parse: await_parse, print: await_print, ahead: never_ahead }),
    ("GlobalMemrefOpTypeAndInitialValue", Directive { parse: global_parse, print: global_print, ahead: never_ahead }),
    ("SemiFunctionType", Directive { parse: semi_parse, print: semi_print, ahead: never_ahead }),
    ("CachePolicy", Directive { parse: cache_parse, print: cache_print, ahead: never_ahead }),
    ("BindName", Directive { parse: bind_parse, print: bind_print, ahead: never_ahead }),
    ("RoutineGangClause", Directive { parse: routine_gang_parse, print: routine_gang_print, ahead: never_ahead }),
    ("DeviceTypeArrayAttr", Directive { parse: dt_array_parse, print: dt_array_print, ahead: never_ahead }),
    ("AllReduceOperation", Directive { parse: optional_case_parse, print: optional_case_print, ahead: never_ahead }),
    ("ClauseAttr", Directive { parse: case_parse, print: case_print, ahead: never_ahead }),
    ("AllocateAndAllocator", Directive { parse: allocate_parse, print: allocate_print, ahead: never_ahead }),
    ("LLVMLinkage", Directive { parse: linkage_parse, print: linkage_print, ahead: never_ahead }),
    ("CreateOperationOpAttributes", Directive { parse: named_values_parse, print: named_values_print, ahead: never_ahead }),
    ("OperationOpAttributes", Directive { parse: named_values_parse, print: named_values_print, ahead: never_ahead }),
    ("CreateOperationOpResults", Directive { parse: create_results_parse, print: create_results_print, ahead: never_ahead }),
    ("RangeType", Directive { parse: range_type_parse, print: range_type_print, ahead: never_ahead }),
    ("DimensionList", Directive { parse: dimension_list_parse, print: dimension_list_print, ahead: never_ahead }),
    ("MNKDimensionList", Directive { parse: mnk_parse, print: mnk_print, ahead: never_ahead }),
    ("LevelRange", Directive { parse: level_range_parse, print: level_range_print, ahead: never_ahead }),
    ("SingleBlockRegion", Directive { parse: single_block_parse, print: single_block_print, ahead: never_ahead }),
    ("IndirectBrOpSucessors", Directive { parse: indirect_br_parse, print: indirect_br_print, ahead: never_ahead }),
    ("GrainsizeClause", Directive { parse: granularity_parse, print: granularity_print, ahead: never_ahead }),
    ("NumTasksClause", Directive { parse: granularity_parse, print: granularity_print, ahead: never_ahead }),
    ("NamedValueList", Directive { parse: irdl_values_parse, print: irdl_values_print, ahead: never_ahead }),
    ("NamedValueListWithVariadicity", Directive { parse: irdl_values_parse, print: irdl_values_print, ahead: never_ahead }),
    ("SequenceOpOperands", Directive { parse: sequence_parse, print: sequence_print, ahead: never_ahead }),
    ("ApplyRegisteredPassOptions", Directive { parse: pass_options_parse, print: pass_options_print, ahead: never_ahead }),
    ("LoopTransformClis", Directive { parse: clis_parse, print: clis_print, ahead: never_ahead }),
    ("SymbolVisibility", Directive { parse: visibility_parse, print: visibility_print, ahead: never_ahead }),
    ("TypedInitialValue", Directive { parse: initial_value_parse, print: initial_value_print, ahead: never_ahead }),
    ("TokenOrdering", Directive { parse: token_ordering_parse, print: token_ordering_print, ahead: never_ahead }),
    ("OffloadingHandler", Directive { parse: offloading_parse, print: offloading_print, ahead: never_ahead }),
    ("VariableOpTypeOrInitialValue", Directive { parse: tosa_variable_parse, print: tosa_variable_print, ahead: never_ahead }),
    ("IteratorHeader", Directive { parse: iterator_header_parse, print: iterator_header_print, ahead: never_ahead }),
    ("EmitCGlobalOpTypeAndInitialValue", Directive { parse: emitc_global_parse, print: emitc_global_print, ahead: never_ahead }),
    ("EmitCFieldOpTypeAndInitialValue", Directive { parse: emitc_global_parse, print: emitc_global_print, ahead: never_ahead }),
    ("DependVarList", Directive { parse: depend_parse, print: depend_print, ahead: never_ahead }),
    ("SwitchOpCases", Directive { parse: switch_cases_parse, print: switch_cases_print, ahead: never_ahead }),
    ("MultitileSizesTypes", Directive { parse: one_to_all_parse, print: one_to_all_print, ahead: never_ahead }),
    ("ContinuousTileSizeTypes", Directive { parse: one_to_all_parse, print: one_to_all_print, ahead: never_ahead }),
    ("OpBundles", Directive { parse: bundles_parse, print: bundles_print, ahead: bundles_ahead }),
    ("ImageOperands", Directive { parse: image_operands_parse, print: image_operands_print, ahead: never_ahead }),
    ("AttributesOp", Directive { parse: irdl_attributes_parse, print: irdl_attributes_print, ahead: never_ahead }),
    ("HeapAllocClause", Directive { parse: heap_alloc_parse, print: heap_alloc_print, ahead: never_ahead }),
    ("AlternativesOpSelectedRegion", Directive { parse: selected_region_parse, print: selected_region_print, ahead: selected_region_ahead }),
    ("SwitchCases", Directive { parse: case_regions_parse, print: case_regions_print, ahead: never_ahead }),
    ("ForeachMatchSymbols", Directive { parse: foreach_match_parse, print: foreach_match_print, ahead: never_ahead }),
    ("TransformMatchDims", Directive { parse: match_dims_parse, print: match_dims_print, ahead: never_ahead }),
];

/// MLIR's own directive `name`
pub(crate) fn find(name: &str) -> Option<Directive> {
    DIRECTIVES.iter().find(|(n, _)| *n == name).map(|(_, d)| *d)
}

/// The name an argument names: `$x`, `type($x)`, `qualified(..)`
fn elem_named<'f>(e: &Elem<'f>) -> Result<&'f str, Error> {
    match e {
        Elem::Var(n) | Elem::QVar(n) | Elem::TypeOf(n, _) => Ok(n),
        e => Err(Error(format!("a directive's argument `{e:?}` names no field"))),
    }
}

fn io(_: core::fmt::Error) -> Error {
    Error("write failed".into())
}

/// The `N` arguments of `custom<name>`, each the field it names
fn fields<'f, const N: usize>(f: &'f Format<'_>, name: &str, args: &[Elem<'_>]) -> Result<[&'f Field; N], Error> {
    let args: &[Elem<'_>; N] = args.try_into().map_err(|_| Error(format!("custom<{name}> takes {N} argument(s)")))?;
    let mut out = [None; N];
    for (o, a) in out.iter_mut().zip(args) {
        *o = Some(match a {
            Elem::TypeOf(n, _) => f.type_var(n)?,
            a => f.field(elem_named(a)?)?,
        });
    }
    Ok(out.map(|o| o.unwrap_or_else(|| unreachable!())))
}

/// The error of a parser at where it is
fn at<T>(p: &Parser<'_, '_>, r: Result<T, Error>) -> R<T> {
    r.or_else(|e| p.err(e.0))
}

/// The type of the values of operand field `f` (the first of them)
fn operand_ty<'v, 'a>(f: &Format<'_>, field: &Field, v: &'v View<'_, 'a>) -> Result<Option<&'v Type<'a>>, Error> {
    let Role::Operand { ty, .. } = field.role else { return Err(Error(format!("`{}` is no operand", field.name))) };
    Ok(v.types(f.type_var(ty)?)?.first())
}

/// What an OpenACC pointer-like type points to: `None` for a type no pointer, the type itself
/// for an opaque pointer
fn pointee<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Type<'a>> {
    match t {
        Type::Shaped(s) if s.kind == crate::ir::ShapedKind::MemRef => Some(&s.elem),
        Type::Extended(e) if e.name == "llvm.ptr" => Some(t),
        Type::Extended(e) if e.name == "acc.private" => match e.params.first() {
            Some(Attribute::Type(t)) => Some(t),
            _ => Some(t),
        },
        _ => None,
    }
}

/// The type `text` reads as
fn ty<'a>(text: &str) -> Result<Type<'a>, Error> {
    Parser::read(text, |q| q.ty()).map(|t| t.owned()).map_err(|e| Error(e.msg))
}

/// Sets the operands of `f` and, where their type is one of its own, the types
fn operands<'a>(f: &Format<'_>, field: &Field, vs: Vec<crate::ValueId>, t: Type<'a>, r: &mut Slots<'a>) {
    let n = vs.len();
    r.set_values(field, vs);
    if let Role::Operand { ty, .. } = field.role
        && let Ok(tf) = f.field(ty)
        && tf.variadic
    {
        r.bind(tf.name, alloc::vec![t; n]);
    }
}

/// `async [%a, %b]` (`GPUDialect.cpp`): `async` where the op has its async token, the token
/// dependencies in square brackets where it has some
fn async_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [tok, deps] = args else { return p.err("custom<AsyncDependencies> takes 2 arguments") };
    let token = ty("!gpu.async.token").or_else(|e| p.err(e.0))?;
    let tok = f.type_var(elem_named(tok).or_else(|e| p.err(e.0))?).copied().or_else(|e| p.err(e.0))?;
    // without `async` no token: none bound, where a token's type is the field's own the result
    // count says it is not there
    if p.eat_kw("async") {
        r.bind(tok.name, alloc::vec![token.clone()]);
    } else if tok.variadic {
        r.bind(tok.name, Vec::new());
    }
    let deps = f.field(elem_named(deps).or_else(|e| p.err(e.0))?).copied().or_else(|e| p.err(e.0))?;
    let vs = if p.eat("[") { p.list("]", Parser::value)? } else { Vec::new() };
    operands(f, &deps, vs, token, r);
    Ok(())
}

fn async_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [tok, deps] = args else { return Err(Error("custom<AsyncDependencies> takes 2 arguments".into())) };
    let has_token = !v.types(f.type_var(elem_named(tok)?)?)?.is_empty();
    let deps = v.values(f.field(elem_named(deps)?)?)?;
    if has_token {
        p.write_str("async").map_err(io)?;
    }
    if !deps.is_empty() {
        if has_token {
            p.write_char(' ').map_err(io)?;
        }
        p.write_char('[').map_err(io)?;
        p.values(deps, ", ").map_err(io)?;
        p.write_char(']').map_err(io)?;
    }
    Ok(())
}

/// `var(%v` or `varPtr(%v` (`OpenACC.cpp`): `varPtr` for a pointer-like value; the `:` and the
/// type with the closing parenthesis are `custom<VarPtrType>`'s
fn var_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [var] = at(p, fields::<1>(f, "Var", args))?;
    if !p.eat_kw("varPtr") {
        p.expect_lit("var")?;
    }
    p.expect("(")?;
    let v = p.value()?;
    r.set_values(var, alloc::vec![v]);
    Ok(())
}

fn var_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [var] = fields::<1>(f, "Var", args)?;
    let ptr = operand_ty(f, var, v)?.is_some_and(|t| pointee(t).is_some());
    p.write_str(if ptr { "varPtr(" } else { "var(" }).map_err(io)?;
    let &[x] = v.values(var)? else { return Err(Error("custom<Var>: one value".into())) };
    p.value(x).map_err(io)
}

/// `accVar(%v : t)` or `accPtr(%v : t)`
fn acc_var_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [var, ty] = at(p, fields::<2>(f, "AccVar", args))?;
    if !p.eat_kw("accPtr") {
        p.expect_lit("accVar")?;
    }
    p.expect("(")?;
    let v = p.value()?;
    p.expect(":")?;
    let t = p.ty()?;
    p.expect(")")?;
    r.set_values(var, alloc::vec![v]);
    r.bind(ty.name, alloc::vec![t]);
    Ok(())
}

fn acc_var_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [var, ty] = fields::<2>(f, "AccVar", args)?;
    let &[x] = v.values(var)? else { return Err(Error("custom<AccVar>: one value".into())) };
    let [t] = v.types(ty)? else { return Err(Error("custom<AccVar>: one type".into())) };
    p.write_str(if pointee(t).is_some() { "accPtr(" } else { "accVar(" }).map_err(io)?;
    p.value(x).map_err(io)?;
    write!(p, " : {t})").map_err(io)
}

/// `t)` and ` varType(t2)` where the variable's type is not what `t` points to
fn var_ptr_type_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ty, var_type] = at(p, fields::<2>(f, "VarPtrType", args))?;
    let t = p.ty()?;
    p.expect(")")?;
    let of = if p.eat_kw("varType") {
        p.expect("(")?;
        let t = p.ty()?;
        p.expect(")")?;
        t
    } else {
        pointee(&t).unwrap_or(&t).clone()
    };
    r.bind(ty.name, alloc::vec![t]);
    r.set(var_type, Attribute::Type(of));
    Ok(())
}

fn var_ptr_type_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ty, var_type] = fields::<2>(f, "VarPtrType", args)?;
    let [t] = v.types(ty)? else { return Err(Error("custom<VarPtrType>: one type".into())) };
    write!(p, "{t})").map_err(io)?;
    match v.prop(var_type)?.as_deref() {
        Some(Attribute::Type(of)) if of == pointee(t).unwrap_or(t) => Ok(()),
        Some(Attribute::Type(of)) => write!(p, " varType({of})").map_err(io),
        _ => Err(Error("custom<VarPtrType>: `varType` is a type".into())),
    }
}

/// A symbol reference as it is
fn recipe_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [recipe] = at(p, fields::<1>(f, "RecipeSym", args))?;
    let a = p.attr()?;
    r.set(recipe, a);
    Ok(())
}

fn recipe_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [recipe] = fields::<1>(f, "RecipeSym", args)?;
    let a = v.prop(recipe)?.ok_or_else(|| Error("custom<RecipeSym>: no recipe".into()))?;
    write!(p, "{a}").map_err(io)
}

/// The `#acc.device_type<none>` of a clause without one
fn device_none<'a>() -> crate::ir::Attribute<'a> {
    Attribute::dialect_with("acc.device_type", "none")
}

fn is_none_device(a: &crate::ir::Attribute<'_>) -> bool {
    a == &device_none()
}

/// Nothing (the keyword alone, for no device type), or `([#dt, ..], %v : t [#dt], ..)`: the
/// device types of the keyword alone in square brackets, then the operands each with its device
/// type where it is not `none`
fn keyword_only_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, devs, only] = at(p, fields::<4>(f, "DeviceTypeOperandsWithKeywordOnly", args))?;
    if !p.eat("(") {
        r.set(only, Attribute::Array(alloc::vec![device_none()]));
        r.set_values(ops, Vec::new());
        r.bind(tys.name, Vec::new());
        return Ok(());
    }
    if p.eat("[") {
        let kw = p.list("]", Parser::attr)?;
        r.set(only, Attribute::Array(kw));
        if !p.eat(",") {
            p.expect(")")?;
            r.set_values(ops, Vec::new());
            r.bind(tys.name, Vec::new());
            return Ok(());
        }
    }
    let mut vs = Vec::new();
    let mut ts = Vec::new();
    let items = p.list(")", |p| {
        let v = p.value()?;
        p.expect(":")?;
        let t = p.ty()?;
        let d = if p.eat("[") {
            let d = p.attr()?;
            p.expect("]")?;
            d
        } else {
            device_none()
        };
        Ok((v, t, d))
    })?;
    let mut ds = Vec::new();
    for (v, t, d) in items {
        vs.push(v);
        ts.push(t);
        ds.push(d);
    }
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(devs, Attribute::Array(ds));
    Ok(())
}

fn keyword_only_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, devs, only] = fields::<4>(f, "DeviceTypeOperandsWithKeywordOnly", args)?;
    let vs = v.values(ops)?;
    let ts = v.types(tys)?;
    let array = |a: Option<alloc::borrow::Cow<'_, crate::ir::Attribute<'_>>>| -> Vec<crate::ir::Attribute<'static>> {
        match a.as_deref() {
            Some(Attribute::Array(xs)) => xs.iter().map(|x| crate::print::IntoStatic::into_static(x.clone())).collect(),
            _ => Vec::new(),
        }
    };
    let (kw, ds) = (array(v.prop(only)?), array(v.prop(devs)?));
    if vs.is_empty() && kw.len() == 1 && is_none_device(&kw[0]) {
        return Ok(());
    }
    p.write_char('(').map_err(io)?;
    if !kw.is_empty() {
        write!(p, "[{}]", crate::print::Sep(&kw, ", ")).map_err(io)?;
        if !ds.is_empty() {
            p.write_str(", ").map_err(io)?;
        }
    }
    if !ds.is_empty() {
        for (i, (x, d)) in vs.iter().zip(&ds).enumerate() {
            if i > 0 {
                p.write_str(", ").map_err(io)?;
            }
            p.value(*x).map_err(io)?;
            write!(p, " : {}", ts.get(i).ok_or_else(|| Error("custom<DeviceTypeOperandsWithKeywordOnly>: a type for each operand".into()))?).map_err(io)?;
            if !is_none_device(d) {
                write!(p, " [{d}]").map_err(io)?;
            }
        }
    }
    p.write_char(')').map_err(io)
}

/// Nothing (the unit set) or `(%v : t)`
fn operand_keyword_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [op, ty, unit] = at(p, fields::<3>(f, "OperandWithKeywordOnly", args))?;
    if !p.eat("(") {
        r.set(unit, Attribute::Unit);
        r.set_values(op, Vec::new());
        r.bind(ty.name, Vec::new());
        return Ok(());
    }
    let v = p.value()?;
    p.expect(":")?;
    let t = p.ty()?;
    p.expect(")")?;
    r.set_values(op, alloc::vec![v]);
    r.bind(ty.name, alloc::vec![t]);
    Ok(())
}

fn operand_keyword_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [op, ty, unit] = fields::<3>(f, "OperandWithKeywordOnly", args)?;
    if v.prop(unit)?.is_some() {
        return Ok(());
    }
    let (&[x], [t]) = (v.values(op)?, v.types(ty)?) else { return Err(Error("custom<OperandWithKeywordOnly>: one operand".into())) };
    p.write_char('(').map_err(io)?;
    p.value(x).map_err(io)?;
    write!(p, " : {t})").map_err(io)
}

/// The elements of an array property, `[]` where it is not set
fn array_prop<'a>(v: &View<'_, 'a>, f: &Field) -> Result<Vec<Attribute<'a>>, Error> {
    Ok(match v.prop(f)?.as_deref() {
        Some(Attribute::Array(xs)) => xs.clone(),
        _ => Vec::new(),
    })
}

/// The integers of a dense array property
fn ints_prop(v: &View<'_, '_>, f: &Field) -> Result<Vec<usize>, Error> {
    match v.prop(f)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|x| x.parse().map_err(|_| Error(format!("`{}`: not a count", f.name)))).collect(),
        _ => Ok(Vec::new()),
    }
}

fn i32s<'a>(ns: &[usize]) -> Attribute<'a> {
    Attribute::DenseArray { ty: Type::int(32), values: ns.iter().map(|n| crate::Str::Owned(format!("{n}"))).collect() }
}

/// ` [#dt]` after an operand or group, nothing for `none`
fn device_suffix<'a>(p: &mut Parser<'a, '_>) -> R<Attribute<'a>> {
    if p.eat("[") {
        let d = p.attr()?;
        p.expect("]")?;
        Ok(d)
    } else {
        Ok(device_none())
    }
}

fn write_device(p: &mut Printer<'_, '_>, d: &Attribute<'_>) -> Result<(), Error> {
    if !is_none_device(d) {
        write!(p, " [{d}]").map_err(io)?;
    }
    Ok(())
}

/// `%v : t` one after another, comma separated, into `vs` and `ts`
fn typed_operands<'a>(p: &mut Parser<'a, '_>, vs: &mut Vec<crate::ValueId>, ts: &mut Vec<Type<'a>>) -> R<()> {
    loop {
        vs.push(p.value()?);
        p.expect(":")?;
        ts.push(p.ty()?);
        if !p.eat(",") {
            return Ok(());
        }
    }
}

fn write_typed(p: &mut Printer<'_, '_>, vs: &[crate::ValueId], ts: &[Type<'_>]) -> Result<(), Error> {
    for (i, x) in vs.iter().enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.value(*x).map_err(io)?;
        write!(p, " : {}", ts.get(i).ok_or_else(|| Error("a type for each operand".into()))?).map_err(io)?;
    }
    Ok(())
}

/// The groups `{%v : t, ..} [#dt], ..` (with `devnum: ` first in a group where `devnum` says):
/// the operands, their types, the device types, the counts of the groups and the devnum flags
#[allow(clippy::type_complexity)]
fn groups<'a>(p: &mut Parser<'a, '_>, devnum: bool) -> R<(Vec<crate::ValueId>, Vec<Type<'a>>, Vec<Attribute<'a>>, Vec<usize>, Vec<Attribute<'a>>)> {
    let (mut vs, mut ts, mut ds, mut segs, mut nums) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    loop {
        p.expect("{")?;
        let before = vs.len();
        if devnum {
            let has = p.eat_kw("devnum");
            if has {
                p.expect(":")?;
            }
            nums.push(Attribute::Bool(has));
        }
        typed_operands(p, &mut vs, &mut ts)?;
        segs.push(vs.len() - before);
        p.expect("}")?;
        ds.push(device_suffix(p)?);
        if !p.eat(",") {
            return Ok((vs, ts, ds, segs, nums));
        }
    }
}

fn write_groups(p: &mut Printer<'_, '_>, vs: &[crate::ValueId], ts: &[Type<'_>], ds: &[Attribute<'_>], segs: &[usize], nums: Option<&[Attribute<'_>]>) -> Result<(), Error> {
    let mut at = 0;
    for (i, d) in ds.iter().enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.write_char('{').map_err(io)?;
        if nums.and_then(|n| n.get(i)) == Some(&Attribute::Bool(true)) {
            p.write_str("devnum: ").map_err(io)?;
        }
        let n = *segs.get(i).ok_or_else(|| Error("a count for each device type".into()))?;
        let end = (at + n).min(vs.len());
        write_typed(p, &vs[at..end], ts.get(at..end).unwrap_or(&[]))?;
        at = end;
        p.write_char('}').map_err(io)?;
        write_device(p, d)?;
    }
    Ok(())
}

/// `{%v : t, ..} [#dt], ..` (`NumGangs`, `DeviceTypeOperandsWithSegment`)
fn segments_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, devs, segs] = at(p, fields::<4>(f, "NumGangs", args))?;
    let (vs, ts, ds, ns, _) = groups(p, false)?;
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(devs, Attribute::Array(ds));
    r.set(segs, i32s(&ns));
    Ok(())
}

fn segments_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, devs, segs] = fields::<4>(f, "NumGangs", args)?;
    write_groups(p, v.values(ops)?, v.types(tys)?, &array_prop(v, devs)?, &ints_prop(v, segs)?, None)
}

/// Nothing (the keyword alone), or `([#dt, ..], {devnum: %v : t, ..} [#dt], ..)`
fn wait_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, devs, segs, nums, only] = at(p, fields::<6>(f, "WaitClause", args))?;
    if !p.eat("(") {
        r.set(only, Attribute::Array(alloc::vec![device_none()]));
        r.set_values(ops, Vec::new());
        r.bind(tys.name, Vec::new());
        return Ok(());
    }
    // the device types of the keyword alone are set, none or some, where there are parentheses
    let kw = if p.eat("[") {
        let kw = p.list("]", Parser::attr)?;
        p.expect(",")?;
        kw
    } else {
        Vec::new()
    };
    r.set(only, Attribute::Array(kw));
    let (vs, ts, ds, ns, dn) = groups(p, true)?;
    p.expect(")")?;
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(devs, Attribute::Array(ds));
    r.set(segs, i32s(&ns));
    r.set(nums, Attribute::Array(dn));
    Ok(())
}

fn wait_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, devs, segs, nums, only] = fields::<6>(f, "WaitClause", args)?;
    let (vs, kw, ds) = (v.values(ops)?, array_prop(v, only)?, array_prop(v, devs)?);
    if vs.is_empty() && kw.len() == 1 && is_none_device(&kw[0]) {
        return Ok(());
    }
    p.write_char('(').map_err(io)?;
    if !kw.is_empty() {
        write!(p, "[{}]", crate::print::Sep(&kw, ", ")).map_err(io)?;
        if !ds.is_empty() {
            p.write_str(", ").map_err(io)?;
        }
    }
    write_groups(p, vs, v.types(tys)?, &ds, &ints_prop(v, segs)?, Some(&array_prop(v, nums)?))?;
    p.write_char(')').map_err(io)
}

/// `%v : t [#dt], ..`
fn device_operands_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, devs] = at(p, fields::<3>(f, "DeviceTypeOperands", args))?;
    let (mut vs, mut ts, mut ds) = (Vec::new(), Vec::new(), Vec::new());
    loop {
        vs.push(p.value()?);
        p.expect(":")?;
        ts.push(p.ty()?);
        ds.push(device_suffix(p)?);
        if !p.eat(",") {
            break;
        }
    }
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(devs, Attribute::Array(ds));
    Ok(())
}

fn device_operands_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, devs] = fields::<3>(f, "DeviceTypeOperands", args)?;
    let (vs, ts, ds) = (v.values(ops)?, v.types(tys)?, array_prop(v, devs)?);
    for (i, (x, d)) in vs.iter().zip(&ds).enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.value(*x).map_err(io)?;
        write!(p, " : {}", ts.get(i).ok_or_else(|| Error("a type for each operand".into()))?).map_err(io)?;
        write_device(p, d)?;
    }
    Ok(())
}

/// Nothing (the unit set) or `(%a, %b : t1, t2)`
fn operands_keyword_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, unit] = at(p, fields::<3>(f, "OperandsWithKeywordOnly", args))?;
    if !p.eat("(") {
        r.set(unit, Attribute::Unit);
        r.set_values(ops, Vec::new());
        r.bind(tys.name, Vec::new());
        return Ok(());
    }
    let mut vs = alloc::vec![p.value()?];
    while p.eat(",") {
        vs.push(p.value()?);
    }
    p.expect(":")?;
    let mut ts = alloc::vec![p.ty()?];
    while p.eat(",") {
        ts.push(p.ty()?);
    }
    p.expect(")")?;
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    Ok(())
}

fn operands_keyword_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, unit] = fields::<3>(f, "OperandsWithKeywordOnly", args)?;
    if v.prop(unit)?.is_some() {
        return Ok(());
    }
    p.write_char('(').map_err(io)?;
    p.values(v.values(ops)?, ", ").map_err(io)?;
    write!(p, " : {})", crate::print::Sep(v.types(tys)?, ", ")).map_err(io)
}

/// `kernels`, `parallel` or `serial`: the combined construct
const COMBINED: [(&str, &str); 3] = [("kernels", "kernels_loop"), ("parallel", "parallel_loop"), ("serial", "serial_loop")];

fn combined_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [attr] = at(p, fields::<1>(f, "CombinedConstructsLoop", args))?;
    let Some((_, case)) = COMBINED.iter().find(|(kw, _)| p.eat_kw(kw)) else { return p.err("expected compute construct name") };
    r.set(attr, Attribute::dialect_with("acc.combined_constructs", case));
    Ok(())
}

fn combined_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [attr] = fields::<1>(f, "CombinedConstructsLoop", args)?;
    if let Some(a) = v.prop(attr)?
        && let Some((kw, _)) = COMBINED.iter().find(|(_, case)| a.case_of("acc.combined_constructs") == Some(*case))
    {
        p.write_str(kw).map_err(io)?;
    }
    Ok(())
}

/// The gang argument kinds: the keyword and the case of `#acc.gang_arg_type`
const GANG_ARGS: [(&str, &str); 3] = [("num", "Num"), ("dim", "Dim"), ("static", "Static")];

/// Nothing (the keyword alone), or `([#dt, ..], {num=%v : t, dim=..} [#dt], ..)`
fn gang_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, kinds, devs, segs, only] = at(p, fields::<6>(f, "GangClause", args))?;
    if !p.eat("(") {
        r.set(only, Attribute::Array(alloc::vec![device_none()]));
        r.set_values(ops, Vec::new());
        r.bind(tys.name, Vec::new());
        return Ok(());
    }
    let mut kw = Vec::new();
    let mut groups = true;
    if p.eat("[") {
        kw = p.list("]", Parser::attr)?;
        groups = p.eat(",");
    }
    let (mut vs, mut ts, mut ks, mut ds, mut ns) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    while groups {
        p.expect("{")?;
        let before = vs.len();
        loop {
            let Some((_, case)) = GANG_ARGS.iter().find(|(k, _)| p.eat_kw(k)) else { return p.err("expect at least one of num, dim or static values") };
            p.expect("=")?;
            vs.push(p.value()?);
            p.expect(":")?;
            ts.push(p.ty()?);
            ks.push(Attribute::dialect_with("acc.gang_arg_type", case));
            if !p.eat(",") {
                break;
            }
        }
        p.expect("}")?;
        ds.push(device_suffix(p)?);
        ns.push(vs.len() - before);
        groups = p.eat(",");
    }
    p.expect(")")?;
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(kinds, Attribute::Array(ks));
    r.set(devs, Attribute::Array(ds));
    r.set(segs, i32s(&ns));
    r.set(only, Attribute::Array(kw));
    Ok(())
}

fn gang_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, kinds, devs, segs, only] = fields::<6>(f, "GangClause", args)?;
    let (vs, ts, kw, ds, ks, ns) = (v.values(ops)?, v.types(tys)?, array_prop(v, only)?, array_prop(v, devs)?, array_prop(v, kinds)?, ints_prop(v, segs)?);
    if vs.is_empty() && kw.len() == 1 && is_none_device(&kw[0]) {
        return Ok(());
    }
    p.write_char('(').map_err(io)?;
    if !kw.is_empty() {
        write!(p, "[{}]", crate::print::Sep(&kw, ", ")).map_err(io)?;
        if !ds.is_empty() {
            p.write_str(", ").map_err(io)?;
        }
    }
    let mut at = 0;
    for (i, d) in ds.iter().enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.write_char('{').map_err(io)?;
        for j in 0..*ns.get(i).ok_or_else(|| Error("a count for each device type".into()))? {
            if j > 0 {
                p.write_str(", ").map_err(io)?;
            }
            let k = ks.get(at).and_then(|k| GANG_ARGS.iter().find(|(_, c)| k.case_of("acc.gang_arg_type") == Some(*c))).ok_or_else(|| Error("a gang argument kind for each operand".into()))?;
            write!(p, "{}=", k.0).map_err(io)?;
            let (x, t) = vs.get(at).zip(ts.get(at)).ok_or_else(|| Error("as many gang operands as counted".into()))?;
            p.value(*x).map_err(io)?;
            write!(p, " : {t}").map_err(io)?;
            at += 1;
        }
        p.write_char('}').map_err(io)?;
        write_device(p, d)?;
    }
    p.write_char(')').map_err(io)
}

/// `%a, %b : t1, t2` in parentheses, `n` of them
fn paren_operands<'a>(p: &mut Parser<'a, '_>, n: usize) -> R<(Vec<crate::ValueId>, Vec<Type<'a>>)> {
    p.expect("(")?;
    let mut vs = Vec::new();
    for i in 0..n {
        if i > 0 {
            p.expect(",")?;
        }
        vs.push(p.value()?);
    }
    p.expect(":")?;
    let mut ts = alloc::vec![p.ty()?];
    while p.eat(",") {
        ts.push(p.ty()?);
    }
    p.expect(")")?;
    Ok((vs, ts))
}

/// `control(%i : t, ..) = (%lb : t, ..) to (%ub : t, ..)  step (%s : t, ..) ` before the region,
/// whose entry block they are the arguments of; the region alone without them
fn loop_control_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [region, lb, lb_ty, ub, ub_ty, step, step_ty] = at(p, fields::<7>(f, "LoopControl", args))?;
    let mut ivs = Vec::new();
    let mut bounds: [(Vec<crate::ValueId>, Vec<Type<'a>>); 3] = Default::default();
    if p.eat_kw("control") {
        p.expect("(")?;
        loop {
            let name = p.sigil('%')?;
            p.expect(":")?;
            ivs.push((name, p.ty()?));
            if !p.eat(",") {
                break;
            }
        }
        p.expect(")")?;
        p.expect("=")?;
        bounds[0] = paren_operands(p, ivs.len())?;
        p.expect_lit("to")?;
        bounds[1] = paren_operands(p, ivs.len())?;
        p.expect_lit("step")?;
        bounds[2] = paren_operands(p, ivs.len())?;
    }
    let body = p.region()?;
    if !ivs.is_empty() {
        let args = ivs.into_iter().map(|(n, t)| p.new_arg(n, t, None)).collect();
        p.set_entry_args(body, args);
    }
    r.set(region, at(p, crate::op::Content::of(&body))?);
    for ((ops, tys), (vs, ts)) in [(lb, lb_ty), (ub, ub_ty), (step, step_ty)].into_iter().zip(bounds) {
        r.set_values(ops, vs);
        r.bind(tys.name, ts);
    }
    Ok(())
}

fn loop_control_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [region, lb, lb_ty, ub, ub_ty, step, step_ty] = fields::<7>(f, "LoopControl", args)?;
    let &[body] = v.regions(region)? else { return Err(Error("custom<LoopControl>: one region".into())) };
    let ivs = p.entry_args(body).unwrap_or_default();
    if !ivs.is_empty() {
        p.write_str("control(").map_err(io)?;
        for (i, a) in ivs.iter().enumerate() {
            if i > 0 {
                p.write_str(", ").map_err(io)?;
            }
            p.value(a.value).map_err(io)?;
            write!(p, " : {}", a.ty).map_err(io)?;
        }
        p.write_str(") = ").map_err(io)?;
        for (k, (ops, tys)) in [(lb, lb_ty), (ub, ub_ty), (step, step_ty)].into_iter().enumerate() {
            p.write_str(["", " to ", "  step "][k]).map_err(io)?;
            p.write_char('(').map_err(io)?;
            p.values(v.values(ops)?, ", ").map_err(io)?;
            write!(p, " : {})", crate::print::Sep(v.types(tys)?, ", ")).map_err(io)?;
        }
        p.write_char(' ').map_err(io)?;
    }
    p.region(body, false).map_err(io)
}

/// `[1, %v, ..]` as `custom<DynamicIndexList>` reads and prints it, of `values` and `integers`
fn index_list<'f>(values: &'f str, integers: &'f str) -> [Elem<'f>; 3] {
    [Elem::Lit("["), Elem::Zip { integers, values }, Elem::Lit("]")]
}

/// The parts of a `custom<DynamicIndexList>`: the values, the integers (the dynamic ones
/// `ShapedType::kDynamic`), the scalable flags if any, and the delimiters
struct IndexList<'f> {
    values: &'f Field,
    integers: &'f Field,
    scalable: Option<&'f Field>,
    types: Option<&'f Field>,
    delims: (&'static str, &'static str),
}

impl<'f> IndexList<'f> {
    fn of(f: &'f Format<'_>, args: &[Elem<'_>]) -> Result<Self, Error> {
        let bad = || Error(format!("custom<DynamicIndexList>: arguments `{args:?}` not known"));
        let field = |e: &Elem<'_>| f.field(elem_named(e)?);
        let (values, integers) = match args {
            [v, i, ..] => (field(v)?, field(i)?),
            _ => return Err(bad()),
        };
        let mut list = IndexList { values, integers, scalable: None, types: None, delims: ("[", "]") };
        for a in &args[2..] {
            match a {
                Elem::Lit("{}") => {}
                Elem::Lit(d) if d.ends_with("Delimiter::Paren") => list.delims = ("(", ")"),
                Elem::Lit(d) if d.ends_with("Delimiter::Square") => {}
                Elem::Lit(d) if d.ends_with("Delimiter::LessGreater") => list.delims = ("<", ">"),
                Elem::Lit(d) if d.ends_with("Delimiter::Braces") => list.delims = ("{", "}"),
                Elem::TypeOf(n, _) => list.types = Some(f.type_var(n)?),
                Elem::Var(_) => list.scalable = Some(field(a)?),
                _ => return Err(bad()),
            }
        }
        Ok(list)
    }
}

/// `[1, %v, [4], %w : i32]`: integers, values (with their types where the directive has them)
/// and scalable sizes in square brackets
fn index_list_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let l = at(p, IndexList::of(f, args))?;
    let (open, close) = l.delims;
    p.expect(open)?;
    let (mut vs, mut ts, mut ints, mut scal) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    if !p.eat(close) {
        loop {
            let s = p.eat("[");
            if p.at(b'%') {
                vs.push(p.value()?);
                ints.push(crate::Str::Borrowed(crate::parse::SENTINEL));
                ts.push(if p.eat(":") { p.ty()? } else { Type::Index });
            } else {
                let lit = p.nonempty("a list item", |c| c.is_ascii_digit() || c == b'-')?;
                ints.push(crate::Str::Owned(lit.into()));
            }
            if s {
                p.expect("]")?;
            }
            scal.push(crate::Str::Borrowed(if s { "true" } else { "false" }));
            if !p.eat(",") {
                break;
            }
        }
        p.expect(close)?;
    }
    r.set(l.integers, Attribute::DenseArray { ty: Type::int(64), values: ints.into() });
    if let Some(sc) = l.scalable {
        r.set(sc, Attribute::DenseArray { ty: Type::int(1), values: scal.into() });
    }
    let n = vs.len();
    r.set_values(l.values, vs);
    if let Role::Operand { ty, .. } = l.values.role
        && let Ok(t) = f.field(ty)
        && t.variadic
    {
        r.bind(t.name, ts);
    } else if let Some(t) = l.types {
        r.bind(t.name, ts.into_iter().take(n.max(1)).collect());
    }
    Ok(())
}

fn index_list_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let l = IndexList::of(f, args)?;
    let ints: Vec<alloc::string::String> = match v.prop(l.integers)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|x| x.to_string()).collect(),
        Some(Attribute::Array(a)) => a.iter().map(|x| crate::print::Untyped(x).to_string()).collect(),
        None => Vec::new(),
        _ => return Err(Error(format!("`{}`: an integer array", l.integers.name))),
    };
    let scal: Vec<bool> = match l.scalable.map(|s| v.prop(s)).transpose()?.flatten().as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|x| &**x == "true" || &**x == "1").collect(),
        _ => Vec::new(),
    };
    let ts = match l.types {
        Some(t) => v.types(t)?.to_vec(),
        None => Vec::new(),
    };
    let mut ops = v.values(l.values)?.iter().enumerate();
    p.write_str(l.delims.0).map_err(io)?;
    for (k, item) in ints.iter().enumerate() {
        if k > 0 {
            p.write_str(", ").map_err(io)?;
        }
        let s = scal.get(k).copied().unwrap_or(false);
        if s {
            p.write_char('[').map_err(io)?;
        }
        if item == crate::parse::SENTINEL {
            let (i, d) = ops.next().ok_or_else(|| Error(format!("`{}`: too few values for `{}`", l.values.name, l.integers.name)))?;
            p.value(*d).map_err(io)?;
            if let Some(t) = ts.get(i).or(ts.first()) {
                write!(p, " : {t}").map_err(io)?;
            }
        } else {
            p.write_str(item).map_err(io)?;
        }
        if s {
            p.write_char(']').map_err(io)?;
        }
    }
    p.write_str(l.delims.1).map_err(io)
}

/// `*(%packed)`, the sizes in one value, or a list as `custom<DynamicIndexList>`'s
fn packed_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [packed, values, integers] = at(p, fields::<3>(f, "PackedOrDynamicIndexList", args))?;
    if p.eat("*") {
        p.expect("(")?;
        let v = p.value()?;
        p.expect(")")?;
        r.set_values(packed, alloc::vec![v]);
        r.set_values(values, Vec::new());
        r.set(integers, i64s(&[]));
        return Ok(());
    }
    r.set_values(packed, Vec::new());
    f.read(&index_list(values.name, integers.name), None, r, p)
}

fn packed_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [packed, values, integers] = fields::<3>(f, "PackedOrDynamicIndexList", args)?;
    if let &[x] = v.values(packed)? {
        p.write_str("*(").map_err(io)?;
        p.value(x).map_err(io)?;
        return p.write_char(')').map_err(io);
    }
    let mut s = crate::print::Spacer { space: false, punct: true };
    f.write(&index_list(values.name, integers.name), v, &mut s, p)
}

fn i64s<'a>(ns: &[i64]) -> Attribute<'a> {
    Attribute::DenseArray { ty: Type::int(64), values: ns.iter().map(|n| crate::Str::Owned(format!("{n}"))).collect() }
}

/// The `InnerTileAlignment` cases by their value (`TilingInterface.h`)
const ALIGNMENTS: [&str; 3] = ["Unknown", "Multiple", "Equal"];

/// `[Multiple, Equal, ..]`: the alignments by their names, a dense `i64` array of their values
fn alignments_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "InnerTileAlignmentArray", args))?;
    p.expect("[")?;
    let ns = p.list("]", |p| {
        let w = p.ident()?;
        match ALIGNMENTS.iter().position(|a| *a == w) {
            Some(i) => Ok(i as i64),
            None => p.err(format!("expected one of 'Unknown', 'Multiple' or 'Equal', but got '{w}'")),
        }
    })?;
    r.set(field, i64s(&ns));
    Ok(())
}

fn alignments_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "InnerTileAlignmentArray", args)?;
    let names = ints_prop(v, field)?.into_iter().map(|i| ALIGNMENTS.get(i).copied().ok_or_else(|| Error(format!("no InnerTileAlignment {i}")))).collect::<Result<Vec<_>, _>>()?;
    write!(p, "[{}]", names.join(", ")).map_err(io)
}

/// The operand's type, `!async.value<T>` (the result `T`) or `!async.token` (no result)
fn await_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [operand, result] = at(p, fields::<2>(f, "AwaitResultType", args))?;
    let t = p.ty()?;
    let inner = match &t {
        Type::Extended(e) if e.name == "async.value" => Some(at(p, e.inner().ok_or_else(|| Error("`!async.value` without its type".into())).and_then(ty))?),
        _ => None,
    };
    r.bind(operand.name, alloc::vec![t]);
    r.bind(result.name, inner.into_iter().collect());
    Ok(())
}

fn await_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [operand, _] = fields::<2>(f, "AwaitResultType", args)?;
    let [t] = v.types(operand)? else { return Err(Error("custom<AwaitResultType>: one operand type".into())) };
    write!(p, "{t}").map_err(io)
}

/// The tensor type of a memref's shape and element type: what an initial value is of
fn tensor_of<'a>(t: &Type<'a>) -> Option<Type<'a>> {
    match t {
        Type::Shaped(s) if s.kind == crate::ir::ShapedKind::MemRef => {
            Some(Type::Shaped(alloc::boxed::Box::new(crate::ir::Shaped { kind: crate::ir::ShapedKind::Tensor, shape: s.shape.clone(), elem: s.elem.clone(), extras: Vec::new() })))
        }
        _ => None,
    }
}

/// `memref<..>`, then ` = dense<..>` (of the tensor type of the memref's, left out) or
/// ` = uninitialized` where the global is not external
fn global_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ty_attr, initial] = at(p, fields::<2>(f, "GlobalMemrefOpTypeAndInitialValue", args))?;
    let t = p.ty()?;
    if p.eat("=") {
        if p.eat_kw("uninitialized") {
            r.set(initial, Attribute::Unit);
        } else {
            let a = match p.attr()? {
                Attribute::Builtin { name, body, ty: None } => Attribute::Builtin { name, body, ty: tensor_of(&t) },
                Attribute::Extended { ext, ty: None } => Attribute::Extended { ext, ty: tensor_of(&t) },
                a => a,
            };
            r.set(initial, a);
        }
    }
    r.set(ty_attr, Attribute::Type(t));
    Ok(())
}

fn global_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ty_attr, initial] = fields::<2>(f, "GlobalMemrefOpTypeAndInitialValue", args)?;
    match v.prop(ty_attr)?.as_deref() {
        Some(Attribute::Type(t)) => write!(p, "{t}").map_err(io)?,
        _ => return Err(Error("custom<GlobalMemrefOpTypeAndInitialValue>: a type".into())),
    }
    match v.prop(initial)?.as_deref() {
        None => Ok(()),
        Some(Attribute::Unit) => p.write_str(" = uninitialized").map_err(io),
        Some(a) => write!(p, " = {}", crate::print::Untyped(a)).map_err(io),
    }
}

/// `t`, or `(t) -> r` / `(t) -> (r1, r2)` where there are result types
fn semi_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let (Some(arg), Some(res)) = (args.first(), args.get(1)) else { return p.err("custom<SemiFunctionType> takes 2 arguments") };
    let (arg, res) = (at(p, elem_named(arg).and_then(|n| f.type_var(n)))?, at(p, elem_named(res).and_then(|n| f.type_var(n)))?);
    if !p.eat("(") {
        r.bind(arg.name, alloc::vec![p.ty()?]);
        r.bind(res.name, Vec::new());
        return Ok(());
    }
    r.bind(arg.name, alloc::vec![p.ty()?]);
    p.expect(")")?;
    p.expect("->")?;
    let rs = if p.eat("(") { p.list(")", Parser::ty)? } else { alloc::vec![p.ty()?] };
    r.bind(res.name, rs);
    Ok(())
}

fn semi_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let (Some(arg), Some(res)) = (args.first(), args.get(1)) else { return Err(Error("custom<SemiFunctionType> takes 2 arguments".into())) };
    let (arg, res) = (f.type_var(elem_named(arg)?)?, f.type_var(elem_named(res)?)?);
    let [a] = v.types(arg)? else { return Err(Error("custom<SemiFunctionType>: one argument type".into())) };
    match v.types(res)? {
        [] => write!(p, "{a}"),
        [r] => write!(p, "({a}) -> {r}"),
        rs => write!(p, "({a}) -> ({})", crate::print::Sep(rs, ", ")),
    }
    .map_err(io)
}

/// The families of a ROCDL cache policy: `pre_gfx12<..>` is `#rocdl.pre_gfx12_cache_policy<..>`
const CACHE_FAMILIES: [&str; 4] = ["pre_gfx12", "gfx942", "gfx12", "gfx12_atomic"];

/// A 32-bit integer, or `family<bits>` of a ROCDL cache policy
fn cache_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "CachePolicy", args))?;
    p.ws();
    if p.peek().is_some_and(|c| c.is_ascii_digit()) {
        let lit = p.nonempty("an integer", |c| c.is_ascii_digit())?;
        r.set(field, Attribute::Int { lit: crate::Str::Borrowed(lit), ty: Some(Type::int(32)) });
        return Ok(());
    }
    let family = p.ident()?;
    if !CACHE_FAMILIES.contains(&family) {
        return p.err("expected cache policy family 'pre_gfx12', 'gfx942', 'gfx12', 'gfx12_atomic', or a 32-bit integer");
    }
    p.expect("<")?;
    let start = p.pos();
    let Some(len) = p.rest().find('>') else { return p.err("`<` without its `>`") };
    p.seek(start + len);
    let bits = p.since(start).trim();
    p.expect(">")?;
    r.set(field, Attribute::dialect_with(&format!("rocdl.{family}_cache_policy"), bits));
    Ok(())
}

fn cache_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "CachePolicy", args)?;
    match v.prop(field)?.as_deref() {
        None => p.write_char('0'),
        Some(Attribute::Int { lit, .. }) => p.write_str(lit),
        Some(Attribute::Extended { ext, .. }) if let Some(family) = ext.name.strip_prefix("rocdl.").and_then(|n| n.strip_suffix("_cache_policy")) => {
            write!(p, "{family}<{}>", ext.inner().unwrap_or(""))
        }
        Some(a) => return Err(Error(format!("custom<CachePolicy>: `{a}` is no cache policy"))),
    }
    .map_err(io)
}

/// `[#dt, ..]`, nothing for no device types
fn write_device_types(p: &mut Printer<'_, '_>, dts: &[Attribute<'_>]) -> Result<(), Error> {
    if !dts.is_empty() {
        write!(p, "[{}]", crate::print::Sep(dts, ", ")).map_err(io)?;
    }
    Ok(())
}

/// `@sym [#dt], "name", ..`: the names (symbols and strings apart) each with its device type
fn bind_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ids, strs, id_dts, str_dts] = at(p, fields::<4>(f, "BindName", args))?;
    let (mut is, mut ss, mut ids_dt, mut strs_dt) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    loop {
        let a = p.attr()?;
        let symbol = matches!(a, Attribute::SymbolRef(_));
        let d = device_suffix(p)?;
        if symbol {
            is.push(a);
            ids_dt.push(d);
        } else {
            ss.push(a);
            strs_dt.push(d);
        }
        if !p.eat(",") {
            break;
        }
    }
    r.set(ids, Attribute::Array(is));
    r.set(strs, Attribute::Array(ss));
    r.set(id_dts, Attribute::Array(ids_dt));
    r.set(str_dts, Attribute::Array(strs_dt));
    Ok(())
}

fn bind_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ids, strs, id_dts, str_dts] = fields::<4>(f, "BindName", args)?;
    let mut pairs = Vec::new();
    for (names, dts) in [(ids, id_dts), (strs, str_dts)] {
        let dts = array_prop(v, dts)?;
        if !dts.is_empty() {
            pairs.extend(array_prop(v, names)?.into_iter().zip(dts));
        }
    }
    for (i, (n, d)) in pairs.iter().enumerate() {
        write!(p, "{}{n}", if i > 0 { ", " } else { "" }).map_err(io)?;
        write_device(p, d)?;
    }
    Ok(())
}

/// Nothing (`gang` alone, for no device type), or `([#dt, ..], dim: 1 [#dt], ..)`
fn routine_gang_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [gang, dims, dim_dts] = at(p, fields::<3>(f, "RoutineGangClause", args))?;
    if !p.eat("(") {
        r.set(gang, Attribute::Array(alloc::vec![device_none()]));
        return Ok(());
    }
    let mut gangs = Vec::new();
    let listed = p.eat("[");
    if listed {
        gangs = p.list("]", Parser::attr)?;
        p.expect(",")?;
    }
    let (mut ds, mut dts) = (Vec::new(), Vec::new());
    loop {
        p.expect_lit("dim")?;
        p.expect(":")?;
        // an `i64` in an array, held untyped as MLIR writes it there
        ds.push(match p.attr()? {
            Attribute::Int { lit, ty: Some(Type::Integer { signedness: crate::ir::Signedness::Signless, width: 64 }) } => Attribute::Int { lit, ty: None },
            a => a,
        });
        dts.push(device_suffix(p)?);
        if !p.eat(",") {
            break;
        }
    }
    p.expect(")")?;
    r.set(gang, Attribute::Array(gangs));
    r.set(dims, Attribute::Array(ds));
    r.set(dim_dts, Attribute::Array(dts));
    Ok(())
}

fn routine_gang_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [gang, dims, dim_dts] = fields::<3>(f, "RoutineGangClause", args)?;
    let (gangs, ds, dts) = (array_prop(v, gang)?, array_prop(v, dims)?, array_prop(v, dim_dts)?);
    if dts.is_empty() && matches!(&gangs[..], [d] if is_none_device(d)) {
        return Ok(());
    }
    p.write_char('(').map_err(io)?;
    write_device_types(p, &gangs)?;
    if !gangs.is_empty() && !dts.is_empty() {
        p.write_str(", ").map_err(io)?;
    }
    for (i, (d, dt)) in ds.iter().zip(&dts).enumerate() {
        // an `i64` typed in full, as the C++ writes it
        write!(p, "{}dim: {} : i64", if i > 0 { ", " } else { "" }, d.int()?).map_err(io)?;
        write_device(p, dt)?;
    }
    p.write_char(')').map_err(io)
}

/// Nothing (the keyword alone, for no device type), or `([#dt, ..])`
fn dt_array_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "DeviceTypeArrayAttr", args))?;
    if !p.eat("(") {
        r.set(field, Attribute::Array(alloc::vec![device_none()]));
        return Ok(());
    }
    let mut dts = Vec::new();
    if p.eat("[") {
        dts = p.list("]", Parser::attr)?;
        p.expect(")")?;
    }
    r.set(field, Attribute::Array(dts));
    Ok(())
}

fn dt_array_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "DeviceTypeArrayAttr", args)?;
    let dts = array_prop(v, field)?;
    if dts.is_empty() || matches!(&dts[..], [d] if is_none_device(d)) {
        return Ok(());
    }
    p.write_char('(').map_err(io)?;
    write_device_types(p, &dts)?;
    p.write_char(')').map_err(io)
}

/// An enum by its case where a word is there (the case is left out where it is not)
fn optional_case_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [arg] = args else { return p.err("this directive takes 1 argument") };
    p.ws();
    if p.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
        f.read(core::slice::from_ref(arg), None, r, p)?;
    }
    Ok(())
}

fn optional_case_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [arg] = args else { return Err(Error("this directive takes 1 argument".into())) };
    if v.prop(f.field(elem_named(arg)?)?)?.is_some() {
        let mut s = crate::print::Spacer { space: false, punct: true };
        f.write(core::slice::from_ref(arg), v, &mut s, p)?;
    }
    Ok(())
}

/// An enum by its case
fn case_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [arg] = args else { return p.err("this directive takes 1 argument") };
    f.read(core::slice::from_ref(arg), None, r, p)
}

fn case_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [arg] = args else { return Err(Error("this directive takes 1 argument".into())) };
    let mut s = crate::print::Spacer { space: false, punct: true };
    f.write(core::slice::from_ref(arg), v, &mut s, p)
}

/// `%allocator : t -> %var : u, ..`
fn allocate_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [vars, var_tys, allocators, allocator_tys] = at(p, fields::<4>(f, "AllocateAndAllocator", args))?;
    let (mut vs, mut vts, mut als, mut ats) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    loop {
        als.push(p.value()?);
        p.expect(":")?;
        ats.push(p.ty()?);
        p.expect("->")?;
        vs.push(p.value()?);
        p.expect(":")?;
        vts.push(p.ty()?);
        if !p.eat(",") {
            break;
        }
    }
    r.set_values(vars, vs);
    r.bind(var_tys.name, vts);
    r.set_values(allocators, als);
    r.bind(allocator_tys.name, ats);
    Ok(())
}

fn allocate_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [vars, var_tys, allocators, allocator_tys] = fields::<4>(f, "AllocateAndAllocator", args)?;
    let (vs, vts, als, ats) = (v.values(vars)?, v.types(var_tys)?, v.values(allocators)?, v.types(allocator_tys)?);
    for (i, (((a, at), x), xt)) in als.iter().zip(ats).zip(vs).zip(vts).enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.value(*a).map_err(io)?;
        write!(p, " : {at} -> ").map_err(io)?;
        p.value(*x).map_err(io)?;
        write!(p, " : {xt}").map_err(io)?;
    }
    Ok(())
}

/// The linkages of LLVM, as their keywords
const LINKAGES: [&str; 11] = ["private", "internal", "available_externally", "linkonce", "weak", "common", "appending", "extern_weak", "linkonce_odr", "weak_odr", "external"];

/// A linkage keyword, `external` where there is none
fn linkage_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "LLVMLinkage", args))?;
    let save = p.pos();
    let case = match p.ident() {
        Ok(w) if LINKAGES.contains(&w) => w,
        _ => {
            p.seek(save);
            "external"
        }
    };
    r.set(field, Attribute::dialect_with("llvm.linkage", case));
    Ok(())
}

fn linkage_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "LLVMLinkage", args)?;
    match v.prop(field)?.as_deref() {
        Some(Attribute::Extended { ext, .. }) if ext.name == "llvm.linkage" && let Some(case) = ext.inner() => p.write_str(case).map_err(io),
        None => p.write_str("external").map_err(io),
        Some(a) => Err(Error(format!("custom<LLVMLinkage>: `{a}` is no linkage"))),
    }
}

/// `{"name" = %v, ..}`: operands by the names of an array property (pdl's attributes of an op)
fn named_values_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [values, names] = at(p, fields::<2>(f, "OperationOpAttributes", args))?;
    let (mut vs, mut ns) = (Vec::new(), Vec::new());
    if p.eat("{") {
        loop {
            ns.push(p.attr()?);
            p.expect("=")?;
            vs.push(p.value()?);
            if !p.eat(",") {
                break;
            }
        }
        p.expect("}")?;
    }
    r.set_values(values, vs);
    r.set(names, Attribute::Array(ns));
    Ok(())
}

fn named_values_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [values, names] = fields::<2>(f, "OperationOpAttributes", args)?;
    let vs = v.values(values)?;
    let ns = match v.prop(names)?.as_deref() {
        Some(Attribute::Array(ns)) => ns.clone(),
        None => Vec::new(),
        Some(a) => return Err(Error(format!("custom<OperationOpAttributes>: `{a}` is no array"))),
    };
    if ns.is_empty() {
        return Ok(());
    }
    if ns.len() != vs.len() {
        return Err(Error("custom<OperationOpAttributes>: as many names as values".into()));
    }
    // the C++ printer's own space, after the one of the format before it
    p.write_str(" {").map_err(io)?;
    for (i, (n, x)) in ns.iter().zip(vs).enumerate() {
        write!(p, "{}{n} = ", if i > 0 { ", " } else { "" }).map_err(io)?;
        p.value(*x).map_err(io)?;
    }
    p.write_char('}').map_err(io)
}

/// ` -> <inferred>` (a unit property) or ` -> (%t, .. : types)`, or nothing
fn create_results_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [values, tys, inferred] = at(p, fields::<3>(f, "CreateOperationOpResults", args))?;
    let (mut vs, mut ts) = (Vec::new(), Vec::new());
    if p.eat("->") {
        if p.eat("<") {
            p.expect_lit("inferred")?;
            p.expect(">")?;
            r.set(inferred, Attribute::Unit);
        } else {
            p.expect("(")?;
            loop {
                vs.push(p.value()?);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect(":")?;
            loop {
                ts.push(p.ty()?);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect(")")?;
            if vs.len() != ts.len() {
                return p.err("as many result types as values");
            }
        }
    }
    r.set_values(values, vs);
    r.bind(tys.name, ts);
    Ok(())
}

fn create_results_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [values, tys, inferred] = fields::<3>(f, "CreateOperationOpResults", args)?;
    if v.prop(inferred)?.is_some() {
        return p.write_str(" -> <inferred>").map_err(io);
    }
    let (vs, ts) = (v.values(values)?, v.types(tys)?);
    if ts.is_empty() {
        return Ok(());
    }
    p.write_str(" -> (").map_err(io)?;
    p.values(vs, ", ").map_err(io)?;
    write!(p, " : {})", crate::print::Sep(ts, ", ")).map_err(io)
}

/// `!pdl.range<T>` of the arguments' (their element type), else `: type` where there are none
fn range_type_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [arg_tys, result] = at(p, fields::<2>(f, "RangeType", args))?;
    let t = match r.bound(arg_tys.name).and_then(<[Type<'a>]>::first).cloned() {
        Some(first) => {
            let elem = match &first {
                Type::Extended(e) if e.name == "pdl.range" => at(p, e.inner().ok_or_else(|| Error("`!pdl.range` without its type".into())).and_then(ty))?,
                _ => first.clone(),
            };
            at(p, ty(&alloc::format!("!pdl.range<{}>", elem.to_string().trim_start_matches("!pdl."))))?
        }
        None => {
            p.expect(":")?;
            p.ty()?
        }
    };
    r.bind(result.name, alloc::vec![t]);
    Ok(())
}

fn range_type_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [arg_tys, result] = fields::<2>(f, "RangeType", args)?;
    if !v.types(arg_tys)?.is_empty() {
        return Ok(());
    }
    let [t] = v.types(result)? else { return Err(Error("custom<RangeType>: one result type".into())) };
    write!(p, ": {t}").map_err(io)
}

/// `ShapedType::kDynamic`, a `?` of a dimension list
const DYNAMIC: i64 = i64::MIN;

/// `custom<DimensionList>` (mlir/IR/OpImplementation.h): `[]` for none, else `1x?x3`
fn dimension_list_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "DimensionList", args))?;
    let mut dims: Vec<i64> = Vec::new();
    if p.eat("[") {
        if !p.eat("]") {
            return p.err("Failed parsing dimension list.");
        }
    } else {
        loop {
            p.ws();
            match p.peek() {
                Some(b'?') => {
                    p.expect("?")?;
                    dims.push(DYNAMIC);
                }
                Some(c) if c.is_ascii_digit() => dims.push(p.number()?),
                _ => return p.err(if dims.is_empty() { "Failed parsing dimension list. Did you mean an empty list? It must be denoted by \"[]\"." } else { "Failed parsing dimension list." }),
            }
            if !p.eat("x") {
                break;
            }
        }
    }
    let values = dims.iter().map(|d| crate::op::Str::Owned(d.to_string())).collect();
    r.set(field, Attribute::DenseArray { ty: Type::int(64), values });
    Ok(())
}

fn dimension_list_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "DimensionList", args)?;
    let values = match v.prop(field)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        Some(Attribute::Array(a)) if a.is_empty() => Vec::new(),
        a => return Err(Error(format!("`{}`: {a:?} is no dimension list", field.name))),
    };
    if values.is_empty() {
        return p.write_str("[]").map_err(io);
    }
    for (i, d) in values.iter().enumerate() {
        if i > 0 {
            p.write_char('x').map_err(io)?;
        }
        match d.parse::<i64>() {
            Ok(DYNAMIC) => p.write_char('?').map_err(io)?,
            _ => p.write_str(d).map_err(io)?,
        }
    }
    Ok(())
}

/// `custom<MNKDimensionList>($m, $n, $k)` (AMDGPUOps.cpp): `16x16x32`, each an `i32`
fn mnk_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let fs = at(p, fields::<3>(f, "MNKDimensionList", args))?;
    let mut dims: Vec<i64> = Vec::new();
    loop {
        p.ws();
        dims.push(p.number()?);
        if !p.eat("x") {
            break;
        }
    }
    if dims.len() != 3 {
        return p.err("expected 3 dimensions in MNK dimension list");
    }
    for (field, d) in fs.iter().zip(dims) {
        r.set(field, Attribute::of_int(d.into(), Type::int(32)));
    }
    Ok(())
}

fn mnk_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let fs = fields::<3>(f, "MNKDimensionList", args)?;
    for (i, field) in fs.iter().enumerate() {
        if i > 0 {
            p.write_char('x').map_err(io)?;
        }
        let n = v.prop(field)?.ok_or_else(|| Error(format!("`{}` is missing", field.name)))?.int()?;
        write!(p, "{n}").map_err(io)?;
    }
    Ok(())
}

/// `custom<LevelRange>($lo, $hi)` (SparseTensorDialect.cpp): `lo to hi`, or `lo` alone where `hi`
/// is `lo + 1`; each an `index`
fn level_range_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [lo_f, hi_f] = at(p, fields::<2>(f, "LevelRange", args))?;
    p.ws();
    let lo: u64 = p.number()?;
    let hi: u64 = if p.eat_kw("to") {
        p.ws();
        p.number()?
    } else {
        lo + 1
    };
    if hi <= lo {
        return p.err("expect larger level upper bound than lower bound");
    }
    r.set(lo_f, Attribute::of_int(lo.into(), Type::Index));
    r.set(hi_f, Attribute::of_int(hi.into(), Type::Index));
    Ok(())
}

fn level_range_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [lo_f, hi_f] = fields::<2>(f, "LevelRange", args)?;
    let int = |field: &Field| -> Result<i128, Error> { v.prop(field)?.ok_or_else(|| Error(format!("`{}` is missing", field.name)))?.int() };
    let (lo, hi) = (int(lo_f)?, int(hi_f)?);
    if lo + 1 == hi { write!(p, "{lo}") } else { write!(p, "{lo} to {hi}") }.map_err(io)
}

/// `custom<SingleBlockRegion>($body)` (IRDL.cpp): the region, left out where its one block is
/// empty
fn single_block_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "SingleBlockRegion", args))?;
    p.ws();
    let region = if p.at(b'{') {
        p.region()?
    } else {
        let region = p.empty_region();
        p.ir_mut().0.block(region, crate::BlockNode { args: Vec::new(), ops: Vec::new() });
        region
    };
    r.set(field, at(p, crate::op::Content::of(&region))?);
    Ok(())
}

fn single_block_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "SingleBlockRegion", args)?;
    let &[body] = v.regions(field)? else { return Err(Error("custom<SingleBlockRegion>: one region".into())) };
    match p.blocks_of(body).first() {
        Some(&b) if p.len_of(b) == 0 => Ok(()),
        _ => p.region(body, false).map_err(io),
    }
}

/// The field of the sizes of a `VariadicOfVariadic` operand's groups
fn group_sizes<'f>(f: &'f Format<'_>, ops: &Field) -> Result<&'f Field, Error> {
    match ops.role {
        Role::Operand { groups: Some(sizes), .. } => f.field(sizes),
        _ => Err(Error(format!("`{}` is no operand of groups", ops.name))),
    }
}

/// `custom<IndirectBrOpSucessors>(ref(type($addr)), $successors, $succOperands,
/// type($succOperands))` (LLVMDialect.cpp): `[^bb1(%a : i32), ^bb2]`, a successor a line
fn indirect_br_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [_, succs, ops, tys] = at(p, fields::<4>(f, "IndirectBrOpSucessors", args))?;
    let sizes = at(p, group_sizes(f, ops))?;
    let (mut blocks, mut vs, mut ts, mut counts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    p.expect("[")?;
    if !p.eat("]") {
        loop {
            blocks.push(p.successor()?);
            let mut n = 0;
            if p.eat("(") {
                let group = p.values()?;
                p.expect(":")?;
                let types = p.types()?;
                if types.len() != group.len() {
                    return p.err(format!("{} operands present, but expected {}", group.len(), types.len()));
                }
                n = group.len();
                vs.extend(group);
                ts.extend(types);
                p.expect(")")?;
            }
            counts.push(crate::op::Str::Owned(n.to_string()));
            if !p.eat(",") {
                break;
            }
        }
        p.expect("]")?;
    }
    at(p, r.set_successors(succs, &blocks))?;
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(sizes, Attribute::DenseArray { ty: Type::int(32), values: counts.into() });
    Ok(())
}

fn indirect_br_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [_, succs, ops, tys] = fields::<4>(f, "IndirectBrOpSucessors", args)?;
    let sizes: Vec<usize> = match v.prop(group_sizes(f, ops)?)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|n| n.parse().map_err(|_| Error(format!("`{n}` is no size")))).collect::<Result<_, _>>()?,
        _ => Vec::new(),
    };
    let (blocks, vs, ts) = (v.successors(succs)?, v.values(ops)?, v.types(tys)?);
    p.write_char('[').map_err(io)?;
    let mut at = 0;
    for (i, &b) in blocks.iter().enumerate() {
        if i > 0 {
            p.write_char(',').map_err(io)?;
        }
        p.nl().map_err(io)?;
        p.successor(b).map_err(io)?;
        let n = sizes.get(i).copied().unwrap_or(0);
        if n > 0 {
            let (group, types) = (vs.get(at..at + n).unwrap_or_default(), ts.get(at..at + n).unwrap_or_default());
            p.write_char('(').map_err(io)?;
            p.values(group, ", ").map_err(io)?;
            write!(p, " : {})", crate::print::Sep(types, ", ")).map_err(io)?;
        }
        at += n;
    }
    if !blocks.is_empty() {
        p.nl().map_err(io)?;
    }
    p.write_char(']').map_err(io)
}

/// `custom<GrainsizeClause>($mod, $x, type($x))`, `custom<NumTasksClause>(..)` (OpenMPDialect.cpp):
/// `strict, %x: i64`, the modifier a case of its enum attribute (`#omp<grainsizetype strict>`)
fn granularity_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [modifier, value, ty] = at(p, fields::<3>(f, "GrainsizeClause", args))?;
    p.ws();
    if !p.at(b'%') {
        let Some((ns, enum_name)) = modifier.keyword_dialect() else { return p.err(format!("`{}` is no enum attribute", modifier.name)) };
        let case = p.ident()?;
        let body = Some(crate::op::Str::Owned(format!("<{enum_name} {case}>")));
        r.set(modifier, Attribute::Extended { ext: alloc::boxed::Box::new(crate::ir::Extended { name: crate::op::Str::Borrowed(ns), body, params: Vec::new() }), ty: None });
        p.expect(",")?;
    }
    let v = p.value()?;
    p.expect(":")?;
    let t = p.ty()?;
    r.set_values(value, alloc::vec![v]);
    r.bind(ty.name, alloc::vec![t]);
    Ok(())
}

fn granularity_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [modifier, value, ty] = fields::<3>(f, "GrainsizeClause", args)?;
    if let Some(a) = v.prop(modifier)?
        && let Attribute::Extended { ext, .. } = &*a
    {
        let case = ext.body.as_deref().and_then(|b| b.strip_prefix('<')?.strip_suffix('>')?.split_whitespace().nth(1));
        write!(p, "{}, ", case.ok_or_else(|| Error(format!("`{a}` is no case of an enum")))?).map_err(io)?;
    }
    if let (Some(x), Some(t)) = (v.values(value)?.first(), v.types(ty)?.first()) {
        p.value(*x).map_err(io)?;
        write!(p, ": {t}").map_err(io)?;
    }
    Ok(())
}

/// `custom<NamedValueList>($args, $names)`, `custom<NamedValueListWithVariadicity>($args, $names,
/// $variadicity)` (IRDL.cpp): `(lhs: %a, rhs: variadic %b)`, a variadicity before a value
/// (`single` left out) where the op has them
fn irdl_values_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let (values, names, variadicity) = match args.len() {
        2 => {
            let [v, n] = at(p, fields::<2>(f, "NamedValueList", args))?;
            (v, n, None)
        }
        _ => {
            let [v, n, k] = at(p, fields::<3>(f, "NamedValueListWithVariadicity", args))?;
            (v, n, Some(k))
        }
    };
    let (mut vs, mut ns, mut ks) = (Vec::new(), Vec::new(), Vec::new());
    p.expect("(")?;
    if !p.eat(")") {
        loop {
            ns.push(Attribute::str(p.ident()?));
            p.expect(":")?;
            p.ws();
            if variadicity.is_some() {
                ks.push(if p.at(b'%') { "single" } else { p.ident()? });
            }
            vs.push(p.value()?);
            if !p.eat(",") {
                break;
            }
        }
        p.expect(")")?;
    }
    r.set_values(values, vs);
    r.set(names, Attribute::Array(ns));
    if let Some(k) = variadicity {
        let body = Some(crate::op::Str::Owned(format!("<variadicity_array[{}]>", ks.join(", "))));
        r.set(k, Attribute::Extended { ext: alloc::boxed::Box::new(crate::ir::Extended { name: crate::op::Str::Borrowed("irdl"), body, params: Vec::new() }), ty: None });
    }
    Ok(())
}

fn irdl_values_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let (values, names, variadicity) = match args.len() {
        2 => {
            let [v, n] = fields::<2>(f, "NamedValueList", args)?;
            (v, n, None)
        }
        _ => {
            let [v, n, k] = fields::<3>(f, "NamedValueListWithVariadicity", args)?;
            (v, n, Some(k))
        }
    };
    let ns: Vec<alloc::string::String> = match v.prop(names)?.as_deref() {
        Some(Attribute::Array(xs)) => xs
            .iter()
            .map(|x| match x {
                Attribute::Str { lit, ty: None } => Ok(lit.to_string()),
                x => Err(Error(format!("`{x}` is no name"))),
            })
            .collect::<Result<_, _>>()?,
        _ => Vec::new(),
    };
    let ks: Vec<alloc::string::String> = match variadicity.map(|k| v.prop(k)).transpose()?.flatten().as_deref() {
        Some(Attribute::Extended { ext, .. }) => {
            let list = ext.body.as_deref().and_then(|b| b.strip_prefix("<variadicity_array[")?.strip_suffix("]>")).ok_or_else(|| Error(format!("`{ext:?}` is no variadicity array")))?;
            list.split(',').map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).collect()
        }
        _ => Vec::new(),
    };
    let vs = v.values(values)?;
    p.write_char('(').map_err(io)?;
    for (i, x) in vs.iter().enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        write!(p, "{}: ", ns.get(i).map_or("", |n| n.as_str())).map_err(io)?;
        if let Some(k) = ks.get(i).filter(|k| *k != "single") {
            write!(p, "{k} ").map_err(io)?;
        }
        p.value(*x).map_err(io)?;
    }
    p.write_char(')').map_err(io)
}

/// `custom<SequenceOpOperands>($root, type($root), $extra_bindings, type($extra_bindings))`
/// (TransformOps.cpp): nothing, `%root : t`, or `%root, %a, %b : (t, ta, tb)` (the parentheses
/// optional when read)
fn sequence_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [root, root_ty, extras, extras_ty] = at(p, fields::<4>(f, "SequenceOpOperands", args))?;
    p.ws();
    if !p.at(b'%') {
        r.set_values(root, Vec::new());
        r.bind(root_ty.name, Vec::new());
        r.set_values(extras, Vec::new());
        r.bind(extras_ty.name, Vec::new());
        return Ok(());
    }
    let first = p.value()?;
    let more = if p.eat(",") { p.values()? } else { Vec::new() };
    p.expect(":")?;
    let paren = p.eat("(");
    let t = p.ty()?;
    let ts = if more.is_empty() {
        Vec::new()
    } else {
        p.expect(",")?;
        p.types()?
    };
    if ts.len() != more.len() {
        return p.err("expected types to be provided for all operands");
    }
    if paren {
        p.expect(")")?;
    }
    r.set_values(root, alloc::vec![first]);
    r.bind(root_ty.name, alloc::vec![t]);
    r.set_values(extras, more);
    r.bind(extras_ty.name, ts);
    Ok(())
}

fn sequence_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [root, root_ty, extras, extras_ty] = fields::<4>(f, "SequenceOpOperands", args)?;
    let Some(&first) = v.values(root)?.first() else { return Ok(()) };
    let more = v.values(extras)?;
    p.value(first).map_err(io)?;
    if !more.is_empty() {
        p.write_str(", ").map_err(io)?;
        p.values(more, ", ").map_err(io)?;
    }
    let t = v.types(root_ty)?.first().ok_or_else(|| Error("custom<SequenceOpOperands>: no root type".into()))?;
    if more.is_empty() {
        write!(p, " : {t}").map_err(io)
    } else {
        write!(p, " : ({t}, {})", crate::print::Sep(v.types(extras_ty)?, ", ")).map_err(io)
    }
}

/// `#transform.param_operand<index = i : i64>`: the `i`th of the dynamic options in an option's
/// place
fn param_operand(i: usize) -> Attribute<'static> {
    let body = Some(Str::Owned(format!("<index = {i} : i64>")));
    Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed("transform.param_operand"), body, params: Vec::new() }), ty: None }
}

/// Which dynamic option `a` stands for, a `#transform.param_operand<..>`
fn param_index(a: &Attribute<'_>) -> Option<usize> {
    let Attribute::Extended { ext, .. } = a else { return None };
    if ext.name != "transform.param_operand" {
        return None;
    }
    ext.body.as_deref()?.strip_prefix("<index = ")?.strip_suffix(" : i64>")?.parse().ok()
}

/// An option's value: an attribute, a dynamic option `%p`, or a list `[..]` of them
fn pass_option<'a>(p: &mut Parser<'a, '_>, dynamic: &mut Vec<ValueId>) -> R<Attribute<'a>> {
    p.ws();
    if p.eat("[") {
        return Ok(Attribute::Array(p.list("]", |p| pass_option(p, dynamic))?));
    }
    if p.at(b'%') {
        dynamic.push(p.value()?);
        return Ok(param_operand(dynamic.len() - 1));
    }
    p.attr()
}

/// `custom<ApplyRegisteredPassOptions>($options, $dynamic_options)` (TransformOps.cpp):
/// `{key = value, "key" = %param, ..}`
fn pass_options_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [options, dynamic] = at(p, fields::<2>(f, "ApplyRegisteredPassOptions", args))?;
    let mut vs = Vec::new();
    p.expect("{")?;
    let mut kvs = p.list("}", |p| {
        p.ws();
        // a key as a dictionary holds it: quoted unless a bare identifier
        let key: Str<'a> = if p.at(b'"') {
            let quoted = p.skip_string()?;
            let inner = &quoted[1..quoted.len() - 1];
            let bare = inner.bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') && inner.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.'));
            Str::Borrowed(if bare { inner } else { quoted })
        } else {
            Str::Borrowed(p.ident()?)
        };
        p.expect("=")?;
        let value = pass_option(p, &mut vs)?;
        Ok(NamedAttr { name: key, value: Some(value) })
    })?;
    kvs.sort_by(|a, b| a.name.cmp(&b.name));
    if kvs.windows(2).any(|w| w[0].name == w[1].name) {
        return p.err("duplicate keys found in options dictionary");
    }
    r.set(options, Attribute::Dict(kvs));
    r.set_values(dynamic, vs);
    Ok(())
}

fn pass_options_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [options, dynamic] = fields::<2>(f, "ApplyRegisteredPassOptions", args)?;
    let opts = v.prop(options)?;
    let Some(Attribute::Dict(kvs)) = opts.as_deref() else { return Ok(()) };
    if kvs.is_empty() {
        return Ok(());
    }
    let vs = v.values(dynamic)?;
    fn value(a: &Attribute<'_>, vs: &[ValueId], p: &mut Printer<'_, '_>) -> Result<(), Error> {
        if let Some(i) = param_index(a) {
            let x = vs.get(i).ok_or_else(|| Error(format!("no dynamic option {i}")))?;
            return p.value(*x).map_err(io);
        }
        if let Attribute::Array(xs) = a {
            p.write_char('[').map_err(io)?;
            for (i, x) in xs.iter().enumerate() {
                if i > 0 {
                    p.write_str(", ").map_err(io)?;
                }
                value(x, vs, p)?;
            }
            return p.write_char(']').map_err(io);
        }
        write!(p, "{a}").map_err(io)
    }
    p.write_char('{').map_err(io)?;
    for (i, kv) in kvs.iter().enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        if kv.name.starts_with('"') {
            write!(p, "{} = ", kv.name).map_err(io)?;
        } else {
            write!(p, "\"{}\" = ", kv.name).map_err(io)?;
        }
        match &kv.value {
            Some(a) => value(a, vs, p)?,
            None => p.write_str("unit").map_err(io)?,
        }
    }
    p.write_char('}').map_err(io)
}

/// `custom<LoopTransformClis>($generatees, $applyees)` (OpenMPDialect.cpp): `(%g, ..) <- (%a, ..)`,
/// the generatees and their parentheses left out where there are none
fn clis_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [generatees, applyees] = at(p, fields::<2>(f, "LoopTransformClis", args))?;
    let gs = if p.eat("(") { p.list(")", Parser::value)? } else { Vec::new() };
    p.expect("<")?;
    p.expect("-")?;
    p.expect("(")?;
    let applied = p.list(")", Parser::value)?;
    r.set_values(generatees, gs);
    r.set_values(applyees, applied);
    Ok(())
}

fn clis_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [generatees, applyees] = fields::<2>(f, "LoopTransformClis", args)?;
    let (gs, applied) = (v.values(generatees)?, v.values(applyees)?);
    if !gs.is_empty() {
        p.write_char('(').map_err(io)?;
        p.values(gs, ", ").map_err(io)?;
        p.write_char(')').map_err(io)?;
    }
    if !applied.is_empty() {
        p.write_str(" <- (").map_err(io)?;
        p.values(applied, ", ").map_err(io)?;
        p.write_char(')').map_err(io)?;
    }
    Ok(())
}

/// `custom<SymbolVisibility>($sym_visibility)` (MLProgramOps.cpp): `public`, `private` or
/// `nested`, `public` for none
fn visibility_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [vis] = at(p, fields::<1>(f, "SymbolVisibility", args))?;
    let word = p.ident()?;
    if !matches!(word, "public" | "private" | "nested") {
        return p.err("expected 'public', 'private', or 'nested'");
    }
    r.set(vis, Attribute::Str { lit: Str::Borrowed(word), ty: None });
    Ok(())
}

fn visibility_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [vis] = fields::<1>(f, "SymbolVisibility", args)?;
    match v.prop(vis)?.as_deref() {
        Some(Attribute::Str { lit, .. }) => p.write_str(lit).map_err(io),
        None => p.write_str("public").map_err(io),
        Some(a) => Err(Error(format!("`{a}` is no visibility"))),
    }
}

/// `custom<TypedInitialValue>($type, $value)` (MLProgramOps.cpp): `(value) : type`, `: type`
/// for no value
fn initial_value_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ty, value] = at(p, fields::<2>(f, "TypedInitialValue", args))?;
    if p.eat("(") {
        let a = p.attr()?;
        p.expect(")")?;
        r.set(value, a);
    }
    p.expect(":")?;
    let t = p.ty()?;
    r.set(ty, Attribute::Type(t));
    Ok(())
}

fn initial_value_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ty, value] = fields::<2>(f, "TypedInitialValue", args)?;
    if let Some(a) = v.prop(value)? {
        write!(p, "({a})").map_err(io)?;
    }
    match v.prop(ty)?.as_deref() {
        Some(Attribute::Type(t)) => write!(p, " : {t}").map_err(io),
        Some(a) => write!(p, " : {a}").map_err(io),
        None => Err(Error("custom<TypedInitialValue>: no type".into())),
    }
}

/// `custom<TokenOrdering>($consumeTokens, type($produceToken))` (MLProgramOps.cpp):
/// ` ordering(%a, %b -> !ml_program.token)`, `ordering(() -> t)`; nothing for no tokens
fn token_ordering_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [consume, produce] = at(p, fields::<2>(f, "TokenOrdering", args))?;
    if !p.eat_kw("ordering") {
        r.set_values(consume, Vec::new());
        r.bind(produce.name, Vec::new());
        return Ok(());
    }
    p.expect("(")?;
    let tokens = if p.eat("(") {
        p.expect(")")?;
        Vec::new()
    } else {
        p.values()?
    };
    p.expect("->")?;
    let t = p.ty()?;
    p.expect(")")?;
    r.set_values(consume, tokens);
    r.bind(produce.name, alloc::vec![t]);
    Ok(())
}

fn token_ordering_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [consume, produce] = fields::<2>(f, "TokenOrdering", args)?;
    let (tokens, ts) = (v.values(consume)?, v.types(produce)?);
    if tokens.is_empty() && ts.is_empty() {
        return Ok(());
    }
    p.write_str(" ordering(").map_err(io)?;
    if tokens.is_empty() {
        p.write_str("()").map_err(io)?;
    } else {
        p.values(tokens, ", ").map_err(io)?;
    }
    if let Some(t) = ts.first() {
        write!(p, " -> {t}").map_err(io)?;
    }
    p.write_char(')').map_err(io)
}

/// `#gpu.select_object`, the offloading handler of a `gpu.binary` that writes none
fn select_object() -> Attribute<'static> {
    Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed("gpu.select_object"), body: None, params: Vec::new() }), ty: None }
}

/// `custom<OffloadingHandler>($offloadingHandler)` (GPUDialect.cpp): `<#handler>`, nothing for
/// `#gpu.select_object`
fn offloading_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [handler] = at(p, fields::<1>(f, "OffloadingHandler", args))?;
    let a = if p.eat("<") {
        let a = p.attr()?;
        p.expect(">")?;
        a
    } else {
        select_object()
    };
    r.set(handler, a);
    Ok(())
}

fn offloading_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [handler] = fields::<1>(f, "OffloadingHandler", args)?;
    match v.prop(handler)?.as_deref() {
        Some(a) if *a != select_object() => write!(p, "<{a}>").map_err(io),
        _ => Ok(()),
    }
}

/// `custom<TransformMatchDims>($raw, $is_inverted, $is_all)` (MatchInterfaces.cpp): `all`,
/// `except(1, 2)` or `1, 2`
fn match_dims_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [raw, inverted, all] = at(p, fields::<3>(f, "TransformMatchDims", args))?;
    let dense = |values: Vec<Str<'a>>| Attribute::DenseArray { ty: Type::int(64), values: values.into() };
    if p.eat_kw("all") {
        r.set(raw, dense(Vec::new()));
        r.set(all, Attribute::Unit);
        return Ok(());
    }
    let except = p.eat_kw("except");
    if except {
        p.expect("(")?;
        r.set(inverted, Attribute::Unit);
    }
    let mut values = Vec::new();
    loop {
        p.ws();
        let neg = p.eat("-");
        let n: i64 = p.number()?;
        values.push(Str::Owned(format!("{}", if neg { -n } else { n })));
        if !p.eat(",") {
            break;
        }
    }
    if except {
        p.expect(")")?;
    }
    r.set(raw, dense(values));
    Ok(())
}

fn match_dims_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [raw, inverted, all] = fields::<3>(f, "TransformMatchDims", args)?;
    let set = |x: Option<_>| matches!(x.as_deref(), Some(Attribute::Unit));
    if set(v.prop(all)?) {
        return p.write_str("all").map_err(io);
    }
    let inverted = set(v.prop(inverted)?);
    if inverted {
        p.write_str("except(").map_err(io)?;
    }
    match v.prop(raw)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => write!(p, "{}", Sep(values, ", ")).map_err(io)?,
        None => {}
        Some(a) => return Err(Error(format!("`{a}` is no dimension list"))),
    }
    if inverted {
        p.write_char(')').map_err(io)?;
    }
    Ok(())
}

/// `custom<VariableOpTypeOrInitialValue>($var_shape, $type, $initial_value)` (TosaOps.cpp):
/// `= value` typed, else `: tensor<..>`; held as the shape (`?` as `-1`) in an index tensor and
/// the element type
fn tosa_variable_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [shape_f, ty_f, init_f] = at(p, fields::<3>(f, "VariableOpTypeOrInitialValue", args))?;
    let t = if p.eat("=") {
        let a = p.attr()?;
        let t = match &a {
            Attribute::Builtin { ty: Some(t), .. } | Attribute::Int { ty: Some(t), .. } | Attribute::Float { ty: Some(t), .. } | Attribute::Extended { ty: Some(t), .. } => t.clone(),
            _ => return p.err("expected Typed attr"),
        };
        r.set(init_f, a);
        t
    } else {
        p.expect(":")?;
        p.ty()?
    };
    let Some(Some(dims)) = t.shaped().map(|s| s.shape.as_ref()) else { return p.err("expected ranked type") };
    let dims: Vec<i64> = dims.iter().map(|d| match d {
        Dim::Static(n) | Dim::Scalable(n) => *n,
        Dim::Dynamic => -1,
    }).collect();
    let n = dims.len();
    let body = match dims.as_slice() {
        [] => alloc::string::String::new(),
        [d, rest @ ..] if rest.iter().all(|x| x == d) => format!("{d}"),
        ds => format!("[{}]", Sep(ds, ", ")),
    };
    let text = format!("dense<{body}> : tensor<{n}xindex>");
    let shape = match Parser::read(&text, |q| q.attr()) {
        Ok(a) => a.owned(),
        Err(e) => return p.err(format!("{e:?}")),
    };
    r.set(shape_f, shape);
    let elem = t.shaped().map(|s| (*s.elem).clone()).unwrap_or_default();
    r.set(ty_f, Attribute::Type(elem));
    Ok(())
}

fn tosa_variable_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [shape_f, ty_f, init_f] = fields::<3>(f, "VariableOpTypeOrInitialValue", args)?;
    let init = v.prop(init_f)?;
    let typed = matches!(init.as_deref(), Some(Attribute::Builtin { ty: Some(_), .. } | Attribute::Int { ty: Some(_), .. } | Attribute::Float { ty: Some(_), .. } | Attribute::Extended { ty: Some(_), .. }));
    let mut space = false;
    if !typed {
        let bad = || Error("`var_shape` is no index tensor".into());
        let Some(Attribute::Builtin { body, ty: Some(t), .. }) = v.prop(shape_f)?.as_deref().cloned() else { return Err(bad()) };
        let n = match t.shape() {
            Some([Dim::Static(n)]) => usize::try_from(*n).map_err(|_| bad())?,
            _ => return Err(bad()),
        };
        let inner: alloc::string::String = body.chars().filter(|c| !matches!(c, '<' | '>' | '[' | ']')).collect();
        let mut dims: Vec<&str> = inner.split(',').map(str::trim).filter(|d| !d.is_empty()).collect();
        if dims.len() == 1 && n > 1 {
            dims = alloc::vec![dims[0]; n];
        }
        let Some(Attribute::Type(elem)) = v.prop(ty_f)?.as_deref().cloned() else { return Err(Error("`type` is missing".into())) };
        p.write_str(": tensor<").map_err(io)?;
        for d in &dims {
            let d = if *d == "-1" { "?" } else { d };
            write!(p, "{d}x").map_err(io)?;
        }
        write!(p, "{elem}>").map_err(io)?;
        space = true;
    }
    if let Some(a) = init {
        write!(p, "{}= {a}", if space { " " } else { "" }).map_err(io)?;
    }
    Ok(())
}

/// `custom<IteratorHeader>(region, lbs, ubs, steps, types..)` (OpenMPDialect.cpp), after `(`:
/// `%i : t, %j) = (%lb to %ub step %s, ..) {..}`, each variable's type `index` unless written
/// and that of its bounds
fn iterator_header_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [region, lb, ub, step, lb_ty, ub_ty, step_ty] = at(p, fields::<7>(f, "IteratorHeader", args))?;
    let mut ivs = Vec::new();
    loop {
        let name = p.sigil('%')?;
        let ty = if p.eat(":") { p.ty()? } else { Type::Index };
        ivs.push((name, ty));
        if !p.eat(",") {
            break;
        }
    }
    p.expect(")")?;
    p.expect("=")?;
    p.expect("(")?;
    let mut bounds: [Vec<ValueId>; 3] = Default::default();
    loop {
        bounds[0].push(p.value()?);
        p.expect_lit("to")?;
        bounds[1].push(p.value()?);
        p.expect_lit("step")?;
        bounds[2].push(p.value()?);
        if !p.eat(",") {
            break;
        }
    }
    p.expect(")")?;
    if ivs.len() != bounds[0].len() {
        return p.err(format!("mismatch: {} variables but {} ranges", ivs.len(), bounds[0].len()));
    }
    let tys: Vec<Type<'a>> = ivs.iter().map(|(_, t)| t.clone()).collect();
    let body = p.region()?;
    let args = ivs.into_iter().map(|(n, t)| p.new_arg(n, t, None)).collect();
    p.set_entry_args(body, args);
    r.set(region, at(p, crate::op::Content::of(&body))?);
    for ((ops, ty), vs) in [(lb, lb_ty), (ub, ub_ty), (step, step_ty)].into_iter().zip(bounds) {
        r.set_values(ops, vs);
        r.bind(ty.name, tys.clone());
    }
    Ok(())
}

fn iterator_header_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [region, lb, ub, step, ..] = fields::<7>(f, "IteratorHeader", args)?;
    let &[body] = v.regions(region)? else { return Err(Error("custom<IteratorHeader>: one region".into())) };
    let ivs = p.entry_args(body).unwrap_or_default();
    for (i, a) in ivs.iter().enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.value(a.value).map_err(io)?;
        write!(p, " : {}", a.ty).map_err(io)?;
    }
    p.write_str(") = (").map_err(io)?;
    let (lbs, ubs, steps) = (v.values(lb)?, v.values(ub)?, v.values(step)?);
    for (i, ((l, u), s)) in lbs.iter().zip(ubs).zip(steps).enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.value(*l).map_err(io)?;
        p.write_str(" to ").map_err(io)?;
        p.value(*u).map_err(io)?;
        p.write_str(" step ").map_err(io)?;
        p.value(*s).map_err(io)?;
    }
    p.write_str(") ").map_err(io)?;
    p.region(body, false).map_err(io)
}

/// `custom<EmitCGlobalOpTypeAndInitialValue>($type, $initial_value)` (EmitC.cpp): `t`, then
/// ` = value` written without its type: that of `t`, a tensor of an `!emitc.array`'s
fn emitc_global_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ty_attr, initial] = at(p, fields::<2>(f, "EmitCGlobalOpTypeAndInitialValue", args))?;
    let t = p.ty()?;
    if p.eat("=") {
        let implied = match &t {
            Type::Extended(e) if e.name == "emitc.array" => {
                let text = format!("tensor<{}>", e.inner().unwrap_or(""));
                match Parser::read(&text, |q| q.ty()) {
                    Ok(t) => t.owned(),
                    Err(e) => return p.err(format!("{e:?}")),
                }
            }
            t => t.clone(),
        };
        let a = match p.attr()? {
            Attribute::Builtin { name, body, ty: None } => Attribute::Builtin { name, body, ty: Some(implied) },
            Attribute::Int { lit, ty: None } => Attribute::Int { lit, ty: Some(implied) },
            Attribute::Float { lit, ty: None } => Attribute::Float { lit, ty: Some(implied) },
            a => a,
        };
        r.set(initial, a);
    }
    r.set(ty_attr, Attribute::Type(t));
    Ok(())
}

fn emitc_global_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ty_attr, initial] = fields::<2>(f, "EmitCGlobalOpTypeAndInitialValue", args)?;
    match v.prop(ty_attr)?.as_deref() {
        Some(Attribute::Type(t)) => write!(p, "{t}").map_err(io)?,
        _ => return Err(Error("custom<EmitCGlobalOpTypeAndInitialValue>: a type".into())),
    }
    match v.prop(initial)?.as_deref() {
        None => Ok(()),
        Some(a) => write!(p, " = {}", crate::print::Untyped(a)).map_err(io),
    }
}

/// `custom<DependVarList>(vars, types, kinds, iterated, types, kinds)` (OpenMPDialect.cpp):
/// `kind -> %v : t, ..`, a `!omp.iterated` one among the iterated
fn depend_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [vars, tys, kinds, it_vars, it_tys, it_kinds] = at(p, fields::<6>(f, "DependVarList", args))?;
    let mut out: [(Vec<ValueId>, Vec<Type<'a>>, Vec<Attribute<'a>>); 2] = Default::default();
    loop {
        let kw = p.ident()?;
        p.expect("->")?;
        let v = p.value()?;
        p.expect(":")?;
        let t = p.ty()?;
        let kind = match Parser::read(&format!("#omp<clause_task_depend({kw})>"), |q| q.attr()) {
            Ok(a) => a.owned(),
            Err(e) => return p.err(format!("{e:?}")),
        };
        let o = &mut out[usize::from(matches!(&t, Type::Extended(e) if e.name == "omp.iterated"))];
        o.0.push(v);
        o.1.push(t);
        o.2.push(kind);
        if !p.eat(",") {
            break;
        }
    }
    let [(vs, ts, ks), (ivs, its, iks)] = out;
    r.set_values(vars, vs);
    r.bind(tys.name, ts);
    r.set(kinds, Attribute::Array(ks));
    r.set_values(it_vars, ivs);
    r.bind(it_tys.name, its);
    r.set(it_kinds, Attribute::Array(iks));
    Ok(())
}

fn depend_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [vars, tys, kinds, it_vars, it_tys, it_kinds] = fields::<6>(f, "DependVarList", args)?;
    let mut first = true;
    for (vars, tys, kinds) in [(vars, tys, kinds), (it_vars, it_tys, it_kinds)] {
        let (vs, ts) = (v.values(vars)?, v.types(tys)?);
        let ks = match v.prop(kinds)?.as_deref() {
            Some(Attribute::Array(ks)) => ks.clone(),
            _ => Vec::new(),
        };
        if ks.len() != vs.len() {
            return Err(Error("custom<DependVarList>: as many kinds as variables".into()));
        }
        for ((x, t), k) in vs.iter().zip(ts).zip(&ks) {
            let k = alloc::format!("{k}");
            let kw = k.split_once('(').and_then(|(_, r)| r.split_once(')')).map(|(w, _)| w).ok_or_else(|| Error(format!("`{k}` is no depend kind")))?;
            if !first {
                p.write_str(", ").map_err(io)?;
            }
            first = false;
            write!(p, "{kw} -> ").map_err(io)?;
            p.value(*x).map_err(io)?;
            write!(p, " : {t}").map_err(io)?;
        }
    }
    Ok(())
}

/// `^bb(%a, %b : t, u)`, the parenthesized part optional
fn switch_dest<'a>(p: &mut Parser<'a, '_>) -> R<(crate::BlockId, Vec<ValueId>, Vec<Type<'a>>)> {
    let b = p.successor()?;
    if !p.eat("(") {
        return Ok((b, Vec::new(), Vec::new()));
    }
    let vs = p.values()?;
    p.expect(":")?;
    let ts = p.types()?;
    p.expect(")")?;
    Ok((b, vs, ts))
}

fn print_switch_dest(p: &mut Printer<'_, '_>, b: crate::BlockId, vs: &[ValueId], ts: &[Type<'_>]) -> Result<(), Error> {
    p.successor(b).map_err(io)?;
    if !vs.is_empty() {
        p.write_char('(').map_err(io)?;
        p.values(vs, ", ").map_err(io)?;
        write!(p, " : {})", Sep(ts, ", ")).map_err(io)?;
    }
    Ok(())
}

/// The width of integer type `t`
fn int_width(t: &Type<'_>) -> u32 {
    match t {
        Type::Integer { width, .. } => *width,
        _ => 64,
    }
}

/// `dense<..> : vector<Nxt>` of case values `vs`, signed as `t` wide
fn switch_dense<'a>(vs: &[i128], t: &Type<'a>) -> Attribute<'a> {
    let w = int_width(t);
    let vs: Vec<i128> = vs.iter().map(|v| if w >= 128 { *v } else {
        let m = v.rem_euclid(1i128 << w);
        if m >= 1i128 << (w - 1) { m - (1i128 << w) } else { m }
    }).collect();
    let body = match vs.as_slice() {
        [first, rest @ ..] if rest.iter().all(|v| v == first) => format!("<{first}>"),
        _ => format!("<[{}]>", Sep(&vs, ", ")),
    };
    let n = i64::try_from(vs.len()).unwrap_or(i64::MAX);
    let ty = Type::Shaped(alloc::boxed::Box::new(crate::ir::Shaped { kind: crate::ir::ShapedKind::Vector, shape: Some(alloc::vec![Dim::Static(n)]), elem: alloc::boxed::Box::new(t.clone()), extras: Vec::new() }));
    Attribute::Builtin { name: Str::Borrowed("dense"), body: Str::Owned(body), ty: Some(ty) }
}

/// The case values of `dense<..> : vector<N x t>`
fn switch_values(a: Option<&Attribute<'_>>) -> Result<Vec<i128>, Error> {
    let bad = || Error("custom<SwitchOpCases>: case values no dense vector".into());
    let Some(a) = a else { return Ok(Vec::new()) };
    let Attribute::Builtin { name, body, ty: Some(t) } = a else { return Err(bad()) };
    let (true, Some([Dim::Static(n)])) = (name == "dense", t.shape()) else { return Err(bad()) };
    let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).ok_or_else(bad)?;
    let numbers: Vec<i128> = body.trim_matches(['[', ']']).split(',').map(str::trim).filter(|v| !v.is_empty()).map(|v| v.parse().map_err(|_| bad())).collect::<Result<_, _>>()?;
    match numbers[..] {
        [v] if !body.starts_with('[') => Ok(alloc::vec![v; usize::try_from(*n).map_err(|_| bad())?]),
        _ => Ok(numbers),
    }
}

/// `custom<SwitchOpCases>`: LLVM's (LLVMDialect.cpp; flag type, values, destinations, operands,
/// types) `[` then a case a line `v: ^bb(..)`, `]`; SPIR-V's (SPIRVOpDefinition.cpp; flag type,
/// default, its operands and types, then the cases') `default: ^bb, v: ^bb(..)` a line each
fn switch_cases_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let spirv = args.len() == 8;
    let (flag, default, values, dests, ops, tys) = if spirv {
        let [flag, d, dops, dtys, values, dests, ops, tys] = at(p, fields::<8>(f, "SwitchOpCases", args))?;
        (flag, Some((d, dops, dtys)), values, dests, ops, tys)
    } else {
        let [flag, values, dests, ops, tys] = at(p, fields::<5>(f, "SwitchOpCases", args))?;
        (flag, None, values, dests, ops, tys)
    };
    let flag_ty = r.bound(flag.name).and_then(|t| t.first()).cloned().unwrap_or(Type::int(64));
    if !matches!(flag_ty, Type::Integer { .. }) {
        return p.err(format!("expected builtin.integer, but found '{flag_ty}'"));
    }
    let sizes = at(p, group_sizes(f, ops))?;
    let mut blocks = Vec::new();
    if let Some((d, dops, dtys)) = default {
        p.expect_lit("default")?;
        p.expect(":")?;
        let (b, vs, ts) = switch_dest(p)?;
        r.set(d, at(p, crate::op::Content::of(&b))?);
        r.set_values(dops, vs);
        r.bind(dtys.name, ts);
    } else {
        p.expect("[")?;
    }
    let (mut vals, mut vs, mut ts, mut counts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let more = |p: &mut Parser<'a, '_>, first: bool| if spirv || !first { p.eat(",") } else { !p.at(b']') };
    let mut first = true;
    while more(p, first) {
        first = false;
        p.ws();
        let neg = p.eat("-");
        let n: i128 = p.number()?;
        vals.push(if neg { -n } else { n });
        p.expect(":")?;
        let (b, group, types) = switch_dest(p)?;
        blocks.push(b);
        counts.push(Str::Owned(group.len().to_string()));
        vs.extend(group);
        ts.extend(types);
    }
    if !spirv {
        p.expect("]")?;
    }
    if !vals.is_empty() {
        r.set(values, switch_dense(&vals, &flag_ty));
    }
    at(p, r.set_successors(dests, &blocks))?;
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(sizes, Attribute::DenseArray { ty: Type::int(32), values: counts.into() });
    Ok(())
}

fn switch_cases_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let spirv = args.len() == 8;
    let (flag, default, values, dests, ops, tys) = if spirv {
        let [flag, d, dops, dtys, values, dests, ops, tys] = fields::<8>(f, "SwitchOpCases", args)?;
        (flag, Some((d, dops, dtys)), values, dests, ops, tys)
    } else {
        let [flag, values, dests, ops, tys] = fields::<5>(f, "SwitchOpCases", args)?;
        (flag, None, values, dests, ops, tys)
    };
    let w = v.types(flag)?.first().map_or(64, int_width);
    let sizes: Vec<usize> = match v.prop(group_sizes(f, ops)?)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|n| n.parse().map_err(|_| Error(format!("`{n}` is no size")))).collect::<Result<_, _>>()?,
        _ => Vec::new(),
    };
    let vals = switch_values(v.prop(values)?.as_deref())?;
    let (blocks, vs, ts) = (v.successors(dests)?, v.values(ops)?, v.types(tys)?);
    if vals.len() != blocks.len() || sizes.len() != blocks.len() {
        return Err(Error("custom<SwitchOpCases>: as many values as destinations".into()));
    }
    if let Some((d, dops, dtys)) = default {
        let &[b] = v.successors(d)? else { return Err(Error("custom<SwitchOpCases>: one default".into())) };
        p.write_str("  default: ").map_err(io)?;
        print_switch_dest(p, b, v.values(dops)?, v.types(dtys)?)?;
    } else {
        p.write_char('[').map_err(io)?;
        p.nl().map_err(io)?;
    }
    let mut at = 0;
    for (i, ((val, &b), n)) in vals.iter().zip(blocks).zip(&sizes).enumerate() {
        if spirv || i > 0 {
            p.write_char(',').map_err(io)?;
            p.nl().map_err(io)?;
        }
        // LLVM's signed, SPIR-V's the unsigned of the width
        let shown = if spirv && w < 128 { val.rem_euclid(1i128 << w) } else { *val };
        write!(p, "  {shown}: ").map_err(io)?;
        let (group, types) = (vs.get(at..at + n).unwrap_or_default(), ts.get(at..at + n).unwrap_or_default());
        print_switch_dest(p, b, group, types)?;
        at += n;
    }
    if spirv || !blocks.is_empty() {
        p.nl().map_err(io)?;
    }
    if !spirv {
        p.write_char(']').map_err(io)?;
    }
    Ok(())
}

/// The fields the type arguments of a directive name, each a type variable
fn type_fields<'f>(f: &'f Format<'_>, args: &[Elem<'_>]) -> Result<Vec<&'f Field>, Error> {
    args.iter().map(|a| f.type_var(elem_named(a)?)).collect()
}

/// `custom<MultitileSizesTypes>`, `custom<ContinuousTileSizeTypes>` (LinalgTransformOps.cpp):
/// `(target) -> t`, every type but the first `t`
fn one_to_all_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let fs = at(p, type_fields(f, args))?;
    let Some((target, rest)) = fs.split_first() else { return p.err("a directive of types takes one at least") };
    let Type::Function(ft) = p.ty()? else { return p.err("expects a trailing functional type with one argument and one result") };
    let ([a], [res]) = (&ft.inputs[..], &ft.results[..]) else { return p.err("expects a trailing functional type with one argument and one result") };
    r.bind(target.name, alloc::vec![a.clone()]);
    for t in rest {
        r.bind(t.name, alloc::vec![res.clone()]);
    }
    Ok(())
}

fn one_to_all_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let fs = type_fields(f, args)?;
    let (Some(target), Some(first)) = (fs.first(), fs.get(1)) else { return Err(Error("a directive of two types at least".into())) };
    let ([a], [res]) = (v.types(target)?, v.types(first)?) else { return Err(Error("one type each".into())) };
    match res {
        Type::Function(_) => write!(p, "({a}) -> ({res})"),
        _ => write!(p, "({a}) -> {res}"),
    }
    .map_err(io)
}

/// `custom<OpBundles>($operands, type($operands), $tags)` (LLVMDialect.cpp): `["tag"(%a : t),
/// "other"()]`, nothing for no bundles
fn bundles_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [ops, tys, tags_f] = at(p, fields::<3>(f, "OpBundles", args))?;
    let sizes_f = at(p, group_sizes(f, ops))?;
    if !p.eat("[") {
        r.set(sizes_f, Attribute::DenseArray { ty: Type::int(32), values: alloc::boxed::Box::new([]) });
        return Ok(());
    }
    let (mut vs, mut ts, mut sizes, mut tags) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // `[]`: no tags, as MLIR's parser has it
    if p.eat("]") {
        r.set_values(ops, Vec::new());
        r.bind(tys.name, Vec::new());
        r.set(sizes_f, Attribute::DenseArray { ty: Type::int(32), values: alloc::boxed::Box::new([]) });
        return Ok(());
    }
    {
        loop {
            p.ws();
            if !p.at(b'"') {
                return p.err("expect operand bundle tag");
            }
            let tag = p.string()?;
            p.expect("(")?;
            let (group, types) = if p.eat(")") {
                (Vec::new(), Vec::new())
            } else {
                let group = p.values()?;
                p.expect(":")?;
                let types = p.types()?;
                p.expect(")")?;
                (group, types)
            };
            if group.len() != types.len() {
                return p.err("operand bundle: as many types as operands");
            }
            sizes.push(Str::Owned(group.len().to_string()));
            tags.push(Attribute::Str { lit: tag.into(), ty: None });
            vs.extend(group);
            ts.extend(types);
            if !p.eat(",") {
                break;
            }
        }
        p.expect("]")?;
    }
    r.set_values(ops, vs);
    r.bind(tys.name, ts);
    r.set(sizes_f, Attribute::DenseArray { ty: Type::int(32), values: sizes.into() });
    r.set(tags_f, Attribute::Array(tags));
    Ok(())
}

fn bundles_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [ops, tys, tags_f] = fields::<3>(f, "OpBundles", args)?;
    let sizes: Vec<usize> = match v.prop(group_sizes(f, ops)?)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.iter().map(|n| n.parse().map_err(|_| Error(format!("`{n}` is no size")))).collect::<Result<_, _>>()?,
        _ => Vec::new(),
    };
    if sizes.is_empty() {
        return Ok(());
    }
    let tags = match v.prop(tags_f)?.as_deref() {
        Some(Attribute::Array(ts)) => ts.clone(),
        _ => return Err(Error("custom<OpBundles>: the tags missing".into())),
    };
    if tags.len() != sizes.len() {
        return Err(Error("custom<OpBundles>: as many tags as bundles".into()));
    }
    let (vs, ts) = (v.values(ops)?, v.types(tys)?);
    p.write_char('[').map_err(io)?;
    let mut at = 0;
    for (i, (tag, n)) in tags.iter().zip(&sizes).enumerate() {
        let Attribute::Str { lit, .. } = tag else { return Err(Error(format!("`{tag}` is no bundle tag"))) };
        write!(p, "{}\"{lit}\"(", if i > 0 { ", " } else { "" }).map_err(io)?;
        if *n > 0 {
            let (group, types) = (vs.get(at..at + n).unwrap_or_default(), ts.get(at..at + n).unwrap_or_default());
            p.values(group, ", ").map_err(io)?;
            write!(p, " : {}", Sep(types, ", ")).map_err(io)?;
        }
        p.write_char(')').map_err(io)?;
        at += n;
    }
    p.write_char(']').map_err(io)
}

fn bundles_ahead(_: &Format<'_>, _: &[Elem<'_>], p: &mut Parser<'_, '_>) -> bool {
    p.at(b'[')
}

/// `custom<ImageOperands>($image_operands)` (SPIRVOpDefinition.cpp): `["Bias|Lod"]`, nothing for
/// none
fn image_operands_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "ImageOperands", args))?;
    if !p.eat("[") {
        return Ok(());
    }
    let case = p.string()?;
    p.expect("]")?;
    let case: alloc::string::String = case.split('|').map(str::trim).collect::<Vec<_>>().join("|");
    match Parser::read(&format!("#spirv.image_operands<{case}>"), |q| q.attr()) {
        Ok(a) => r.set(field, a.owned()),
        Err(e) => return p.err(format!("{e:?}")),
    }
    Ok(())
}

fn image_operands_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "ImageOperands", args)?;
    match v.prop(field)?.as_deref() {
        None => Ok(()),
        Some(Attribute::Extended { ext, .. }) if let Some(case) = ext.inner() => write!(p, "[\"{case}\"]").map_err(io),
        Some(a) => Err(Error(format!("`{a}` is no image operands"))),
    }
}

/// `custom<ForeachMatchSymbols>($matchers, $actions)` (TransformOps.cpp): `@matcher -> @action`
/// pairs, `,` between, each on a line of its own indented twice
fn foreach_match_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [matchers, actions] = at(p, fields::<2>(f, "ForeachMatchSymbols", args))?;
    let (mut ms, mut as_) = (Vec::new(), Vec::new());
    loop {
        ms.push(Attribute::SymbolRef(alloc::vec![p.symbol()?.into()]));
        p.expect("->")?;
        as_.push(Attribute::SymbolRef(alloc::vec![p.symbol()?.into()]));
        if !p.eat(",") {
            break;
        }
    }
    r.set(matchers, Attribute::Array(ms));
    r.set(actions, Attribute::Array(as_));
    Ok(())
}

fn foreach_match_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [matchers, actions] = fields::<2>(f, "ForeachMatchSymbols", args)?;
    let (ms, as_) = (v.prop(matchers)?, v.prop(actions)?);
    let (Some(Attribute::Array(ms)), Some(Attribute::Array(as_))) = (ms.as_deref(), as_.as_deref()) else {
        return Err(Error("custom<ForeachMatchSymbols>: two arrays".into()));
    };
    if ms.len() != as_.len() {
        return Err(Error("custom<ForeachMatchSymbols>: as many actions as matchers".into()));
    }
    p.nested(|p| {
        p.nested(|p| {
            for (i, (m, a)) in ms.iter().zip(as_).enumerate() {
                p.nl()?;
                write!(p, "{m} -> {a}")?;
                if i + 1 < ms.len() {
                    p.write_str(", ")?;
                }
            }
            Ok(())
        })
    })
    .map_err(io)
}

/// `custom<SwitchCases>($cases, $caseRegions)` (SCF.cpp, EmitC.cpp): `case 2 { .. }`, each on a
/// line of its own
fn case_regions_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [cases, regions] = at(p, fields::<2>(f, "SwitchCases", args))?;
    let (mut values, mut rs) = (Vec::new(), Vec::new());
    while p.eat_kw("case") {
        let n: i128 = {
            let neg = p.eat("-");
            let n: i128 = p.number()?;
            if neg { -n } else { n }
        };
        values.push(Str::Owned(format!("{n}")));
        rs.push(p.region()?);
    }
    r.set(cases, Attribute::DenseArray { ty: Type::int(64), values: values.into() });
    at(p, r.set_regions(regions, &rs))
}

fn case_regions_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [cases, regions] = fields::<2>(f, "SwitchCases", args)?;
    let values = match v.prop(cases)?.as_deref() {
        Some(Attribute::DenseArray { values, .. }) => values.to_vec(),
        _ => Vec::new(),
    };
    let rs = v.regions(regions)?;
    if values.len() != rs.len() {
        return Err(Error("custom<SwitchCases>: a value for each case region".into()));
    }
    for (n, r) in values.iter().zip(rs) {
        p.nl().map_err(io)?;
        write!(p, "case {n} ").map_err(io)?;
        p.region(*r, false).map_err(io)?;
    }
    Ok(())
}

/// `custom<AlternativesOpSelectedRegion>($attr, $param)` (TuneExtensionOps.cpp): an index or a
/// param operand
fn selected_region_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [attr, param] = at(p, fields::<2>(f, "AlternativesOpSelectedRegion", args))?;
    p.ws();
    if p.at(b'%') {
        let v = p.value()?;
        r.set_values(param, alloc::vec![v]);
        return Ok(());
    }
    if !p.peek().is_some_and(|c| c.is_ascii_digit()) {
        return p.err("expected either an integer attribute or a transform.param operand");
    }
    let n: u64 = p.number()?;
    r.set(attr, Attribute::Int { lit: Str::Owned(format!("{n}")), ty: Some(Type::Index) });
    r.set_values(param, Vec::new());
    Ok(())
}

fn selected_region_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [attr, param] = fields::<2>(f, "AlternativesOpSelectedRegion", args)?;
    if let Some(a) = v.prop(attr)?.as_deref() {
        write!(p, "{}", a.int()?).map_err(io)?;
    }
    if let &[x] = v.values(param)? {
        p.value(x).map_err(io)?;
    }
    Ok(())
}

fn selected_region_ahead(_: &Format<'_>, _: &[Elem<'_>], p: &mut Parser<'_, '_>) -> bool {
    p.ws();
    p.at(b'%') || p.peek().is_some_and(|c| c.is_ascii_digit())
}

/// `custom<HeapAllocClause>($in_type, $typeparams, type($typeparams), $shape, type($shape))`
/// (OpenMPDialect.cpp): `t(%p : u), %d0, %d1`, the shape's types `index`
fn heap_alloc_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [in_type, params, params_ty, shape, shape_ty] = at(p, fields::<5>(f, "HeapAllocClause", args))?;
    r.set(in_type, Attribute::Type(p.ty()?));
    let (mut ps, mut pts) = (Vec::new(), Vec::new());
    if p.eat("(") {
        ps = p.values()?;
        p.expect(":")?;
        pts = p.types()?;
        p.expect(")")?;
    }
    let mut dims = Vec::new();
    if p.eat(",") {
        dims = p.values()?;
        if dims.is_empty() {
            return p.err("expected SSA operand");
        }
    }
    r.set_values(params, ps);
    r.bind(params_ty.name, pts);
    r.bind(shape_ty.name, dims.iter().map(|_| Type::Index).collect());
    r.set_values(shape, dims);
    Ok(())
}

fn heap_alloc_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [in_type, params, params_ty, shape, _] = fields::<5>(f, "HeapAllocClause", args)?;
    match v.prop(in_type)?.as_deref() {
        Some(Attribute::Type(t)) => write!(p, "{t}").map_err(io)?,
        _ => return Err(Error("custom<HeapAllocClause>: a type".into())),
    }
    let ps = v.values(params)?;
    if !ps.is_empty() {
        p.write_char('(').map_err(io)?;
        p.values(ps, ", ").map_err(io)?;
        write!(p, " : {})", Sep(v.types(params_ty)?, ", ")).map_err(io)?;
    }
    for d in v.values(shape)? {
        p.write_str(", ").map_err(io)?;
        p.value(*d).map_err(io)?;
    }
    Ok(())
}

/// `custom<AttributesOp>($attributeValues, $attributeValueNames)` (IRDL.cpp): `{"a" = %v, ..}`,
/// nothing where there are none
fn irdl_attributes_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [values, names] = at(p, fields::<2>(f, "AttributesOp", args))?;
    let (mut vs, mut ns) = (Vec::new(), Vec::new());
    if p.at(b'{') {
        p.expect("{")?;
        loop {
            ns.push(p.attr()?);
            p.expect("=")?;
            vs.push(p.value()?);
            if !p.eat(",") {
                break;
            }
        }
        p.expect("}")?;
    }
    r.set_values(values, vs);
    r.set(names, Attribute::Array(ns));
    Ok(())
}

fn irdl_attributes_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [values, names] = fields::<2>(f, "AttributesOp", args)?;
    let ns = match v.prop(names)?.as_deref() {
        Some(Attribute::Array(xs)) => xs.to_vec(),
        _ => Vec::new(),
    };
    if ns.is_empty() {
        return Ok(());
    }
    let vs = v.values(values)?;
    if vs.len() != ns.len() {
        return Err(Error("custom<AttributesOp>: a value for each name".into()));
    }
    p.write_char('{').map_err(io)?;
    for (i, (n, x)) in ns.iter().zip(vs).enumerate() {
        if i > 0 {
            p.write_str(", ").map_err(io)?;
        }
        write!(p, "{n} = ").map_err(io)?;
        p.value(*x).map_err(io)?;
    }
    p.write_char('}').map_err(io)
}

// ---- dialects/hand.rs ----

pub type ParseFn = for<'a> fn(&mut Parser<'a, '_>) -> R<Operation<'a>>;

pub type PrintFn = fn(&Operation<'_>, &mut Printer<'_, '_>) -> Option<fmt::Result>;

/// The template of the generated struct, read and printed by `parse` and `print`
#[inline]
pub fn by_hand(generated: Template, parse: ParseFn, print: PrintFn) -> Template {
    Template { custom: true, parse, print, format: || None, ..generated }
}

/// The property `name` of `op`
pub fn prop<'o, 'a>(op: &'o Operation<'a>, name: &str) -> Option<&'o Attribute<'a>> {
    match &op.properties {
        Some(Attribute::Dict(d)) => d.iter().find(|a| a.name == name).and_then(|a| a.value.as_ref()),
        _ => None,
    }
}

/// The integer attribute `a` as MLIR prints an `APInt` of `width` bits in a value's name: signed,
/// in decimal (`-1` for `0xFF : i8`); `None` where `a` is no integer
pub fn asm_int(a: &Attribute<'_>, width: u32) -> Option<String> {
    let Attribute::Int { lit, .. } = a else { return None };
    let lit = lit.trim();
    if width == 0 || width > 128 {
        return Some(String::from(lit));
    }
    let (neg, digits) = match lit.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, lit),
    };
    let bits = match digits.strip_prefix("0x").or_else(|| digits.strip_prefix("0X")) {
        Some(h) => u128::from_str_radix(h, 16).ok()?,
        None => digits.parse::<u128>().ok()?,
    };
    let bits = if neg { bits.wrapping_neg() } else { bits };
    Some(format!("{}", crate::ApInt::from_bits(width, bits).signed()))
}

/// The leaf of the symbol reference `a` (`@a::@b` → `b`)
pub fn asm_leaf(a: &Attribute<'_>) -> Option<String> {
    match a {
        Attribute::SymbolRef(path) => path.last().map(|s| String::from(&**s)),
        _ => None,
    }
}

/// The sizes of `op`'s operand groups (its `operandSegmentSizes`), where it has them
pub fn operand_segments(op: &Operation<'_>) -> Option<Vec<usize>> {
    match prop(op, "operandSegmentSizes")? {
        Attribute::DenseArray { values, .. } => values.iter().map(|v| v.trim().parse().ok()).collect(),
        _ => None,
    }
}

/// Whether `op` has the property `name`, a unit one too
pub fn has_prop(op: &Operation<'_>, name: &str) -> bool {
    matches!(&op.properties, Some(Attribute::Dict(d)) if d.iter().any(|a| a.name == name))
}

/// The properties and attributes of `op` but those of `elide`, by name, as MLIR prints them
/// in one dictionary
pub fn visible<'a>(op: &Operation<'a>, elide: &[&str]) -> Vec<NamedAttr<'a>> {
    let props = match &op.properties {
        Some(Attribute::Dict(d)) => d.as_slice(),
        _ => &[],
    };
    let mut all: Vec<NamedAttr<'a>> = props.iter().chain(&op.attributes).filter(|a| !elide.contains(&&*a.name)).cloned().collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// `props` with the inherent attributes of `dict` and the defaults of those left out, and the
/// rest of `dict`
pub fn split<'a>(p: &Parser<'a, '_>, name: &str, mut props: Vec<NamedAttr<'a>>, dict: Vec<NamedAttr<'a>>) -> (Option<Attribute<'a>>, Vec<NamedAttr<'a>>) {
    let spec = p.opt().spec(name);
    let inherent = |n: &str| spec.is_some_and(|s| s.is_inherent(n));
    let mut attrs = Vec::new();
    for a in dict {
        if inherent(&a.name) { props.push(a) } else { attrs.push(a) }
    }
    // the properties of a default the text leaves out, as MLIR's parser sets them
    if let Some(t) = p.opt().template(name) {
        for d in (t.defaults)() {
            if !props.iter().any(|a| a.name == d.name) {
                props.push(d);
            }
        }
    }
    props.sort_by(|a, b| a.name.cmp(&b.name));
    ((!props.is_empty()).then_some(Attribute::Dict(props)), attrs)
}

#[inline]
pub fn named<'a>(name: &str, value: Attribute<'a>) -> NamedAttr<'a> {
    NamedAttr { name: Str::Owned(name.into()), value: (value != Attribute::Unit).then_some(value) }
}

/// Values `%a, %b` as long as one comes
#[inline]
pub fn values<'a>(p: &mut Parser<'a, '_>) -> R<Vec<ValueId>> {
    p.values()
}

/// Types `t, u` as long as one comes
#[inline]
pub fn types<'a>(p: &mut Parser<'a, '_>) -> R<Vec<Type<'a>>> {
    p.types()
}

/// Result types as MLIR writes them after `->`: one bare, else in parentheses
#[inline]
pub fn result_types<'a>(p: &mut Parser<'a, '_>) -> R<Vec<Type<'a>>> {
    p.arrow_types()
}

/// Result types as MLIR writes them after `->`
#[inline]
pub fn write_results(p: &mut Printer<'_, '_>, ts: &[Type<'_>]) -> fmt::Result {
    p.arrow_types(ts)
}

/// `%x = %v, ...`: the names of the region's arguments, and the values bound to them
#[inline]
pub fn bindings<'a>(p: &mut Parser<'a, '_>) -> R<(Vec<String>, Vec<ValueId>)> {
    p.bindings()
}

/// `%x = %v, ...` of the arguments of `r`'s entry block and `values`
#[inline]
pub fn write_bindings(p: &mut Printer<'_, '_>, r: crate::RegionId, values: &[ValueId]) -> Option<fmt::Result> {
    p.bindings(r, values)
}

/// The entry block of `r` gets arguments named `names` of `types` where it has none
#[inline]
pub fn bind_entry<'a>(p: &mut Parser<'a, '_>, r: crate::RegionId, names: Vec<String>, types: &[Type<'a>]) {
    p.bind_entry(r, names, types);
}

/// Whether `r`'s entry block has arguments
#[inline]
pub fn entry_has_args(p: &Printer<'_, '_>, r: crate::RegionId) -> bool {
    p.entry_has_args(r)
}

/// The properties of a function-like op its signature stands for
pub const FUNC_PROPS: [&str; 5] = ["sym_name", "function_type", "sym_visibility", "arg_attrs", "res_attrs"];

/// What a function-like op reads before its body and after its signature: the words, like
/// `attributes {...}`, of an op that has more than func.func
pub type FuncExtra<'a, 'p> = &'p mut dyn FnMut(&mut Parser<'a, '_>) -> R<Vec<NamedAttr<'a>>>;

/// `[private] @f(%a: t {attrs}, ...) [-> (t {attrs}, ...)] [attributes {...}] [{ body }]` of
/// MLIR's function interface, as the op `name`; `words` are the unit properties written
/// before the symbol, and `extra` reads what comes between the signature and the body
pub fn parse_func<'a>(p: &mut Parser<'a, '_>, name: &str, ns: Option<&'static str>, words: &[&str], extra: FuncExtra<'a, '_>) -> R<Operation<'a>> {
    parse_func_as(p, name, ns, words, extra, true)
}

/// [`parse_func`]; without `keyword` the visibility is no word before the symbol but an attribute
/// like any (as `spirv.func` reads it)
pub fn parse_func_as<'a>(p: &mut Parser<'a, '_>, name: &str, ns: Option<&'static str>, words: &[&str], extra: FuncExtra<'a, '_>, keyword: bool) -> R<Operation<'a>> {
    let visibility = if keyword { ["private", "public", "nested"].into_iter().find(|v| p.eat_kw(v)) } else { None };
    let units: Vec<NamedAttr<'a>> = words.iter().filter(|w| p.eat_kw(w)).map(|w| NamedAttr { name: Str::Owned((*w).into()), value: None }).collect();
    let sym_name = p.sym_name()?;
    p.expect("(")?;
    let entries = p.list(")", |p| {
        let start = p.here();
        let named = if p.at(b'%') {
            let name = p.sigil('%')?;
            p.expect(":")?;
            Some(name)
        } else {
            None
        };
        let ty = p.ty()?;
        let attrs = p.opt_dict()?;
        let loc = p.opt_loc()?;
        let loc = p.loc_or_file(loc, start);
        Ok((named.map(|name| (name, loc)), ty, attrs))
    })?;
    let results = if !p.eat("->") {
        Vec::new()
    } else if p.eat("(") {
        p.list(")", |p| Ok((p.ty()?, p.opt_dict()?)))?
    } else {
        alloc::vec![(p.ty()?, Vec::new())]
    };
    let mut props = extra(p)?;
    props.extend(units);
    let dict = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
    if let Some(a) = dict.iter().find(|a| keyword && ["sym_name", "sym_visibility", "function_type"].contains(&&*a.name)) {
        return p.err(alloc::format!("'{}' is an inferred attribute and should not be specified in the explicit attribute dictionary", a.name));
    }
    if entries.iter().any(|(a, ..)| a.is_some()) && entries.iter().any(|(a, ..)| a.is_none()) {
        return p.err("expected SSA identifier");
    }
    let body = if p.at(b'{') { p.region_in(ns)? } else { p.empty_region() };
    let (mut args, mut inputs, mut arg_dicts) = (Vec::new(), Vec::new(), Vec::new());
    for (arg, ty, d) in entries {
        if let Some((n, loc)) = arg {
            args.push(p.new_arg(n, ty.clone(), loc));
        }
        inputs.push(ty);
        arg_dicts.push(d);
    }
    if !args.is_empty() || inputs.is_empty() {
        p.set_entry(body, args);
    }
    let (results, res_dicts): (Vec<_>, Vec<_>) = results.into_iter().unzip();
    props.push(named("sym_name", Attribute::str(&sym_name)));
    props.push(named("function_type", Attribute::Type(Type::Function(alloc::boxed::Box::new(crate::FunctionType { inputs, results })))));
    // with the dictionary: a property where the op has one, else discardable
    let mut dict = dict;
    if let Some(v) = visibility {
        dict.push(named("sym_visibility", Attribute::str(v)));
    }
    if let Some(a) = Attribute::dicts(arg_dicts) {
        props.push(named("arg_attrs", a));
    }
    if let Some(a) = Attribute::dicts(res_dicts) {
        props.push(named("res_attrs", a));
    }
    let (properties, attributes) = split(p, name, props, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: Str::Owned(name.into()), properties, attributes, regions: alloc::vec![body], loc, ..Operation::default() })
}

/// The string of the string attribute `a`
pub fn str_of<'o>(a: &'o Attribute<'_>) -> Option<&'o str> {
    match a {
        Attribute::Str { lit, ty: None } => Some(lit),
        _ => None,
    }
}

/// A function-like op as [`parse_func`] reads it; `extra` writes what comes between the
/// signature and `attributes`, and `elide` names what it wrote
pub fn print_func(op: &Operation<'_>, p: &mut Printer<'_, '_>, ns: Option<&'static str>, words: &[&str], elide: &[&str], extra: &dyn Fn(&mut Printer<'_, '_>) -> fmt::Result) -> Option<fmt::Result> {
    print_func_as(op, p, ns, words, elide, extra, true)
}

/// [`print_func`]; without `keyword` the visibility is written among the attributes
pub fn print_func_as(op: &Operation<'_>, p: &mut Printer<'_, '_>, ns: Option<&'static str>, words: &[&str], elide: &[&str], extra: &dyn Fn(&mut Printer<'_, '_>) -> fmt::Result, keyword: bool) -> Option<fmt::Result> {
    let [body] = op.regions.as_slice() else { return None };
    if !op.operands.is_empty() || !op.ty.results.is_empty() || !op.successors.is_empty() {
        return None;
    }
    let Attribute::Type(Type::Function(ty)) = prop(op, "function_type")? else { return None };
    let sym_name = str_of(prop(op, "sym_name")?)?;
    // a property of most, a discardable attribute of the ops that have no such property
    let visibility = match prop(op, "sym_visibility").or_else(|| op.attributes.iter().find(|a| a.name == "sym_visibility").and_then(|a| a.value.as_ref())) {
        Some(v) if keyword => Some(str_of(v)?),
        _ => None,
    };
    let args = p.entry_args(*body).unwrap_or_default();
    if !args.is_empty() && args.len() != ty.inputs.len() {
        return None;
    }
    let mut hidden: Vec<&str> = FUNC_PROPS.iter().copied().filter(|n| keyword || *n != "sym_visibility").collect();
    hidden.extend(elide);
    hidden.extend(words);
    let units: Vec<&str> = words.iter().copied().filter(|w| has_prop(op, w) && prop(op, w).is_none()).collect();
    let attrs = visible(op, &hidden);
    Some((|| {
        p.op_name(&op.name)?;
        if let Some(v) = visibility {
            write!(p, " {v}")?;
        }
        for w in &units {
            write!(p, " {w}")?;
        }
        p.write_char(' ')?;
        p.sym_name(sym_name)?;
        p.func_signature(ty, &args, prop(op, "arg_attrs"), prop(op, "res_attrs"))?;
        extra(p)?;
        p.attr_dict("attributes ", &attrs, &[])?;
        if !p.region_empty(*body) {
            p.write_char(' ')?;
            p.region_in(ns, *body, false)?;
        }
        p.loc(&op.loc)
    })())
}

/// The template of the function-like op `O` of `generated`, read and printed as MLIR's
/// function interface
pub fn func<O: crate::Op<'static>>(generated: Template) -> Template {
    fn parse<'a, O: crate::Op<'static>>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        parse_func(p, O::spec().name, None, &[], &mut |_| Ok(Vec::new()))
    }
    fn print(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        print_func(op, p, None, &[], &[], &|_| Ok(()))
    }
    by_hand(generated, parse::<O>, print)
}

/// The `affine_map<body>` attribute, by the alias the text names it with where there is one
pub fn map_attr<'a>(p: &Parser<'a, '_>, body: &str) -> Attribute<'a> {
    match p.alias_named(&alloc::format!("affine_map<{body}>")) {
        Some(name) => Attribute::Extended { ext: alloc::boxed::Box::new(crate::Extended { name: Str::Owned(name.into()), body: None, params: Vec::new() }), ty: None },
        None => Attribute::Builtin { name: Str::Borrowed("affine_map"), body: Str::Owned(alloc::format!("<{body}>")), ty: None },
    }
}

/// The body of the affine map `a`, through an alias, as the parser has it
#[cfg(feature = "dialect.affine")]
pub fn map_text(p: &Parser<'_, '_>, a: &Attribute<'_>) -> Option<String> {
    let alias = |n: &str| p.alias(n).map(String::from);
    crate::dialects::affine::map_body(a, &alias)
}

/// The body of the affine map `a`, through an alias, as the printer has it
#[cfg(feature = "dialect.affine")]
pub fn map_shown(p: &Printer<'_, '_>, a: &Attribute<'_>) -> Option<String> {
    let alias = |n: &str| p.alias(n).map(String::from);
    crate::dialects::affine::map_body(a, &alias)
}

/// `(d0, .., d{n-1}) -> (d{n-k}, .., d{n-1})`
pub fn minor_identity(n: usize, k: usize) -> String {
    let dims = (0..n).map(|i| alloc::format!("d{i}")).collect::<Vec<_>>();
    alloc::format!("({}) -> ({})", dims.join(", "), dims[n.saturating_sub(k)..].join(", "))
}

/// `operandSegmentSizes = array<i32: ..>`
pub fn segments<'a>(sizes: &[usize]) -> NamedAttr<'a> {
    named("operandSegmentSizes", Attribute::DenseArray { ty: Type::int(32), values: sizes.iter().map(|n| Str::Owned(alloc::format!("{n}"))).collect() })
}

/// `(4, %n, 8)` between `open` and `close`: the static values with the sentinel where a value
/// is, and the values
pub fn mixed<'a>(p: &mut Parser<'a, '_>, open: &str, close: &str) -> R<(Attribute<'a>, Vec<ValueId>)> {
    p.expect(open)?;
    let (mut statics, mut dynamic) = (Vec::new(), Vec::new());
    while !p.eat(close) {
        if p.at(b'%') {
            dynamic.push(p.value()?);
            statics.push(Str::Borrowed(crate::parse::SENTINEL));
        } else {
            let neg = p.eat("-");
            let n: i64 = p.number()?;
            statics.push(Str::Owned(alloc::format!("{}", if neg { -n } else { n })));
        }
        p.eat(",");
    }
    Ok((Attribute::DenseArray { ty: Type::int(64), values: statics.into() }, dynamic))
}

/// `statics` with `dynamic` where the sentinel is, between `open` and `close`
pub fn write_mixed(p: &mut Printer<'_, '_>, open: &str, close: &str, statics: &[i64], dynamic: &[ValueId]) -> fmt::Result {
    let mut next = dynamic.iter();
    p.write_str(open)?;
    for (i, s) in statics.iter().enumerate() {
        p.write_str(if i > 0 { ", " } else { "" })?;
        match *s == i64::MIN {
            true => p.value(*next.next().ok_or(fmt::Error)?)?,
            false => write!(p, "{s}")?,
        }
    }
    p.write_str(close)
}

/// The number of values `statics` stands for
#[inline]
pub fn dynamic_count(statics: &[i64]) -> usize {
    statics.iter().filter(|s| **s == i64::MIN).count()
}

/// The sizes of `operandSegmentSizes` of `op`
pub fn sizes(op: &Operation<'_>) -> Option<Vec<usize>> {
    prop(op, "operandSegmentSizes")?.dense_values()?.into_iter().map(|n| usize::try_from(n).ok()).collect()
}
