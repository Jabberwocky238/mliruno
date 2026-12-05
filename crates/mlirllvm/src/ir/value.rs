//! Values (LLVM's `Value`): an instruction's result, a parameter, or a constant; and constants
//! (LLVM's `Constant`): scalars, aggregates, globals' addresses, constant expressions, inline asm.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use super::inst::{BinOp, CastOp, FPred, IPred, InstId};
use super::ty::{FloatKind, Type};

/// An operand.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Value {
    /// The result of an instruction of the function.
    Inst(InstId),
    /// The function's parameter of this index.
    Arg(u32),
    Const(Constant),
}

impl Value {
    pub fn as_const(&self) -> Option<&Constant> {
        match self {
            Self::Const(c) => Some(c),
            _ => None,
        }
    }

    pub fn as_inst(&self) -> Option<InstId> {
        match self {
            Self::Inst(i) => Some(*i),
            _ => None,
        }
    }

    /// The integer of an integer constant (its bits, zero-extended).
    pub fn as_int(&self) -> Option<u128> {
        match self {
            Self::Const(Constant { kind: ConstKind::Int(v), .. }) => Some(*v),
            _ => None,
        }
    }
}

impl From<Constant> for Value {
    fn from(c: Constant) -> Self {
        Self::Const(c)
    }
}

/// A constant and its type.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Constant {
    pub ty: Type,
    pub kind: ConstKind,
}

/// What a constant is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ConstKind {
    /// An integer's bits (`i1` `true` is 1), zero above its width; up to 128 bits.
    Int(u128),
    /// A float's bits (an `x86_fp80`'s in the low 80).
    Float(u128),
    /// `null` of a pointer, `none` of a token.
    Null,
    Undef,
    Poison,
    Zero,
    /// `c"..."`: an array of `i8`.
    Str(Vec<u8>),
    /// The elements of an array, a struct or a vector, by the type.
    Aggregate(Vec<Constant>),
    /// `splat (T v)`: a vector of one element repeated.
    Splat(Box<Constant>),
    /// `@name`: a global's or a function's address.
    Global(String),
    Expr(Box<ConstExpr>),
    Asm(Box<InlineAsm>),
    /// `blockaddress(@f, %bb)`
    BlockAddress(String, String),
    /// An operand that is metadata (`metadata !0`, `metadata i32 %x`): only intrinsics take one. A
    /// string (`metadata !"fpexcept.strict"`) is kept, other metadata is not.
    Metadata(Option<Vec<u8>>),
}

/// A constant expression: the instruction it is, on constants; the result's type is the
/// constant's.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ConstExpr {
    Gep { flags: GepFlags, elem: Type, base: Constant, indices: Vec<Constant> },
    Cast { op: CastOp, v: Constant },
    Bin { op: BinOp, flags: IntFlags, a: Constant, b: Constant },
    ICmp { pred: IPred, a: Constant, b: Constant },
    FCmp { pred: FPred, a: Constant, b: Constant },
}

/// `asm [sideeffect] [alignstack] [inteldialect] [unwind] "asm", "constraints"`
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InlineAsm {
    pub asm: Vec<u8>,
    pub constraints: Vec<u8>,
    pub side_effects: bool,
    pub align_stack: bool,
    pub intel: bool,
    pub unwind: bool,
}

/// `nuw`, `nsw`, `exact`, `disjoint` of an integer instruction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IntFlags {
    pub nuw: bool,
    pub nsw: bool,
    pub exact: bool,
    pub disjoint: bool,
}

/// `inbounds`, `nusw`, `nuw` of a `getelementptr`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GepFlags {
    pub inbounds: bool,
    pub nusw: bool,
    pub nuw: bool,
}

/// Whether `c` is all zeros as LLVM sees it (`isNullValue`): `zeroinitializer` it prints as.
fn all_zero(c: &Constant) -> bool {
    match &c.kind {
        ConstKind::Int(v) | ConstKind::Float(v) => *v == 0,
        ConstKind::Null | ConstKind::Zero => true,
        ConstKind::Str(s) => s.iter().all(|&b| b == 0),
        ConstKind::Aggregate(es) => es.iter().all(all_zero),
        ConstKind::Splat(e) => all_zero(e),
        _ => false,
    }
}

