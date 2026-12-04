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
use crate::Attribute;
pub use crate::ir::Str;
use crate::Type;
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
    /// The ODS type constraint of each operand and result group, by its name
    /// (`#[mlir::op(.., types(..))]`)
    pub types: &'static [(&'static str, crate::OdsType<'static>)],
    /// The op's ODS traits relating the types of its values (`AllTypesMatch`, `TypesMatchWith`,
    /// ..), each by its summary (`#[mlir::op(.., matches(..))]`)
    pub matches: &'static [(&'static str, crate::OdsMatch<'static>)],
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
    /// The dialect whose ops the op's regions name without it (`getDefaultDialect`): `pdl` for
    /// `pdl.pattern`, whose body writes `operation` for `pdl.operation`
    pub dialect: Option<&'static str>,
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

    /// The op as its [`OpInterface`](crate::OpInterface), to see it as an interface
    /// ([`cast`](crate::cast)); `#[mlir::op]` writes it
    fn interfaces(&self) -> &dyn crate::OpInterface<'a>;

    /// The op's own checks before its regions' ([`VerifyOp::verify`](crate::VerifyOp::verify));
    /// `#[mlir::op(.., verifier)]` writes it, `Ok` without
    fn verify_op(&self, cx: &crate::VerifyCx<'_, '_>) -> Result<(), crate::Invalid>;

    /// The op's own checks after its regions' ([`VerifyOp::verify_regions`](crate::VerifyOp::verify_regions))
    fn verify_op_regions(&self, cx: &crate::VerifyCx<'_, '_>) -> Result<(), crate::Invalid>;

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

/// A dialect: its ops, and through [`VerifyDialect`](crate::VerifyDialect) the checks of its
/// types and attributes, registered together by [`MlirOpt::load`]
pub trait Dialect: crate::VerifyDialect + Send + Sync {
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
        /// ones), one flag each, as the `traits(..)` of an op attribute declares them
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

/// What the values of an `AllTypesMatch`-like trait have the same of
#[derive(Debug, Clone, Copy)]
pub enum What {
    Type,
    /// `getElementTypeOrSelf`
    Elem,
    Shape,
    Rank,
}

/// The type a `TypesMatchWith` makes of its first value's for its second
#[derive(Debug, Clone, Copy)]
pub enum Xf {
    Same,
    /// A shaped or complex type's element type
    Elem,
    /// `getElementTypeOrSelf`
    ElemOrSelf,
    /// The same shape of `i1` (`getI1SameShape`), `i1` of a scalar
    I1Shape,
    /// The pointee of a `!spirv.ptr<T, class>`
    SpirvPointee,
    /// A vector less its first dimension (`VectorType::Builder(..).dropDim(0)`)
    DropFront,
    /// That, of `i1`
    DropFrontI1,
    /// A vector less its first dimension, the first left made scalable (`scalableDims = {true}`)
    SliceScalable,
    /// The scalable square of a vector's first dimension, `vector<[n]x[n]xT>`
    Square,
}

/// An ODS trait relating the types of an op's values, each named by its ODS name
#[derive(Debug, Clone, Copy)]
pub enum Match<'s> {
    Same(What, &'s [&'s str]),
    /// The second value's type is that the first's makes
    With(&'s str, &'s str, Xf),
}

impl What {
    /// The part of `t` compared (`None`: not one to compare, as an unranked shape)
    pub fn of(self, t: &Type<'_>) -> Option<String> {
        match (self, t) {
            (What::Type, t) => Some(t.to_string()),
            // (a dialect's shaped type, its element type not read here)
            (What::Elem, Type::Extended(_)) => None,
            (What::Elem, t) => Some(t.element_type().to_string()),
            (What::Shape, Type::Shaped(s)) => s.shape.as_ref().map(|d| format!("{d:?}")),
            (What::Rank, Type::Shaped(s)) => s.shape.as_ref().map(|d| format!("{}", d.len())),
            _ => None,
        }
    }
}

