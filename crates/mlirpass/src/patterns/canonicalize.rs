use alloc::vec::Vec;

use mlirformat::{Attribute, NamedAttr, Type};

use crate::{Body, MemrefLayout, OpData, OpId, PatternSet, ValueId};
use mlirformat::Trait;
use mlirformat::builtin;

impl<'a> OpData<'a> {
    pub fn operands(mut self, v: &[ValueId]) -> Self {
        self.operands = v.to_vec().into();
        self
    }

    pub fn with(mut self, name: &str, value: Attribute<'a>) -> Self {
        self.set(name, value);
        self
    }

    pub fn flag(mut self, name: &str) -> Self {
        self.set(name, Attribute::Unit);
        self
    }

    pub fn attrs(mut self, a: Vec<NamedAttr<'a>>) -> Self {
        for n in a {
            self.set(&n.name, n.value.unwrap_or(Attribute::Unit));
        }
        self
    }
}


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

    pub fn def_named(&self, v: ValueId, name: &str) -> Option<OpId> {
        self.def_op(v).filter(|o| self[*o].name() == name)
    }
}

pub fn fold<'a>(body: &mut Body<'a>, op: OpId, consts: &[Option<Attribute<'a>>]) -> Fold<'a> {
    match body[op].name().split_once('.').map(|(ns, _)| ns) {
        #[cfg(feature = "dialect.arith")]
        Some("arith") => crate::ArithFolder { b: body, op, c: consts }.fold(),
        #[cfg(feature = "dialect.math")]
        Some("math") => crate::ArithFolder { b: body, op, c: consts }.math(),
        #[cfg(feature = "dialect.scf")]
        Some("scf") => crate::ScfCanon::fold(body, op),
        #[cfg(feature = "dialect.bufferization")]
        Some("bufferization") => crate::BufferizationCanon::fold(body, op),
        #[cfg(feature = "dialect.gpu")]
        Some("gpu") => crate::GpuCanon::fold(body, op),
        Some("builtin") => body.fold_unrealized_cast(op),
        #[cfg(feature = "dialect.affine")]
        Some("affine") => crate::AffineCanon::fold(body, op),
        #[cfg(feature = "dialect.memref")]
        Some("memref") => crate::MemrefCanon::fold(body, op),
        #[cfg(feature = "dialect.llvm")]
        Some("llvm") => crate::LlvmCanon::fold(body, op, consts),
        #[cfg(feature = "dialect.vector")]
        Some("vector") => crate::VectorFolder { b: body, op, c: consts }.fold(),
        #[cfg(feature = "dialect.index")]
        Some("index") => crate::IndexCanon::fold(body, op, consts),
        #[cfg(feature = "dialect.ptr")]
        Some("ptr") => crate::PtrCanon::fold(body, op, consts),
        #[cfg(feature = "dialect.quant")]
        Some("quant") => crate::QuantCanon::fold(body, op),
        #[cfg(feature = "dialect.complex")]
        Some("complex") => crate::ComplexCanon::fold(body, op, consts),
        #[cfg(feature = "dialect.shape")]
        Some("shape") => crate::ShapeCanon::fold(body, op, consts),
        #[cfg(feature = "dialect.tensor")]
        Some("tensor") => crate::TensorCanon::fold(body, op, consts),
        #[cfg(feature = "dialect.tosa")]
        Some("tosa") => crate::TosaCanon::fold(body, op, consts),
        #[cfg(feature = "dialect.linalg")]
        Some("linalg") => crate::LinalgCanon::fold(body, op, consts),
        #[cfg(feature = "dialect.spirv")]
        Some("spirv") => crate::SpirvFolder { b: body, op, c: consts }.fold(),
        _ => match body.ctx.interfaces.of(&body[op].name()) {
            Some(i) => i.fold(body, op, consts),
            None => Fold::Failed,
        },
    }
}

impl<'a> Body<'a> {
    fn fold_unrealized_cast(&self, op: OpId) -> Fold<'a> {
        if !self[op].is::<builtin::UnrealizedConversionCast>() {
            return Fold::Failed;
        }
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
pub fn materialize<'a>(ns: &str, value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
    match ns {
        #[cfg(feature = "dialect.arith")]
        "arith" => crate::ArithCanon::materialize(value, ty),
        #[cfg(feature = "dialect.math")]
        "math" if value.is_poison() => Some(alloc::boxed::Box::new(mlirformat::ub::PoisonOp::new(Some(value.clone()), ty.clone()))),
        #[cfg(feature = "dialect.math")]
        "math" => crate::ArithCanon::materialize(value, ty),
        #[cfg(feature = "dialect.affine")]
        "affine" => crate::AffineCanon::materialize(value, ty),
        #[cfg(feature = "dialect.memref")]
        "memref" => crate::MemrefCanon::materialize(value, ty),
        #[cfg(feature = "dialect.llvm")]
        "llvm" => crate::LlvmCanon::materialize(value, ty),
        #[cfg(feature = "dialect.vector")]
        "vector" => crate::VectorCanon::materialize(value, ty),
        #[cfg(feature = "dialect.shape")]
        "shape" => crate::ShapeCanon::materialize(value, ty),
        #[cfg(any(feature = "dialect.tensor", feature = "dialect.linalg"))]
        "tensor" | "linalg" => crate::ArithCanon::materialize(value, ty).or_else(|| Body::complex_constant(value, ty)),
        #[cfg(feature = "dialect.tosa")]
        "tosa" => crate::TosaCanon::materialize(value, ty),
        #[cfg(feature = "dialect.spirv")]
        "spirv" => crate::SpirvCanon::materialize(value, ty),
        #[cfg(feature = "dialect.index")]
        "index" => crate::IndexCanon::materialize(value, ty),
        #[cfg(feature = "dialect.complex")]
        "complex" => crate::ComplexCanon::materialize(value, ty),
        #[cfg(feature = "dialect.emitc")]
        "emitc" => Some(alloc::boxed::Box::new(mlirformat::emitc::ConstantOp::new(value.clone(), ty.clone()))),
        #[cfg(feature = "dialect.ub")]
        "ub" => value.is_poison().then(|| alloc::boxed::Box::new(mlirformat::ub::PoisonOp::new(Some(value.clone()), ty.clone())) as alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>),
        _ => None,
    }
}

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
    #[cfg(feature = "dialect.test")]
    crate::TestCanon::canonicalization(&mut set);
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
        (parts.len() == 2 && parts.iter().all(typed)).then(|| alloc::boxed::Box::new(mlirformat::complex::ConstantOp::new(value.clone(), ty.clone())) as alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>)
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
        let op = self.def_named(v, "test.with_bounds")?;
        let bound = |n: &str| self[op].get(n).as_ref().and_then(int);
        Some(IntRange { umin: bound("umin")?.unsigned(), umax: bound("umax")?.unsigned(), smin: bound("smin")?.signed(), smax: bound("smax")?.signed() })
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
                Trait::CastOpInterface => self.fold_cast(op),
                _ => Fold::Failed,
            };
            if f != Fold::Failed {
                return f;
            }
        }
        Fold::Failed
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

    fn fold_cast(&self, op: OpId) -> Fold<'a> {
        let d = &self[op];
        if d.operands().is_empty() || self.types(&d.operands()) != self.types(&d.results) {
            return Fold::Failed;
        }
        Fold::Results(d.operands().iter().map(|v| Folded::Value(*v)).collect())
    }

    fn fold_involution(&self, op: OpId) -> Fold<'a> {
        let [x] = self[op].operands()[..] else { return Fold::Failed };
        match self.def_op(x) {
            Some(inner) if self[inner].name() == self[op].name() => Folded::Value(self[inner].operands()[0]).into(),
            _ => Fold::Failed,
        }
    }

    fn fold_idempotent(&self, op: OpId) -> Fold<'a> {
        match self[op].operands()[..] {
            [x] => match self.def_op(x) {
                Some(inner) if self[inner].name() == self[op].name() => Folded::Value(x).into(),
                _ => Fold::Failed,
            },
            [x, y] if x == y => Folded::Value(x).into(),
            _ => Fold::Failed,
        }
    }

    pub fn materialize(&self, of: &str, value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        materialize(of.split_once('.').map_or(of, |(ns, _)| ns), value, ty).or_else(|| self.ctx.interfaces.of(of).and_then(|i| i.materialize(value, ty)))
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