/// Whether `c` is all `undef` (`poison`: all `poison`), which LLVM makes one `undef` / `poison`.
fn all_of(c: &Constant, poison: bool) -> bool {
    match &c.kind {
        ConstKind::Undef => !poison,
        ConstKind::Poison => poison,
        ConstKind::Aggregate(es) => !es.is_empty() && es.iter().all(|e| all_of(e, poison)),
        ConstKind::Splat(e) => all_of(e, poison),
        _ => false,
    }
}

/// The form LLVM makes an aggregate or vector constant take (`ConstantArray::get`,
/// `ConstantStruct::get`, `ConstantVector::get`): all zeros `zeroinitializer`, all `undef` or all
/// `poison` that, a vector of one integer, float or null repeated a `splat`, an `i8` array a
/// string.
fn canonical(c: &Constant) -> Option<ConstKind> {
    let vector = matches!(c.ty, Type::Vector { .. });
    match &c.kind {
        ConstKind::Aggregate(_) | ConstKind::Splat(_) | ConstKind::Str(_) => {}
        _ => return None,
    }
    if all_zero(c) {
        // a vector of null pointers is a splat of null
        let ptrs = vector && matches!(&c.ty, Type::Vector { elem, .. } if matches!(**elem, Type::Ptr(_)));
        if !ptrs {
            return Some(ConstKind::Zero);
        }
    }
    if all_of(c, false) {
        return Some(ConstKind::Undef);
    }
    if all_of(c, true) {
        return Some(ConstKind::Poison);
    }
    let ConstKind::Aggregate(es) = &c.kind else { return None };
    let first = es.first()?;
    match &c.ty {
        Type::Vector { .. }
            if matches!(first.kind, ConstKind::Int(_) | ConstKind::Float(_) | ConstKind::Null)
                && es.iter().all(|e| e == first) =>
        {
            Some(ConstKind::Splat(Box::new(first.clone())))
        }
        Type::Array(_, e) if **e == Type::Int(8) => {
            let bytes: Option<Vec<u8>> = es.iter().map(|e| match e.kind {
                ConstKind::Int(v) => Some(v as u8),
                _ => None,
            }).collect();
            bytes.map(ConstKind::Str)
        }
        _ => None,
    }
}

impl Constant {
    /// The kind LLVM gives the aggregate or vector constant (`canonical`), if not this one's.
    pub(crate) fn canonical_kind(&self) -> Option<ConstKind> {
        canonical(self)
    }

    /// The constant in the form LLVM makes it take (`canonical`).
    pub(crate) fn canonical(self) -> Self {
        match canonical(&self) {
            Some(kind) => Self { ty: self.ty, kind },
            None => self,
        }
    }

    /// An integer of `width` bits: `v` truncated to them.
    pub fn int(width: u32, v: u128) -> Self {
        Self { ty: Type::Int(width), kind: ConstKind::Int(truncate(v, width)) }
    }

    pub fn bool(v: bool) -> Self {
        Self::int(1, u128::from(v))
    }

    /// `ptr null`
    pub fn null(addrspace: u32) -> Self {
        Self { ty: Type::Ptr(addrspace), kind: ConstKind::Null }
    }

    pub fn zero(ty: Type) -> Self {
        Self { ty, kind: ConstKind::Zero }
    }

    pub fn undef(ty: Type) -> Self {
        Self { ty, kind: ConstKind::Undef }
    }

    pub fn poison(ty: Type) -> Self {
        Self { ty, kind: ConstKind::Poison }
    }

    /// `ptr @name`
    pub fn global(name: impl Into<String>) -> Self {
        Self { ty: Type::PTR, kind: ConstKind::Global(name.into()) }
    }

    /// A `double` / `float` / `half`...: its bits.
    pub fn float(kind: FloatKind, bits: u128) -> Self {
        Self { ty: Type::Float(kind), kind: ConstKind::Float(bits) }
    }

    pub fn f64(v: f64) -> Self {
        Self::float(FloatKind::Double, u128::from(v.to_bits()))
    }

    pub fn f32(v: f32) -> Self {
        Self::float(FloatKind::Float, u128::from(v.to_bits()))
    }