impl Xf {
    /// The type made of `t`, as text (`None`: not one made here)
    pub fn of(self, t: &Type<'_>) -> Option<String> {
        match (self, t) {
            (Xf::Same, t) => Some(t.to_string()),
            (Xf::Elem, Type::Shaped(s)) => Some(s.elem.to_string()),
            (Xf::Elem, Type::Complex(e)) => Some(e.to_string()),
            (Xf::Elem, _) => None,
            (Xf::ElemOrSelf, Type::Extended(_)) => None,
            (Xf::ElemOrSelf, t) => Some(t.element_type().to_string()),
            (Xf::I1Shape, Type::Shaped(s)) => {
                let mut s = s.clone();
                s.elem = alloc::boxed::Box::new(Type::I1);
                Some(Type::Shaped(s).to_string())
            }
            (Xf::I1Shape, Type::Extended(_)) => None,
            (Xf::I1Shape, _) => Some(Type::I1.to_string()),
            (Xf::SpirvPointee, Type::Extended(e)) if e.name == "spirv.ptr" => {
                let body = e.body.as_deref()?.trim().strip_prefix('<')?.strip_suffix('>')?;
                // the pointee: all before the last comma outside brackets
                let (mut depth, mut cut) = (0i32, None);
                for (i, c) in body.char_indices() {
                    match c {
                        '<' | '(' | '[' | '{' => depth += 1,
                        '>' | ')' | ']' | '}' => depth -= 1,
                        ',' if depth == 0 => cut = Some(i),
                        _ => {}
                    }
                }
                Some(String::from(body[..cut?].trim()))
            }
            (Xf::DropFront | Xf::DropFrontI1 | Xf::SliceScalable | Xf::Square, Type::Shaped(s)) if s.kind == ShapedKind::Vector => {
                let dims = s.shape.as_ref()?;
                let mut s = s.clone();
                let mut rest: Vec<Dim> = dims.get(1..)?.to_vec();
                match self {
                    Xf::DropFrontI1 => s.elem = alloc::boxed::Box::new(Type::I1),
                    Xf::SliceScalable => {
                        if let Some(&(Dim::Static(n) | Dim::Scalable(n))) = rest.first() {
                            rest[0] = Dim::Scalable(n);
                        }
                    }
                    Xf::Square => {
                        let n = match dims.first()? {
                            Dim::Static(n) | Dim::Scalable(n) => *n,
                            Dim::Dynamic => return None,
                        };
                        rest = alloc::vec![Dim::Scalable(n), Dim::Scalable(n)];
                    }
                    _ => {}
                }
                s.shape = Some(rest);
                Some(Type::Shaped(s).to_string())
            }
            _ => None,
        }
    }
}

/// A comparison of an ODS type predicate (`getRank() >= 1`)
#[derive(Debug, Clone, Copy)]
pub enum Cmp {
    Eq,
    Ge,
    Le,
}

impl Cmp {
    #[inline]
    fn holds(self, a: i64, b: i64) -> bool {
        match self {
            Cmp::Eq => a == b,
            Cmp::Ge => a >= b,
            Cmp::Le => a <= b,
        }
    }
}

