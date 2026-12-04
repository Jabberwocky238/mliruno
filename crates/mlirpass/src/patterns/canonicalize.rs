use alloc::vec::Vec;

use mlirformat::{Attribute, Type};

use crate::{Body, MemrefLayout, OpId, PatternSet, ValueId};
use mlirformat::Trait;
use mlirformat::builtin;


pub fn memref_cast_foldable(src: &Type<'_>, dst: &Type<'_>) -> bool {
    let (Type::Shaped(s), Type::Shaped(d)) = (src, dst) else { return false };
    if s.kind != mlirformat::ShapedKind::MemRef || d.kind != s.kind || s.elem != d.elem {
        return false;
    }
    let (Some(ss), Some(ds)) = (&s.shape, &d.shape) else { return false };
    if ss.len() != ds.len() {
        return false;
    }
    let (Some((sst, so)), Some((dst_, doff))) = (s.strides_and_offset(), d.strides_and_offset()) else { return false };
    let more_static = |a: i64, b: i64| a == mlirformat::Dim::DYNAMIC && b != mlirformat::Dim::DYNAMIC;
    let dim = |x: &mlirformat::Dim| if let mlirformat::Dim::Static(n) = x { *n } else { mlirformat::Dim::DYNAMIC };
    !(ss.iter().zip(ds).any(|(a, b)| more_static(dim(a), dim(b))) || more_static(so, doff) || sst.iter().zip(&dst_).any(|(a, b)| more_static(*a, *b)))
}

pub fn memref_cast_compatible(a: &Type<'_>, b: &Type<'_>) -> bool {
    let (Type::Shaped(s), Type::Shaped(d)) = (a, b) else { return false };
    let space = |t: &mlirformat::Shaped<'_>| t.extras.iter().find(|x| !matches!(x, Attribute::Builtin { name, .. } if name == "strided" || name == "affine_map")).map(Attribute::owned);
    if s.elem != d.elem || space(s) != space(d) {
        return false;
    }
    let (Some(ss), Some(ds)) = (&s.shape, &d.shape) else { return false };
    if ss.len() != ds.len() {
        return false;
    }
    let ok = |x: i64, y: i64| x == mlirformat::Dim::DYNAMIC || y == mlirformat::Dim::DYNAMIC || x == y;
    let dim = |x: &mlirformat::Dim| if let mlirformat::Dim::Static(n) = x { *n } else { mlirformat::Dim::DYNAMIC };
    let (Some((sst, so)), Some((dst_, doff))) = (s.strides_and_offset(), d.strides_and_offset()) else { return false };
    let strides = sst.iter().zip(&dst_).zip(ss.iter().zip(ds)).all(|((x, y), (a, b))| dim(a) == 1 || dim(b) == 1 || ok(*x, *y));
    a == b || (ok(so, doff) && strides && ss.iter().zip(ds).all(|(x, y)| ok(dim(x), dim(y))))
}

impl<'a> Body<'a> {
    /// The op defining `v`, if it is a `T`, and it as one
    pub fn def_as<T: mlirformat::Op<'a>>(&self, v: ValueId) -> Option<(OpId, &T)> {
        let o = self.def_op(v)?;
        Some((o, self[o].typed::<T>()?))
    }

    /// The op defining `v`, if it is an op struct `T`
    pub fn def_of<T: mlirformat::Op<'a>>(&self, v: ValueId) -> Option<OpId> {
        self.def_op(v).filter(|o| self[*o].is::<T>())
    }

}


/// How an op is folded: MLIR's per-op `fold`, given the op and its operands' constants
pub type FoldFn = for<'a> fn(&mut Body<'a>, OpId, &[Option<Attribute<'a>>]) -> Fold<'a>;

/// An op struct with a folder (MLIR's `hasFolder`): the folder is handed out as a function, so
/// the fold may change the body the op struct is borrowed from
pub trait OpFold<'a, C: mlirformat::interfaces::Context>: mlirformat::interfaces::OpInterface<'a> {
    fn folder(&self) -> FoldFn;
}

impl<C: mlirformat::interfaces::Context> mlirformat::interfaces::Interface for dyn OpFold<'static, C> {
    type Dyn<'a> = dyn OpFold<'a, C> + 'a;
}