    /// The integer's bits sign-extended from its width.
    pub fn as_signed(&self) -> Option<i128> {
        match (&self.ty, &self.kind) {
            (Type::Int(w), ConstKind::Int(v)) => Some(sign_extend(*v, *w)),
            _ => None,
        }
    }
}

/// `v`'s low `width` bits.
pub fn truncate(v: u128, width: u32) -> u128 {
    if width >= 128 { v } else { v & ((1u128 << width) - 1) }
}

/// `v`'s low `width` bits, sign-extended.
pub fn sign_extend(v: u128, width: u32) -> i128 {
    if width == 0 || width >= 128 {
        v as i128
    } else {
        let s = 128 - width;
        ((v << s) as i128) >> s
    }
}

impl Constant {
    /// The `blockaddress(@func, %block)`s the constant is or holds, as `(func, block)`.
    pub(crate) fn block_addresses(&self, out: &mut Vec<(String, String)>) {
        match &self.kind {
            ConstKind::BlockAddress(f, b) => out.push((f.clone(), b.clone())),
            ConstKind::Aggregate(es) => es.iter().for_each(|e| e.block_addresses(out)),
            ConstKind::Splat(e) => e.block_addresses(out),
            ConstKind::Expr(e) => match &**e {
                ConstExpr::Gep { base, indices, .. } => {
                    base.block_addresses(out);
                    indices.iter().for_each(|x| x.block_addresses(out));
                }
                ConstExpr::Cast { v, .. } => v.block_addresses(out),
                ConstExpr::Bin { a, b, .. } | ConstExpr::ICmp { a, b, .. } | ConstExpr::FCmp { a, b, .. } => {
                    a.block_addresses(out);
                    b.block_addresses(out);
                }
            },
            _ => {}
        }
    }

    /// Whether the constant is or holds `blockaddress(@func, %block)`.
    pub(crate) fn has_block_address(&self, func: &str, block: &str) -> bool {
        match &self.kind {
            ConstKind::BlockAddress(f, b) => f == func && b == block,
            ConstKind::Aggregate(es) => es.iter().any(|e| e.has_block_address(func, block)),
            ConstKind::Splat(e) => e.has_block_address(func, block),
            ConstKind::Expr(e) => match &**e {
                ConstExpr::Gep { base, indices, .. } => base.has_block_address(func, block) || indices.iter().any(|x| x.has_block_address(func, block)),
                ConstExpr::Cast { v, .. } => v.has_block_address(func, block),
                ConstExpr::Bin { a, b, .. } | ConstExpr::ICmp { a, b, .. } | ConstExpr::FCmp { a, b, .. } => {
                    a.has_block_address(func, block) || b.has_block_address(func, block)
                }
            },
            _ => false,
        }
    }
}

impl Constant {
    /// Every `blockaddress(@func, %from)` in the constant made one of `%to`, or with no `to` (the
    /// block gone) `inttoptr (i32 1 to ptr)` (LLVM's `~BasicBlock`).
    pub(crate) fn retarget_block(&mut self, func: &str, from: &str, to: Option<&str>) {
        match &mut self.kind {
            ConstKind::BlockAddress(f, b) if f == func && b == from => match to {
                Some(t) => *b = String::from(t),
                None => {
                    let one = Constant::int(32, 1);
                    *self = Constant { ty: self.ty.clone(), kind: ConstKind::Expr(Box::new(ConstExpr::Cast { op: CastOp::IntToPtr, v: one })) };
                }
            },
            ConstKind::Aggregate(es) => es.iter_mut().for_each(|e| e.retarget_block(func, from, to)),
            ConstKind::Splat(e) => e.retarget_block(func, from, to),
            ConstKind::Expr(e) => match &mut **e {
                ConstExpr::Gep { base, indices, .. } => {
                    base.retarget_block(func, from, to);
                    indices.iter_mut().for_each(|x| x.retarget_block(func, from, to));
                }
                ConstExpr::Cast { v, .. } => v.retarget_block(func, from, to),
                ConstExpr::Bin { a, b, .. } | ConstExpr::ICmp { a, b, .. } | ConstExpr::FCmp { a, b, .. } => {
                    a.retarget_block(func, from, to);
                    b.retarget_block(func, from, to);
                }
            },
            _ => {}
        }
    }
}