/// An ODS type constraint: the predicate of its td (`CPred`s combined), read by
/// `scripts/restructure/op_types.py`. A predicate this crate does not model is unknown, and a type
/// the constraint does not decide passes (three-valued: `false` and unknown is `false`)
#[derive(Debug, Clone, Copy)]
pub enum Tp<'s> {
    And(&'s [Tp<'s>]),
    Or(&'s [Tp<'s>]),
    Not(&'s Tp<'s>),
    /// Of a shaped type's element type (`ShapedType::getElementType`)
    Elem(&'s Tp<'s>),
    Unknown,
    /// An integer of the width (any where `None`) and signedness (any where `None`)
    Int(Option<u32>, Option<Sign>),
    Index,
    NoneType,
    Token,
    AnyFloat,
    Float(FloatKind),
    Complex,
    Function,
    Vector,
    FixedVector,
    ScalableVector,
    AllScalable,
    Tensor,
    RankedTensor,
    UnrankedTensor,
    MemRef,
    UnrankedMemRef,
    BaseMemRef,
    Shaped,
    HasRank,
    StaticShape,
    Rank(Cmp, i64),
    NumElements(Cmp, i64),
    Shape(&'s [i64]),
    /// Every dimension other than 0 (`v != 0`) or 1 (`v == 1`)
    DimsNonZero,
    DimsOne,
    /// A dialect type of the name (`!spirv.ptr` is `spirv.ptr`)
    Dialect(&'s str),
    /// `!llvm.ptr<n>`
    AddressSpace(u32),
}

impl Tp<'_> {
    /// Whether `t` meets the constraint: `Some(false)` only where it surely does not
    pub fn admits(&self, t: &Type<'_>) -> Option<bool> {
        let shaped = match t {
            Type::Shaped(s) => Some(&**s),
            _ => None,
        };
        let is = |k: crate::ShapedKind| shaped.is_some_and(|s| s.kind == k);
        let dims = shaped.and_then(|s| s.shape.as_deref());
        // a dialect type may be shaped (`!spirv.arm.tensor` is a ShapedType): its shape unknown here
        let dialect = matches!(t, Type::Extended(_));
        if dialect && matches!(self, Tp::Shaped | Tp::HasRank | Tp::StaticShape | Tp::Rank(..) | Tp::NumElements(..) | Tp::Shape(_) | Tp::DimsNonZero | Tp::DimsOne) {
            return None;
        }
        let static_dims = || dims.and_then(|d| d.iter().map(|x| if let crate::Dim::Static(n) | crate::Dim::Scalable(n) = x { Some(*n) } else { None }).collect::<Option<alloc::vec::Vec<i64>>>());
        Some(match self {
            Tp::And(xs) => {
                let mut out = Some(true);
                for x in *xs {
                    match x.admits(t) {
                        Some(false) => return Some(false),
                        None => out = None,
                        Some(true) => {}
                    }
                }
                return out;
            }
            Tp::Or(xs) => {
                let mut out = Some(false);
                for x in *xs {
                    match x.admits(t) {
                        Some(true) => return Some(true),
                        None => out = None,
                        Some(false) => {}
                    }
                }
                return out;
            }
            Tp::Not(x) => return x.admits(t).map(|b| !b),
            Tp::Elem(x) => match shaped {
                Some(s) => return x.admits(&s.elem),
                None => return None,
            },
            Tp::Unknown => return None,
            Tp::Int(w, s) => matches!(t, Type::Integer { width, signedness } if w.is_none_or(|w| w == *width) && s.is_none_or(|s| s.admits(*signedness))),
            Tp::Index => *t == Type::Index,
            Tp::NoneType => *t == Type::NoneType,
            Tp::Token => *t == Type::Token,
            Tp::AnyFloat => matches!(t, Type::Float(_)),
            Tp::Float(k) => *t == Type::Float(*k),
            Tp::Complex => matches!(t, Type::Complex(_)),
            Tp::Function => matches!(t, Type::Function(_)),
            Tp::Vector => is(crate::ShapedKind::Vector),
            Tp::FixedVector => is(crate::ShapedKind::Vector) && dims.is_some_and(|d| !d.iter().any(|x| matches!(x, crate::Dim::Scalable(_)))),
            Tp::ScalableVector => is(crate::ShapedKind::Vector) && dims.is_some_and(|d| d.iter().any(|x| matches!(x, crate::Dim::Scalable(_)))),
            Tp::AllScalable => is(crate::ShapedKind::Vector) && dims.is_some_and(|d| d.iter().all(|x| matches!(x, crate::Dim::Scalable(_)))),
            Tp::Tensor => is(crate::ShapedKind::Tensor),
            Tp::RankedTensor => is(crate::ShapedKind::Tensor) && dims.is_some(),
            Tp::UnrankedTensor => is(crate::ShapedKind::Tensor) && dims.is_none(),
            Tp::MemRef => is(crate::ShapedKind::MemRef) && dims.is_some(),
            Tp::UnrankedMemRef => is(crate::ShapedKind::MemRef) && dims.is_none(),
            Tp::BaseMemRef => is(crate::ShapedKind::MemRef),
            Tp::Shaped => shaped.is_some(),
            Tp::HasRank => dims.is_some(),
            Tp::StaticShape => static_dims().is_some(),
            Tp::Rank(c, n) => match dims {
                Some(d) => c.holds(d.len() as i64, *n),
                None => return None,
            },
            Tp::NumElements(c, n) => match static_dims() {
                Some(d) => c.holds(d.iter().product(), *n),
                None => return None,
            },
            Tp::Shape(want) => match static_dims() {
                Some(d) => d == *want,
                None => return None,
            },
            Tp::DimsNonZero => match dims {
                Some(d) => !d.iter().any(|x| matches!(x, crate::Dim::Static(0))),
                None => return None,
            },
            Tp::DimsOne => match static_dims() {
                Some(d) => d.iter().all(|x| *x == 1),
                None => return None,
            },
            // `!ns.mnemonic<..>`, or `!ns<mnemonic ..>` where it is not printed in its pretty form
            Tp::Dialect(name) => match t {
                Type::Extended(e) if e.name == *name => true,
                Type::Extended(e) => name.split_once('.').is_some_and(|(ns, mnemonic)| {
                    e.name == ns && e.body.as_deref().and_then(|b| b.trim_start().strip_prefix('<')?.trim_start().strip_prefix(mnemonic)).is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '$')))
                }),
                _ => false,
            },
            Tp::AddressSpace(n) => match t {
                Type::Extended(e) if e.name == "llvm.ptr" => {
                    let space = e.body.as_deref().and_then(|b| b.trim().strip_prefix('<')?.strip_suffix('>')?.trim().parse::<u32>().ok()).unwrap_or(0);
                    space == *n
                }
                _ => false,
            },
        })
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
            // a signless `i1` integer is a BoolAttr
            (C::Bool, Attribute::Int { ty: Some(Type::Integer { signedness: Signedness::Signless, width: 1 }), .. }) => true,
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
    /// The dialect's type, which a [`VerifyGroup`](crate::VerifyGroup) depends on
    key: TypeId,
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
    /// The cross-dialect checks registered
    groups: Vec<crate::VerifyGroup>,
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
        Self { dialects: BTreeMap::new(), ops: BTreeMap::new(), formats: BTreeMap::new(), directives: BTreeMap::new(), rules: Vec::new(), groups: Vec::new() }
    }

    pub fn upstream() -> Self {
        let mut opt = Self::new();
        #[cfg(feature = "dialect.arith")]
        opt.load(arith::ArithDialect);
        #[cfg(feature = "dialect.func")]
        opt.load(func::FuncDialect);
        #[cfg(feature = "dialect.func")]
        opt.rules(crate::dialects::func::Rules);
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
        #[cfg(feature = "dialect.affine")]
        opt.rules(crate::dialects::affine::Rules);
        #[cfg(feature = "dialect.async")]
        opt.load(r#async::AsyncDialect);
        #[cfg(feature = "dialect.bufferization")]
        opt.load(bufferization::BufferizationDialect);
        #[cfg(feature = "dialect.emitc")]
        opt.load(emitc::EmitcDialect);
        #[cfg(feature = "dialect.emitc")]
        opt.rules(crate::dialects::emitc::Rules);
        #[cfg(feature = "dialect.gpu")]
        opt.load(gpu::GpuDialect);
        #[cfg(feature = "dialect.gpu")]
        opt.rules(crate::dialects::gpu::Rules);
        #[cfg(feature = "dialect.linalg")]
        opt.load(linalg::LinalgDialect);
        #[cfg(feature = "dialect.linalg")]
        opt.rules(crate::dialects::linalg::Rules);
        #[cfg(feature = "dialect.llvm")]
        opt.load(llvm::LlvmDialect);
        #[cfg(feature = "dialect.llvm")]
        opt.rules(crate::dialects::llvm::Rules);
        #[cfg(feature = "dialect.memref")]
        opt.load(memref::MemrefDialect);
        #[cfg(feature = "dialect.memref")]
        opt.rules(crate::dialects::memref::Rules);
        #[cfg(feature = "dialect.pdl")]
        opt.load(pdl::PdlDialect);
        #[cfg(feature = "dialect.pdl")]
        opt.rules(crate::dialects::pdl::Rules);
        #[cfg(feature = "dialect.scf")]
        opt.load(scf::ScfDialect);
        #[cfg(feature = "dialect.scf")]
        opt.rules(crate::dialects::scf::Rules);
        #[cfg(feature = "dialect.shape")]
        opt.load(shape::ShapeDialect);
        #[cfg(feature = "dialect.shape")]
        opt.rules(crate::dialects::shape::Rules);
        #[cfg(feature = "dialect.tensor")]
        opt.load(tensor::TensorDialect);
        #[cfg(feature = "dialect.tensor")]
        opt.rules(crate::dialects::tensor::Rules);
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
        #[cfg(feature = "dialect.vector")]
        opt.rules(crate::dialects::vector::Rules);
        #[cfg(feature = "dialect.x86")]
        opt.load(x86::X86Dialect);
        #[cfg(feature = "dialect.x86")]
        opt.rules(crate::dialects::x86::Rules);
        #[cfg(feature = "dialect.arm_neon")]
        opt.load(arm_neon::ArmNeonDialect);
        #[cfg(feature = "dialect.arm_neon")]
        opt.rules(crate::dialects::arm_neon::Rules);
        #[cfg(feature = "dialect.arm_sve")]
        opt.load(arm_sve::ArmSveDialect);
        #[cfg(feature = "dialect.arm_sve")]
        opt.rules(crate::dialects::arm_sve::Rules);
        #[cfg(feature = "dialect.arm_sme")]
        opt.load(arm_sme::ArmSmeDialect);
        #[cfg(feature = "dialect.arm_sme")]
        opt.rules(crate::dialects::arm_sme::Rules);
        #[cfg(feature = "dialect.nvgpu")]
        opt.load(nvgpu::NvgpuDialect);
        #[cfg(feature = "dialect.nvgpu")]
        opt.rules(crate::dialects::nvgpu::Rules);
        #[cfg(feature = "dialect.nvvm")]
        opt.load(nvvm::NvvmDialect);
        #[cfg(feature = "dialect.nvvm")]
        opt.rules(crate::dialects::nvvm::Rules);
        #[cfg(feature = "dialect.amdgpu")]
        opt.load(amdgpu::AmdgpuDialect);
        #[cfg(feature = "dialect.amdgpu")]
        opt.rules(crate::dialects::amdgpu::Rules);
        #[cfg(feature = "dialect.rocdl")]
        opt.load(rocdl::RocdlDialect);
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
        #[cfg(feature = "dialect.async")]
        opt.rules(crate::dialects::r#async::Rules);
        #[cfg(feature = "dialect.async")]
        opt.rules(crate::dialects::r#async::Rules);
        #[cfg(feature = "dialect.irdl")]
        opt.load(irdl::IrdlDialect);
        #[cfg(feature = "dialect.irdl")]
        opt.rules(crate::dialects::irdl::Rules);
        #[cfg(feature = "dialect.ml_program")]
        opt.load(ml_program::MlProgramDialect);
        #[cfg(feature = "dialect.ml_program")]
        opt.rules(crate::dialects::ml_program::Rules);
        #[cfg(feature = "dialect.mpi")]
        opt.load(mpi::MpiDialect);
        #[cfg(feature = "dialect.omp")]
        opt.load(omp::OmpDialect);
        #[cfg(feature = "dialect.omp")]
        opt.rules(crate::dialects::omp::Rules);
        #[cfg(feature = "dialect.pdl_interp")]
        opt.load(pdl_interp::PdlInterpDialect);
        #[cfg(feature = "dialect.ptr")]
        opt.load(ptr::PtrDialect);
        #[cfg(feature = "dialect.quant")]
        opt.load(quant::QuantDialect);
        #[cfg(feature = "dialect.shard")]
        opt.load(shard::ShardDialect);
        #[cfg(feature = "dialect.smt")]
        opt.load(smt::SmtDialect);
        #[cfg(feature = "dialect.smt")]
        opt.rules(crate::dialects::smt::Rules);
        #[cfg(feature = "dialect.sparse_tensor")]
        opt.load(sparse_tensor::SparseTensorDialect);
        #[cfg(feature = "dialect.sparse_tensor")]
        opt.rules(crate::dialects::sparse_tensor::Rules);
        #[cfg(feature = "dialect.transform")]
        opt.load(transform::TransformDialect);
        #[cfg(feature = "dialect.transform")]
        opt.rules(crate::dialects::transform::Rules);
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

    /// Registers the op checks of a dialect not yet moved to its ops' `impl VerifyOp`
    pub(crate) fn rules(&mut self, r: impl crate::ir::DialectRules + 'static) -> &mut Self {
        self.rules.push(Arc::new(r));
        self
    }

    /// The op checks registered for dialect `ns`
    pub(crate) fn dialect_rules(&self, ns: &str) -> Option<&dyn crate::ir::DialectRules> {
        self.rules.iter().rev().find(|r| r.namespace() == ns).map(|r| &**r)
    }

    /// Registers the cross-dialect checks `g`, run where every dialect it depends on is loaded
    pub fn verify_group(&mut self, g: crate::VerifyGroup) -> &mut Self {
        self.groups.push(g);
        self
    }

    /// The cross-dialect checks that apply: those whose dialects are all loaded
    pub(crate) fn live_groups(&self) -> impl Iterator<Item = &crate::VerifyGroup> {
        self.groups.iter().filter(|g| g.dependencies().iter().all(|k| self.dialects.values().any(|l| l.key == *k)))
    }

    /// The type of the dialect loaded as `ns`
    #[inline]
    pub(crate) fn dialect_key(&self, ns: &str) -> Option<TypeId> {
        self.dialects.get(ns).map(|l| l.key)
    }

    /// Directive `custom<name>`: MLIR's own, or one a plugin registered
    pub fn find_directive(&self, name: &str) -> Option<crate::op::Directive> {
        crate::op::find(name).or_else(|| self.directives.get(name).copied())
    }

    pub fn load<D: Dialect + 'static>(&mut self, dialect: D) -> &mut Self {
        let ns = dialect.namespace();
        self.unregister(ns);
        let templates = dialect.ops();
        let ops = templates.iter().map(|t| t.name).collect();
        for t in templates {
            self.inject(t);
        }
        self.dialects.insert(ns, Loaded { dialect: Arc::new(dialect), key: TypeId::of::<D>(), ops });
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
    ("ResultsValueType", Directive { parse: results_value_type_parse, print: results_value_type_print, ahead: never_ahead }),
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
    ("SPIRV_I32_1DArmTensor", Directive { parse: arm_i32_list_parse, print: arm_i32_list_print, ahead: never_ahead }),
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
    ("ElseRegion", Directive { parse: else_region_parse, print: else_region_print, ahead: never_ahead }),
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
    ("AlignedClause", Directive { parse: aligned_parse, print: aligned_print, ahead: never_ahead }),
    ("LinearClause", Directive { parse: linear_parse, print: linear_print, ahead: never_ahead }),
    ("UniformClause", Directive { parse: uniform_parse, print: uniform_print, ahead: never_ahead }),
    ("SynchronizationHint", Directive { parse: hint_parse, print: hint_print, ahead: never_ahead }),
    ("InsertExtractValueElementType", Directive { parse: nothing_parse, print: nothing_print, ahead: never_ahead }),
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

/// `custom<ResultsValueType>(ref($index), type($val))` (PDL.cpp): ` -> type` after an index,
/// `!pdl.range<value>` without one
fn results_value_type_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [index, ty] = at(p, fields::<2>(f, "ResultsValueType", args))?;
    let t = if r.attr(index).is_some() {
        p.expect("->")?;
        p.ty()?
    } else {
        Type::try_from("!pdl.range<value>").or_else(|e| p.err(e.msg))?.owned()
    };
    r.bind(ty.name, alloc::vec![t]);
    Ok(())
}

fn results_value_type_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [index, ty] = fields::<2>(f, "ResultsValueType", args)?;
    if v.prop(index)?.is_none() {
        return Ok(());
    }
    let [t] = v.types(ty)? else { return Err(Error("custom<ResultsValueType>: one type".into())) };
    write!(p, " -> {t}").map_err(io)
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
/// `[1, 0, 0, 0]`: a `dense<[..]> : !spirv.arm.tensor<4xi32>` (MLIR's `parseSPIRV_I32_1DArmTensor`)
fn arm_i32_list_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "SPIRV_I32_1DArmTensor", args))?;
    p.expect("[")?;
    let values: Vec<i64> = p.list("]", |p| p.number())?;
    let ty = Type::Extended(alloc::boxed::Box::new(crate::Extended { name: crate::Str::Borrowed("spirv.arm.tensor"), body: Some(crate::Str::Owned(format!("<{}xi32>", values.len()))), params: Vec::new() }));
    // a splat as MLIR's DenseElementsAttr keeps it: one value
    let body = match values.as_slice() {
        [first, rest @ ..] if rest.iter().all(|v| v == first) => format!("<{first}>"),
        _ => format!("<[{}]>", values.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")),
    };
    r.set(field, Attribute::Builtin { name: crate::Str::Borrowed("dense"), body: crate::Str::Owned(body), ty: Some(ty) });
    Ok(())
}

fn arm_i32_list_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "SPIRV_I32_1DArmTensor", args)?;
    // the elements of its `dense<[..]>` (the arm tensor type is the dialect's: read the text)
    let values: Vec<i128> = match v.prop(field)?.as_deref() {
        Some(Attribute::Builtin { name, body, ty }) if name == "dense" => {
            let inner = body.trim().strip_prefix('<').and_then(|b| b.strip_suffix('>')).map(str::trim);
            match inner.map(|i| (i.strip_prefix('[').and_then(|i| i.strip_suffix(']')), i)) {
                Some((Some(list), _)) => list.split(',').filter(|s| !s.trim().is_empty()).map(|s| s.trim().parse::<i128>().ok()).collect::<Option<Vec<_>>>(),
                // a splat: its value as many times as the tensor `<Nxi32>` has elements
                Some((None, one)) => {
                    let n = match ty {
                        Some(Type::Extended(e)) => e.body.as_deref().and_then(|b| b.trim_start_matches('<').split('x').next()?.parse::<usize>().ok()),
                        _ => None,
                    };
                    one.parse::<i128>().ok().zip(n).map(|(v, n)| alloc::vec![v; n])
                }
                None => None,
            }
        }
        _ => None,
    }
    .ok_or_else(|| Error(format!("`{}`: no i32 tensor", field.name)))?;
    write!(p, "[{}]", values.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")).map_err(io)
}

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