/// Implements [`OpFold`] for op structs, each folding with `folder(b, op, consts, kind)`, and
/// writes `register`, which records the implementations
macro_rules! op_folds {
    ($register:ident, $folder:path; $($($seg:ident)::+ => $kind:expr),* $(,)?) => {
        $(
            impl<'a> $crate::OpFold<'a, $crate::BodyCx> for $($seg)::+<'a> {
                fn folder(&self) -> $crate::FoldFn {
                    fn fold<'a>(b: &mut $crate::Body<'a>, op: $crate::OpId, c: &[Option<mlirformat::Attribute<'a>>]) -> $crate::Fold<'a> {
                        $folder(b, op, c, $kind)
                    }
                    fold
                }
            }
        )*

        pub(crate) fn $register(i: &mut mlirformat::interfaces::Implementations) {
            $(
                i.implement::<dyn $crate::OpFold<'static, $crate::BodyCx>>(<$($seg)::+<'static> as mlirformat::Op<'static>>::static_key(), |op| {
                    mlirformat::downcast_ref::<$($seg)::+<'_>>(op).map(|o| o as &dyn $crate::OpFold<'_, $crate::BodyCx>)
                });
            )*
        }
    };
}
pub(crate) use op_folds;

/// A folder of `op` alone, as [`op_folds!`] calls it: `f`, the op's own fold
pub(crate) fn by_op<'a>(b: &mut Body<'a>, op: OpId, _: &[Option<Attribute<'a>>], f: fn(&mut Body<'a>, OpId) -> Fold<'a>) -> Fold<'a> {
    f(b, op)
}

/// Records every op struct's [`OpFold`]
#[allow(unused_variables)]
pub fn implement_folds(i: &mut mlirformat::interfaces::Implementations) {
    implement_builtin_folds(i);
    #[cfg(feature = "dialect.quant")]
    crate::patterns::quant::implement_folds(i);
    #[cfg(feature = "dialect.ptr")]
    crate::patterns::ptr::implement_folds(i);
    #[cfg(feature = "dialect.bufferization")]
    crate::patterns::bufferization::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.gpu")]
    crate::patterns::gpu::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.scf")]
    crate::patterns::scf::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.memref")]
    crate::patterns::memref::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.affine")]
    crate::patterns::affine::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.complex")]
    crate::patterns::complex::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.index")]
    crate::patterns::index::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.llvm")]
    crate::patterns::llvm::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.shape")]
    crate::patterns::shape::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.linalg")]
    crate::patterns::linalg::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.tensor")]
    crate::patterns::tensor::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.tosa")]
    crate::patterns::tosa::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.arith")]
    crate::patterns::arith::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.math")]
    crate::patterns::math::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.vector")]
    crate::patterns::vector::canonicalize::implement_folds(i);
    #[cfg(feature = "dialect.spirv")]
    crate::patterns::spirv::canonicalize::implement_folds(i);
}

pub fn fold<'a>(body: &mut Body<'a>, op: OpId, consts: &[Option<Attribute<'a>>]) -> Fold<'a> {
    let ctx = body.ctx;
    match ctx.interfaces.implementations.cast::<dyn OpFold<'static, crate::BodyCx>>(&*body[op].op).map(|f| f.folder()) {
        Some(f) => f(body, op, consts),
        None => Fold::Failed,
    }
}

op_folds!(implement_builtin_folds, by_op;
    builtin::UnrealizedConversionCast => Body::fold_unrealized_cast,
);

impl<'a> Body<'a> {
    fn fold_unrealized_cast(&mut self, op: OpId) -> Fold<'a> {
        let (ins, outs) = (&self[op].operands(), &self[op].results);
        let values = |vs: &[ValueId]| Fold::Results(vs.iter().map(|v| Folded::Value(*v)).collect());
        if self.types(ins) == self.types(outs) {
            return values(ins);
        }
        let Some(inner) = ins.first().and_then(|v| self.def_op(*v)).filter(|d| self[*d].is::<builtin::UnrealizedConversionCast>()) else { return Fold::Failed };
        if self[inner].results != *ins || self.types(&self[inner].operands()) != self.types(outs) {
            return Fold::Failed;
        }
        values(&self[inner].operands())
    }
}

#[allow(unused_variables)]
#[allow(unused_mut)]
pub fn patterns() -> PatternSet {
    let mut set = PatternSet::default();
    #[cfg(feature = "dialect.amdgpu")]
    crate::AmdgpuCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.affine")]
    crate::AffineCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.arith")]
    crate::ArithCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.bufferization")]
    crate::BufferizationCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.cf")]
    crate::CfCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.complex")]
    crate::ComplexCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.acc")]
    crate::AccCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.mpi")]
    crate::MpiCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.omp")]
    crate::OmpCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.sparse_tensor")]
    crate::SparseTensorCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.func")]
    crate::FuncCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.gpu")]
    crate::GpuCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.linalg")]
    crate::LinalgCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.memref")]
    crate::MemrefCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.scf")]
    crate::ScfCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.shape")]
    crate::ShapeCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.spirv")]
    crate::SpirvCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.tensor")]
    crate::TensorCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.tosa")]
    crate::TosaCanon::canonicalization(&mut set);
    #[cfg(feature = "dialect.vector")]
    crate::VectorCanon::canonicalization(&mut set);
    set
}