/// WasmSSA's `else {..}`: the region after `else`, an empty one without it
fn else_region_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "ElseRegion", args))?;
    p.ws();
    let region = if p.eat_kw("else") { p.region()? } else { p.empty_region() };
    r.set(field, at(p, crate::op::Content::of(&region))?);
    Ok(())
}

fn else_region_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "ElseRegion", args)?;
    let &[body] = v.regions(field)? else { return Err(Error("custom<ElseRegion>: one region".into())) };
    if p.blocks_of(body).is_empty() {
        return Ok(());
    }
    // MLIR's printKeywordOrString("else "): a string, for its space (which its parser, wanting
    // the keyword `else`, does not take back)
    p.write_str("\"else \"").map_err(io)?;
    p.region(body, false).map_err(io)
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
        p.block_arg(a).map_err(io)?;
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

/// OpenMP's `aligned` list: `%v : t -> 64 : i64, ..`, the alignments one array attribute
fn aligned_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [vars, tys, aligns] = at(p, fields::<3>(f, "AlignedClause", args))?;
    let (mut vs, mut ts, mut als) = (Vec::new(), Vec::new(), Vec::new());
    loop {
        vs.push(p.value()?);
        p.expect(":")?;
        ts.push(p.ty()?);
        p.expect("->")?;
        als.push(p.attr()?);
        if !p.eat(",") {
            break;
        }
    }
    r.set_values(vars, vs);
    r.bind(tys.name, ts);
    r.set(aligns, Attribute::Array(als));
    Ok(())
}

fn aligned_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [vars, tys, aligns] = fields::<3>(f, "AlignedClause", args)?;
    let (vs, ts) = (v.values(vars)?, v.types(tys)?);
    let als = match v.prop(aligns)?.as_deref() {
        Some(Attribute::Array(a)) => a.clone(),
        _ => Vec::new(),
    };
    if als.len() != vs.len() {
        return Err(Error("custom<AlignedClause>: as many alignments as variables".into()));
    }
    for (k, ((x, t), a)) in vs.iter().zip(ts).zip(&als).enumerate() {
        if k > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.value(*x).map_err(io)?;
        write!(p, " : {t} -> {a}").map_err(io)?;
        // MLIR prints each alignment alone, its `: i64` kept
        if matches!(a, Attribute::Int { ty: None, .. }) {
            p.write_str(" : i64").map_err(io)?;
        }
    }
    Ok(())
}

/// OpenMP's `linear` list: `%v : t = %step : s`, or that in `val(..)`, `ref(..)`, `uval(..)`; the
/// modifiers one array attribute, `unit` where there is none
fn linear_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [vars, tys, steps, step_tys, mods] = at(p, fields::<5>(f, "LinearClause", args))?;
    let (mut vs, mut ts, mut ss, mut sts, mut ms) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    loop {
        let m = ["val", "ref", "uval"].into_iter().find(|kw| p.eat_kw(kw));
        if m.is_some() {
            p.expect("(")?;
        }
        vs.push(p.value()?);
        p.expect(":")?;
        ts.push(p.ty()?);
        p.expect("=")?;
        ss.push(p.value()?);
        p.expect(":")?;
        sts.push(p.ty()?);
        ms.push(match m {
            Some(kw) => {
                p.expect(")")?;
                match Parser::read(&format!("#omp<linear_modifier({kw})>"), |q| q.attr()) {
                    Ok(a) => a.owned(),
                    Err(e) => return p.err(format!("{e:?}")),
                }
            }
            None => Attribute::Unit,
        });
        if !p.eat(",") {
            break;
        }
    }
    r.set_values(vars, vs);
    r.bind(tys.name, ts);
    r.set_values(steps, ss);
    r.bind(step_tys.name, sts);
    r.set(mods, Attribute::Array(ms));
    Ok(())
}