#[derive(Debug, Clone, PartialEq)]
pub enum Folded<'a> {
    Value(ValueId),
    Attr(Attribute<'a>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Fold<'a> {
    Failed,
    InPlace,
    Results(Vec<Folded<'a>>),
}

impl<'a> From<Folded<'a>> for Fold<'a> {
    fn from(f: Folded<'a>) -> Self {
        Fold::Results(alloc::vec![f])
    }
}

impl<'a> From<Option<Folded<'a>>> for Fold<'a> {
    fn from(f: Option<Folded<'a>>) -> Self {
        f.map_or(Fold::Failed, Fold::from)
    }
}

impl<'a> From<ValueId> for Folded<'a> {
    fn from(v: ValueId) -> Self {
        Folded::Value(v)
    }
}

impl<'a> From<Attribute<'a>> for Folded<'a> {
    fn from(a: Attribute<'a>) -> Self {
        Folded::Attr(a)
    }
}

impl<'a> Body<'a> {
    pub fn constant_value(&self, op: OpId) -> Option<Attribute<'a>> {
        if !self.has(op, Trait::ConstantLike) {
            return None;
        }
        match self.dialect(op) {
            Some(d) => d.constant_value(self, op),
            None => self[op].get("value"),
        }
    }

    pub fn preserves_static(source: &Type<'_>, target: &Type<'_>) -> bool {
        use mlirformat::{Dim, ShapedKind};
        let (Type::Shaped(s), Type::Shaped(t)) = (source, target) else { return false };
        let (Some(ss), Some(ts)) = (&s.shape, &t.shape) else { return false };
        s.kind == ShapedKind::Tensor && t.kind == s.kind && s.elem == t.elem && s.extras == t.extras && ss.len() == ts.len() && !ss.iter().zip(ts).any(|(a, b)| matches!(a, Dim::Static(_)) && !matches!(b, Dim::Static(_)))
    }

    pub fn complex_constant(value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        let (Attribute::Array(parts), Type::Complex(part)) = (value, ty) else { return None };
        let typed = |a: &Attribute<'a>| matches!(a, Attribute::Int { ty: Some(t), .. } | Attribute::Float { ty: Some(t), .. } if t == &**part);
        (parts.len() == 2 && parts.iter().all(typed)).then(|| alloc::boxed::Box::new(mlirformat::complex::ConstantOp { value: value.clone(), complex: ty.clone(), ..Default::default() }) as alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>)
    }

    pub fn constant_of(&self, v: ValueId) -> Option<Attribute<'a>> {
        self.def_op(v).and_then(|o| self.constant_value(o))
    }

    pub fn int_constant(&self, v: ValueId) -> Option<i128> {
        Some(self.const_int(v)?.signed())
    }

    pub fn int_range(&self, v: ValueId) -> Option<IntRange> {
        let int = |a: &Attribute<'_>| mlirformat::Const::try_from(a).ok().and_then(|c| c.as_int());
        if let Some(c) = self.constant_of(v).as_ref().and_then(int) {
            return Some(IntRange { umin: c.unsigned(), umax: c.unsigned(), smin: c.signed(), smax: c.signed() });
        }
        self.inferred_range(v)
    }

    /// The range `InferIntRangeInterface` gives `v` from the op defining it, its operands of any
    /// value (`m_IntRangeWithoutZeroU` and kin)
    fn inferred_range(&self, v: ValueId) -> Option<IntRange> {
        use mlirformat::interfaces::infer_int_range_interface::InferIntRangeInterface;
        use mlirformat::interfaces::types::{ConstantIntRanges, IntegerValueRange};
        let crate::Def::Result(d, _) = self[v].def else { return None };
        let infer = self.iface::<dyn InferIntRangeInterface<'static, crate::BodyCx>>(d)?;
        let max = |w: u32| ConstantIntRanges { umin: mlirformat::ApInt::zero(w), umax: mlirformat::ApInt::all_ones(w), smin: mlirformat::ApInt::signed_min(w), smax: mlirformat::ApInt::signed_max(w) };
        let args: Vec<IntegerValueRange> = self[d].operands().iter().map(|o| match &self[*o].ty {
            Type::Integer { width, .. } => IntegerValueRange(Some(max(*width))),
            Type::Index => IntegerValueRange(Some(max(64))),
            _ => IntegerValueRange(None),
        }).collect();
        let mut found = None;
        infer.infer_result_ranges_from_optional(self, d, &args, &mut |r, range| {
            if r == v {
                found = range.0;
            }
        });
        found.map(|r| IntRange { umin: r.umin.unsigned(), umax: r.umax.unsigned(), smin: r.smin.signed(), smax: r.smax.signed() })
    }

    pub fn operand_constants(&self, op: OpId) -> Vec<Option<Attribute<'a>>> {
        self[op].operands().iter().map(|v| self.constant_of(*v)).collect()
    }

    pub fn fold(&mut self, op: OpId) -> Fold<'a> {
        if !self.registered(op) {
            return Fold::Failed;
        }
        let consts = self.operand_constants(op);
        self.fold_with(op, &consts)
    }

    pub fn fold_with(&mut self, op: OpId, consts: &[Option<Attribute<'a>>]) -> Fold<'a> {
        if !self.registered(op) {
            return Fold::Failed;
        }
        let consts = consts.to_vec();
        let own = fold(self, op, &consts);
        let to_self = matches!(&own, Fold::Results(r) if self[op].results.len() == 1 && r.first() == Some(&Folded::Value(self[op].results[0])));
        match own {
            Fold::Failed => self.fold_traits(op, &consts),
            _ if to_self => match self.fold_traits(op, &consts) {
                Fold::Failed => Fold::InPlace,
                f => f,
            },
            f => f,
        }
    }

    fn fold_traits(&mut self, op: OpId, consts: &[Option<Attribute<'a>>]) -> Fold<'a> {
        let traits = self[op].info.map_or(&[][..], |i| i.traits);
        for t in traits {
            let f = match t {
                Trait::IsCommutative => self.fold_commutative(op, consts),
                Trait::IsInvolution => self.fold_involution(op),
                Trait::IsIdempotent => self.fold_idempotent(op),
                _ => Fold::Failed,
            };
            if f != Fold::Failed {
                return f;
            }
        }
        self.fold_cast(op)
    }

    fn fold_commutative(&mut self, op: OpId, consts: &[Option<Attribute<'a>>]) -> Fold<'a> {
        let operands = self[op].operands();
        if operands.len() < 2 {
            return Fold::Failed;
        }
        let first = consts.iter().position(Option::is_some).unwrap_or(operands.len());
        let (head, tail) = operands.split_at(first);
        let tail_consts = &consts[first..];
        let mut moved: Vec<ValueId> = head.to_vec();
        moved.extend(tail.iter().zip(tail_consts).filter(|(_, c)| c.is_none()).map(|(v, _)| *v));
        moved.extend(tail.iter().zip(tail_consts).filter(|(_, c)| c.is_some()).map(|(v, _)| *v));
        if moved[..] == operands[..] {
            return Fold::Failed;
        }
        self.set_operands(op, moved);
        Fold::InPlace
    }

    /// Folds a cast (a `CastOpInterface`) of nothing: the operands of the results' types
    fn fold_cast(&self, op: OpId) -> Fold<'a> {
        if !self.implements::<dyn mlirformat::interfaces::cast_interfaces::CastOpInterface<'static, crate::BodyCx>>(op) {
            return Fold::Failed;
        }
        let d = &self[op];
        if d.operands().is_empty() || self.types(&d.operands()) != self.types(&d.results) {
            return Fold::Failed;
        }
        Fold::Results(d.operands().iter().map(|v| Folded::Value(*v)).collect())
    }

    fn fold_involution(&self, op: OpId) -> Fold<'a> {
        let [x] = self[op].operands()[..] else { return Fold::Failed };
        match self.def_op(x) {
            Some(inner) if self.same_kind(inner, op) => Folded::Value(self[inner].operands()[0]).into(),
            _ => Fold::Failed,
        }
    }

    fn fold_idempotent(&self, op: OpId) -> Fold<'a> {
        match self[op].operands()[..] {
            [x] => match self.def_op(x) {
                Some(inner) if self.same_kind(inner, op) => Folded::Value(x).into(),
                _ => Fold::Failed,
            },
            [x, y] if x == y => Folded::Value(x).into(),
            _ => Fold::Failed,
        }
    }

    /// The constant op of `value` and type `ty` the dialect of `op` makes
    pub fn materialize(&self, op: OpId, value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        self.dialect(op)?.materialize(value, ty)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntRange {
    pub umin: u128,
    pub umax: u128,
    pub smin: i128,
    pub smax: i128,
}

impl IntRange {
    pub fn without_zero_u(self) -> bool {
        self.umin > 0
    }

    pub fn without_zero_s(self) -> bool {
        self.smin > 0 || self.smax < 0
    }

    pub fn without_neg_one_s(self) -> bool {
        self.smin > -1 || self.smax < -1
    }

    pub fn unsigned_divisor(self) -> bool {
        self.without_zero_u()
    }

    pub fn signed_divisor(self) -> bool {
        self.without_zero_s() && self.without_neg_one_s()
    }
}