fn linear_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [vars, tys, steps, step_tys, mods] = fields::<5>(f, "LinearClause", args)?;
    let (vs, ts, ss, sts) = (v.values(vars)?, v.types(tys)?, v.values(steps)?, v.types(step_tys)?);
    let ms = match v.prop(mods)?.as_deref() {
        Some(Attribute::Array(m)) => m.clone(),
        _ => Vec::new(),
    };
    for (k, (((x, t), s), st)) in vs.iter().zip(ts).zip(ss).zip(sts).enumerate() {
        if k > 0 {
            p.write_str(", ").map_err(io)?;
        }
        let m = ms.get(k).map(|m| alloc::format!("{m}"));
        let kw = m.as_deref().and_then(|m| m.strip_prefix("#omp<linear_modifier(")).and_then(|m| m.strip_suffix(")>"));
        if let Some(kw) = kw {
            write!(p, "{kw}(").map_err(io)?;
        }
        p.value(*x).map_err(io)?;
        write!(p, " : {t} = ").map_err(io)?;
        p.value(*s).map_err(io)?;
        write!(p, " : {st}").map_err(io)?;
        if kw.is_some() {
            p.write_char(')').map_err(io)?;
        }
    }
    Ok(())
}

/// A directive that reads and writes nothing (LLVM's `custom<InsertExtractValueElementType>`: the
/// element type is the container's, as `dtype` infers it); spaced as any other, so it leaves the
/// space MLIR writes before it
fn nothing_parse<'a>(_: &Format<'_>, _: &[Elem<'_>], _: &mut Slots<'a>, _: &mut Parser<'a, '_>) -> R<()> {
    Ok(())
}

fn nothing_print(_: &Format<'_>, _: &[Elem<'_>], _: &View<'_, '_>, _: &mut Printer<'_, '_>) -> Result<(), Error> {
    Ok(())
}

/// The OpenMP synchronization hints, by the bit each sets
const OMP_HINTS: [&str; 4] = ["uncontended", "contended", "nonspeculative", "speculative"];

/// OpenMP's `hint(..)`: `none` or a list of [`OMP_HINTS`], one i64 of their bits
fn hint_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [field] = at(p, fields::<1>(f, "SynchronizationHint", args))?;
    let mut hint = 0u32;
    if !p.eat_kw("none") {
        loop {
            let kw = p.ident()?;
            match OMP_HINTS.iter().position(|h| *h == kw) {
                Some(bit) => hint |= 1 << bit,
                None => return p.err(format!("{kw} is not a valid hint")),
            }
            if !p.eat(",") {
                break;
            }
        }
    }
    r.set(field, Attribute::Int { lit: Str::Owned(format!("{hint}")), ty: Some(Type::int(64)) });
    Ok(())
}

fn hint_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [field] = fields::<1>(f, "SynchronizationHint", args)?;
    let hint = match v.prop(field)?.as_deref() {
        Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().map_err(|_| Error(format!("`{lit}` is no hint")))?,
        _ => 0,
    };
    let names: Vec<&str> = OMP_HINTS.iter().enumerate().filter(|(bit, _)| hint & (1 << bit) != 0).map(|(_, h)| *h).collect();
    p.write_str(if names.is_empty() { "none".into() } else { names.join(", ") }.as_str()).map_err(io)
}

/// OpenMP's `uniform` list: `%v : t, ..`
fn uniform_parse<'a>(f: &Format<'_>, args: &[Elem<'_>], r: &mut Slots<'a>, p: &mut Parser<'a, '_>) -> R<()> {
    let [vars, tys] = at(p, fields::<2>(f, "UniformClause", args))?;
    let (mut vs, mut ts) = (Vec::new(), Vec::new());
    loop {
        vs.push(p.value()?);
        p.expect(":")?;
        ts.push(p.ty()?);
        if !p.eat(",") {
            break;
        }
    }
    r.set_values(vars, vs);
    r.bind(tys.name, ts);
    Ok(())
}

fn uniform_print(f: &Format<'_>, args: &[Elem<'_>], v: &View<'_, '_>, p: &mut Printer<'_, '_>) -> Result<(), Error> {
    let [vars, tys] = fields::<2>(f, "UniformClause", args)?;
    for (k, (x, t)) in v.values(vars)?.iter().zip(v.types(tys)?).enumerate() {
        if k > 0 {
            p.write_str(", ").map_err(io)?;
        }
        p.value(*x).map_err(io)?;
        write!(p, " : {t}").map_err(io)?;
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
    // SPIR-V without `literals`: its default alone, whatever targets it has
    let bare = spirv && v.prop(values)?.is_none();
    let (blocks, sizes) = if bare { (&blocks[..0], Vec::new()) } else { (blocks, sizes) };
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
    // (SPIR-V's printSwitchOpCases ends its line only where it has `literals`)
    if (spirv && v.prop(values)?.is_some()) || (!spirv && !blocks.is_empty()) {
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

/// The size of each of `op`'s operand groups: by `operandSegmentSizes`, or where at most one
/// group is variadic (`None`: not known)
pub(crate) fn operand_groups(v: &crate::VerifyCx<'_, '_>, op: &Operation<'_>) -> Option<Vec<usize>> {
    if let Some(sizes) = operand_segments(op) {
        return Some(sizes);
    }
    let schema = (v.opt().template(&op.name)?.schema)();
    let fields: Vec<bool> = schema.fields.iter().filter(|f| matches!(f.role, Role::Operand { .. })).map(|f| f.variadic).collect();
    let fixed = fields.iter().filter(|x| !**x).count();
    match fields.iter().filter(|x| **x).count() {
        0 => (fixed == op.operands.len()).then(|| alloc::vec![1; fields.len()]),
        1 => {
            let rest = op.operands.len().checked_sub(fixed)?;
            Some(fields.iter().map(|x| if *x { rest } else { 1 }).collect())
        }
        _ => None,
    }
}

/// The size of the operand group `name` (`dataClauseOperands` or `data_clause_operands`): by
/// `operandSegmentSizes`, or the op's one variadic group
pub(crate) fn operand_group(v: &crate::VerifyCx<'_, '_>, op: &Operation<'_>, name: &str) -> Option<usize> {
    let schema = (v.opt().template(&op.name)?.schema)();
    let fields: Vec<&Field> = schema.fields.iter().filter(|f| matches!(f.role, Role::Operand { .. })).collect();
    let bare = |n: &str| n.chars().filter(|c| *c != '_').flat_map(char::to_lowercase).collect::<String>();
    let at = fields.iter().position(|f| bare(f.name) == bare(name))?;
    if let Some(sizes) = operand_segments(op) {
        return sizes.get(at).copied();
    }
    let fixed = fields.iter().filter(|f| !f.variadic).count();
    match fields.iter().filter(|f| f.variadic).count() {
        1 if fields[at].variadic => op.operands.len().checked_sub(fixed),
        _ => None,
    }
}

/// Where operand group `memref` (of one value) is a ranked memref and group `indices` does not
/// have as many values as its rank: the rank and the count
pub(crate) fn index_count_mismatch(v: &crate::VerifyCx<'_, '_>, op: &Operation<'_>, memref: usize, indices: usize) -> Option<(usize, usize)> {
    if op.ty.inputs.len() != op.operands.len() {
        return None;
    }
    let sizes = operand_groups(v, op)?;
    let (1, n) = (*sizes.get(memref)?, *sizes.get(indices)?) else { return None };
    let at: usize = sizes[..memref].iter().sum();
    match op.ty.inputs.get(at)? {
        crate::Type::Shaped(s) if s.kind == crate::ShapedKind::MemRef => {
            let rank = s.shape.as_ref()?.len();
            (rank != n).then_some((rank, n))
        }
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
    // an op's segment sizes are inherent too where it has such segments
    let segments = p.opt().template(name).map(|t| (t.schema)().segments);
    let sized = |n: &str| segments.as_ref().is_some_and(|s| (n == "operandSegmentSizes" && s.operands) || (n == "resultSegmentSizes" && s.results));
    let inherent = |n: &str| spec.is_some_and(|s| s.is_inherent(n)) || sized(n);
    let mut attrs = Vec::new();
    for a in dict {
        match inherent(&a.name) {
            // one not of its property's kind: MLIR's setInherentAttr leaves the property unset
            true if !sized(&a.name) && a.value.as_ref().is_some_and(|v| !inherent_admits(p.opt(), name, &a.name, v)) => {}
            true => {
                props.retain(|b| b.name != a.name);
                props.push(a);
            }
            false => attrs.push(a),
        }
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

/// Whether the inherent attribute `attr` of `op` can hold `v`: its ODS constraint's, and a
/// number or string is not a dialect attribute's (`function_entry_count = 42 : i64` where an
/// `#llvm.function_entry_count` goes: MLIR's setInherentAttr leaves the property unset)
pub(crate) fn inherent_admits(opt: &MlirOpt, op: &str, attr: &str, v: &Attribute<'_>) -> bool {
    let dialect = opt.spec(op).and_then(|s| s.fields.iter().find(|f| f.name == attr)).is_some_and(|f| matches!(f.role, Role::Prop { dialect: Some(_), .. }));
    crate::ir::admits_attr(opt, op, attr, v) && !(dialect && matches!(v, Attribute::Int { .. } | Attribute::Float { .. } | Attribute::Str { .. }))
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
    // the body names the ops of `ns`, or of the op's own default dialect, without it
    let body = match ns {
        _ if !p.at(b'{') => p.empty_region(),
        Some(_) => p.region_in(ns)?,
        None => p.region()?,
    };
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
            match ns {
                Some(_) => p.region_in(ns, *body, false)?,
                None => p.region(*body, false)?,
            }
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
