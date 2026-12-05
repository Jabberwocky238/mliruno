//! What memref's and tensor's reshapes share (upstream `ReshapeOpsUtils`): reassociations, their
//! composition, the fold of an expand or collapse, and the patterns composing reshapes, generic
//! over whose reshape ops they are ([`Shapes`])

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;
use mlircontext::{Attribute, Const, Contains, Dim, OpId, ShapedKind, Type, ValueId, SSA};
use mlirformat::{arith, memref, tensor, Ofr};

use super::_slice::{ofr_int, ofr_parts};
use crate::analysis::MemrefLayout;
use crate::rewrite::{FoldResult, Folded, Pattern, Rewriter};

pub(crate) type Reassoc = Vec<Vec<i64>>;

#[derive(Clone, Copy)]
struct Range {
    l: i64,
    r: i64,
}

impl Range {
    fn within(self, n: i64) -> bool {
        self.l >= 0 && self.r <= n - 1
    }

    fn full(self) -> Vec<i64> {
        (self.l..=self.r).collect()
    }

    fn non_overlapping(self, o: Range) -> Vec<i64> {
        if self.r < o.l {
            let mut v = self.full();
            v.extend(o.full());
            return v;
        }
        let mut v: Vec<i64> = (self.l.min(o.l)..self.l.max(o.l)).collect();
        let (rs, re) = (self.r.min(o.r) + 1, self.r.max(o.r));
        if rs < re {
            v.extend(rs..=re);
        }
        v
    }
}

pub(crate) struct Reshape;

impl Reshape {
    pub(crate) fn attr<'a>(r: &Reassoc) -> Attribute<'a> {
        let int = |x: &i64| Attribute::Int { lit: mlircontext::Str::Owned(format!("{x}")), ty: None };
        Attribute::Array(r.iter().map(|g| Attribute::Array(g.iter().map(int).collect())).collect())
    }

    pub(crate) fn compose(producer: &Reassoc, consumer: &Reassoc) -> Option<Reassoc> {
        if producer.len() == consumer.len() {
            return None;
        }
        let (p, c) = if producer.len() < consumer.len() { (consumer, producer) } else { (producer, consumer) };
        if c.is_empty() {
            return Some(Vec::new());
        }
        if p.len() != c.iter().map(Vec::len).sum::<usize>() {
            return None;
        }
        Some(c.iter().map(|g| g.iter().flat_map(|i| p[*i as usize].iter().copied()).collect()).collect())
    }

    fn range_for_dynamic(src: &[i64], start: i64, greedy: bool) -> Option<Range> {
        let n = src.len() as i64;
        let mut it = Range { l: start, r: start };
        let mut res = None;
        while it.within(n) {
            if src[it.r as usize] == Dim::DYNAMIC {
                res = Some(it);
                break;
            }
            it.r += 1;
        }
        let mut res = res?;
        if greedy {
            res.r = n - 1;
        }
        Some(res)
    }

    fn range_for_size(src: &[i64], start: i64, target: i64, greedy: bool) -> Option<Range> {
        let n = src.len() as i64;
        let mut it = Range { l: start, r: start };
        let mut res = None;
        let mut prod: i64 = 1;
        while it.within(n) {
            let s = src[it.r as usize];
            if s == Dim::DYNAMIC {
                prod = 1;
                it = Range { l: it.r + 1, r: it.r + 1 };
                continue;
            }
            prod = prod.wrapping_mul(s);
            while prod > target && it.l != it.r {
                prod /= src[it.l as usize];
                it.l += 1;
            }
            if prod == target {
                res = Some(it);
                break;
            }
            it.r += 1;
        }
        let mut res = res?;
        if greedy {
            it.r += 1;
            while it.within(n) && src[it.r as usize] == 1 {
                res = it;
                it.r += 1;
            }
        }
        Some(res)
    }

    fn ranges(src: &[i64], tgt: &[i64]) -> Option<Vec<Range>> {
        let n = src.len() as i64;
        let mut out: Vec<Range> = Vec::new();
        let mut prev: Option<i64> = None;
        let mut s = 0i64;
        for (t, ts) in tgt.iter().enumerate() {
            let greedy = t == tgt.len() - 1;
            let r = if *ts == Dim::DYNAMIC { Self::range_for_dynamic(src, s, greedy) } else { Self::range_for_size(src, s, *ts, greedy) };
            let r = r.filter(|r| r.l >= 0 && r.l <= r.r && r.within(n))?;
            if r.l > s {
                if prev != Some(Dim::DYNAMIC) {
                    return None;
                }
                out.last_mut()?.r = r.l - 1;
            }
            prev = Some(*ts);
            s = r.r + 1;
            out.push(r);
        }
        if out.last()?.r < n - 1 {
            return None;
        }
        Some(out)
    }

    fn ranges_reversed(src: &[i64], tgt: &[i64]) -> Option<Vec<Range>> {
        let rs: Vec<i64> = src.iter().rev().copied().collect();
        let rt: Vec<i64> = tgt.iter().rev().copied().collect();
        let n = src.len() as i64;
        let mut out: Vec<Range> = Self::ranges(&rs, &rt)?.into_iter().map(|r| Range { l: n - 1 - r.r, r: n - 1 - r.l }).collect();
        out.reverse();
        Some(out)
    }

    pub(crate) fn for_collapse(src: &[i64], tgt: &[i64]) -> Option<Reassoc> {
        if src.len() <= tgt.len() {
            return None;
        }
        if tgt.is_empty() {
            return src.iter().all(|s| *s == 1 || *s == Dim::DYNAMIC).then(Vec::new);
        }
        let fwd = Self::ranges(src, tgt)?;
        let rev = Self::ranges_reversed(src, tgt)?;
        if fwd.len() != tgt.len() || rev.len() != tgt.len() {
            return None;
        }
        let mut out = Vec::new();
        for (f, r) in fwd.iter().zip(&rev) {
            if f.non_overlapping(*r).iter().any(|i| src[*i as usize] != 1) {
                return None;
            }
            out.push(f.full());
        }
        Some(out)
    }

    fn non_identity(t: &Type<'_>) -> bool {
        matches!(t, Type::Shaped(s) if s.kind == ShapedKind::MemRef && !s.identity_layout())
    }

    fn rank(t: &Type<'_>) -> usize {
        t.shape().map_or(0, <[Dim]>::len)
    }
}

/// The groups of a reshape's `reassociation` attribute
pub(crate) fn reassoc_of(a: &Attribute<'_>) -> Reassoc {
    let int = |a: &Attribute<'_>| if let Attribute::Int { lit, .. } = a { lit.parse().ok() } else { None };
    match a {
        Attribute::Array(gs) => gs.iter().map(|g| if let Attribute::Array(xs) = g { xs.iter().filter_map(int).collect() } else { Vec::new() }).collect(),
        _ => Vec::new(),
    }
}

/// Whether a cast between memref types `a` and `b` is valid (upstream
/// `memref::CastOp::areCastCompatible`)
fn memref_cast_compatible(a: &Type<'_>, b: &Type<'_>) -> bool {
    let (Type::Shaped(s), Type::Shaped(d)) = (a, b) else { return false };
    let space = |t: &mlircontext::Shaped<'_>| t.extras.iter().find(|x| !matches!(x, Attribute::Builtin { name, .. } if name == "strided" || name == "affine_map")).map(Attribute::owned);
    if s.elem != d.elem || space(s) != space(d) {
        return false;
    }
    let (Some(ss), Some(ds)) = (&s.shape, &d.shape) else { return false };
    if ss.len() != ds.len() {
        return false;
    }
    let ok = |x: i64, y: i64| x == Dim::DYNAMIC || y == Dim::DYNAMIC || x == y;
    let dim = |x: &Dim| if let Dim::Static(n) = x { *n } else { Dim::DYNAMIC };
    let (Some((sst, so)), Some((dst_, doff))) = (s.strides_and_offset(), d.strides_and_offset()) else { return false };
    let strides = sst.iter().zip(&dst_).zip(ss.iter().zip(ds)).all(|((x, y), (a, b))| dim(a) == 1 || dim(b) == 1 || ok(*x, *y));
    a == b || (ok(so, doff) && strides && ss.iter().zip(ds).all(|(x, y)| ok(dim(x), dim(y))))
}

/// The groups of reshape `op`
pub(crate) fn reassociation<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Reassoc {
    mlirformat::Registry::prop(ssa.op(op), "reassociation").as_ref().map(reassoc_of).unwrap_or_default()
}

/// The output shape of expand `op`: its static output shape, its dynamic sizes where dynamic
pub(crate) fn mixed_output_shape<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<Ofr> {
    let statics = mlirformat::Registry::prop(ssa.op(op), "static_output_shape").as_ref().and_then(Attribute::dense_values).unwrap_or_default();
    let mut dynamic = ssa.operands(op)[1..].iter();
    statics.into_iter().map(|s| if s == Dim::DYNAMIC { Ofr::V(*dynamic.next().expect("dynamic")) } else { Ofr::C(s) }).collect()
}

/// Whose reshape ops (expand, collapse, cast) a reshape fold or pattern works on: tensor's
/// ([`TensorShapes`]) or memref's ([`MemrefShapes`])
pub(crate) trait Shapes<'a, O> {
    /// The expand that defines `v`
    fn expand_of(ssa: &SSA<'a, O>, v: ValueId) -> Option<OpId>;

    /// The collapse that defines `v`
    fn collapse_of(ssa: &SSA<'a, O>, v: ValueId) -> Option<OpId>;

    fn is_expand(op: &O) -> bool;

    fn is_collapse(op: &O) -> bool;

    /// `op` replaced by a collapse of `src` by `r`, of type `ty`
    fn collapse(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, r: &Reassoc, ty: Type<'a>);

    /// `op` replaced by an expand of `src` by `r` to the `shape` of a `ty`
    fn expand(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, r: &Reassoc, shape: &[Ofr], ty: Type<'a>);

    /// `op` replaced by a cast of `src` to `ty`
    fn cast(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, ty: Type<'a>);
}

fn def_of<O: mlircontext::Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

/// The parts of an expand: the dynamic sizes of `shape` and its static array
fn expand_shape<'a>(shape: &[Ofr]) -> (Vec<ValueId>, Attribute<'a>) {
    ofr_parts(shape)
}

/// tensor's reshape ops
pub(crate) struct TensorShapes;

impl<'a, O: mlirformat::Registry<'a> + Contains<tensor::ExpandShapeOp<'a>> + Contains<tensor::CollapseShapeOp<'a>> + Contains<tensor::CastOp<'a>>> Shapes<'a, O> for TensorShapes {
    fn expand_of(ssa: &SSA<'a, O>, v: ValueId) -> Option<OpId> {
        def_of::<O, tensor::ExpandShapeOp<'a>>(ssa, v)
    }

    fn collapse_of(ssa: &SSA<'a, O>, v: ValueId) -> Option<OpId> {
        def_of::<O, tensor::CollapseShapeOp<'a>>(ssa, v)
    }

    fn is_expand(op: &O) -> bool {
        Contains::<tensor::ExpandShapeOp<'a>>::as_op(op).is_some()
    }

    fn is_collapse(op: &O) -> bool {
        Contains::<tensor::CollapseShapeOp<'a>>::as_op(op).is_some()
    }

    fn collapse(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, r: &Reassoc, ty: Type<'a>) {
        let parts = tensor::CollapseShapeOpParts { src, src_ty: rw.ssa().value_type(src).clone(), result: ty };
        rw.replace_with(op, tensor::CollapseShapeOp { reassociation: Reshape::attr(r) }, tensor::CollapseShapeOp::state(parts, Vec::new(), None));
    }

    fn expand(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, r: &Reassoc, shape: &[Ofr], ty: Type<'a>) {
        let (output_shape, static_output_shape) = expand_shape(shape);
        let parts = tensor::ExpandShapeOpParts { src, output_shape, src_ty: rw.ssa().value_type(src).clone(), output_shape_ty: Type::Index, result: ty };
        rw.replace_with(op, tensor::ExpandShapeOp { reassociation: Reshape::attr(r), static_output_shape }, tensor::ExpandShapeOp::state(parts, Vec::new(), None));
    }

    fn cast(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, ty: Type<'a>) {
        let parts = tensor::CastOpParts { source: src, source_ty: rw.ssa().value_type(src).clone(), dest: ty };
        rw.replace_with(op, tensor::CastOp::default(), tensor::CastOp::state(parts, Vec::new(), None));
    }
}

/// memref's reshape ops
pub(crate) struct MemrefShapes;

impl<'a, O: mlirformat::Registry<'a> + Contains<memref::ExpandShapeOp<'a>> + Contains<memref::CollapseShapeOp<'a>> + Contains<memref::CastOp<'a>>> Shapes<'a, O> for MemrefShapes {
    fn expand_of(ssa: &SSA<'a, O>, v: ValueId) -> Option<OpId> {
        def_of::<O, memref::ExpandShapeOp<'a>>(ssa, v)
    }

    fn collapse_of(ssa: &SSA<'a, O>, v: ValueId) -> Option<OpId> {
        def_of::<O, memref::CollapseShapeOp<'a>>(ssa, v)
    }

    fn is_expand(op: &O) -> bool {
        Contains::<memref::ExpandShapeOp<'a>>::as_op(op).is_some()
    }

    fn is_collapse(op: &O) -> bool {
        Contains::<memref::CollapseShapeOp<'a>>::as_op(op).is_some()
    }

    fn collapse(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, r: &Reassoc, ty: Type<'a>) {
        let parts = memref::CollapseShapeOpParts { src, src_ty: rw.ssa().value_type(src).clone(), result: ty };
        rw.replace_with(op, memref::CollapseShapeOp { reassociation: Reshape::attr(r) }, memref::CollapseShapeOp::state(parts, Vec::new(), None));
    }

    fn expand(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, r: &Reassoc, shape: &[Ofr], ty: Type<'a>) {
        let (output_shape, static_output_shape) = expand_shape(shape);
        let parts = memref::ExpandShapeOpParts { src, output_shape, src_ty: rw.ssa().value_type(src).clone(), output_shape_ty: Type::Index, result: ty };
        rw.replace_with(op, memref::ExpandShapeOp { reassociation: Reshape::attr(r), static_output_shape }, memref::ExpandShapeOp::state(parts, Vec::new(), None));
    }

    fn cast(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, ty: Type<'a>) {
        let parts = memref::CastOpParts { source: src, source_ty: rw.ssa().value_type(src).clone(), dest: ty };
        rw.replace_with(op, memref::CastOp::default(), memref::CastOp::state(parts, Vec::new(), None));
    }
}

/// Folds the `D` reshape `op` (an expand, `expand`, or a collapse) of a constant or of its inverse
pub(crate) fn fold_reshape<'a, O: mlircontext::Registry, D: Shapes<'a, O>>(ssa: &SSA<'a, O>, op: OpId, expand: bool, src_const: Option<&Attribute<'a>>) -> FoldResult<'a>
where
    O: mlirformat::Registry<'a>,
{
    let (src, res) = (ssa.operand(op, 0), ssa.result(op, 0));
    let res_ty = ssa.value_type(res);
    if ssa.value_type(src) == res_ty {
        return Folded::Value(src).into();
    }
    let static_res = res_ty.dims().is_some_and(|d| !d.contains(&Dim::DYNAMIC));
    if let Some(c) = src_const.and_then(|a| Const::try_from(a).ok()).filter(|c| c.elements && static_res) {
        return Folded::Attr(Const { ty: res_ty.clone(), ..c }.into()).into();
    }
    let inverse = if expand { D::collapse_of(ssa, src) } else { D::expand_of(ssa, src) };
    let Some(p) = inverse else { return FoldResult::Failed };
    let psrc = ssa.operand(p, 0);
    if ssa.value_type(psrc) != res_ty {
        return FoldResult::Failed;
    }
    let shape = ssa.value_type(psrc).dims().unwrap_or_default();
    let dynamic = |s: &[i64]| s.iter().filter(|x| **x == Dim::DYNAMIC).count();
    if dynamic(&shape) < 2 {
        return Folded::Value(psrc).into();
    }
    let r = reassociation(ssa, op);
    if r != reassociation(ssa, p) {
        return FoldResult::Failed;
    }
    if Reshape::rank(ssa.value_type(psrc)) < Reshape::rank(ssa.value_type(ssa.result(p, 0))) {
        return Folded::Value(psrc).into();
    }
    if r.iter().all(|g| g.first().is_none_or(|f| dynamic(&shape[*f as usize..*f as usize + g.len()]) < 2)) {
        return Folded::Value(psrc).into();
    }
    FoldResult::Failed
}

/// `a * b` of two indices, at the insertion point
fn index_mul<'a, O: mlircontext::Registry + Contains<arith::MulI<'a>>>(rw: &mut Rewriter<'_, 'a, O>, lhs: ValueId, rhs: ValueId) -> ValueId {
    let state = arith::MulI::state(arith::MulIParts { lhs, rhs, result: Type::Index }, Vec::new(), None);
    rw.put(arith::MulI { overflow_flags: Some(Attribute::dialect("arith.overflow", "<nsw>")) }, state)
}

/// What the reshape patterns ask of a registry besides `D`'s ops
pub(crate) trait ReshapeRegistry<'a>: mlirformat::Registry<'a> + Contains<arith::Constant<'a>> + Contains<arith::MulI<'a>> {}

impl<'a, O: mlirformat::Registry<'a> + Contains<arith::Constant<'a>> + Contains<arith::MulI<'a>>> ReshapeRegistry<'a> for O {}

/// `expand(expand(x))` → `expand(x)` (upstream `ComposeReassociativeReshapeOps` of expands)
pub(crate) struct ComposeExpandOfExpand<D>(PhantomData<D>);

/// `collapse(collapse(x))` → `collapse(x)` (upstream `ComposeReassociativeReshapeOps` of collapses)
pub(crate) struct ComposeCollapseOfCollapse<D>(PhantomData<D>);

/// The composition of two reshapes of a kind into one: `op` (an expand when `expand`)
fn compose_reassociative<'a, O: ReshapeRegistry<'a>, D: Shapes<'a, O>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, expand: bool) -> bool {
    let b = rw.ssa();
    let v = b.operand(op, 0);
    let Some(s) = (if expand { D::expand_of(b, v) } else { D::collapse_of(b, v) }) else { return false };
    let res = b.result(op, 0);
    if Reshape::non_identity(b.value_type(b.operand(s, 0))) || Reshape::non_identity(b.value_type(v)) || Reshape::non_identity(b.value_type(res)) {
        return false;
    }
    let Some(r) = Reshape::compose(&reassociation(b, s), &reassociation(b, op)) else { return false };
    let ty = b.value_type(res).clone();
    let src = b.operand(s, 0);
    if expand {
        let shape = mixed_output_shape(b, op);
        D::expand(rw, op, src, &r, &shape, ty);
    } else {
        D::collapse(rw, op, src, &r, ty);
    }
    true
}

impl<'a, O: ReshapeRegistry<'a>, D: Shapes<'a, O>> Pattern<'a, O> for ComposeExpandOfExpand<D> {
    const NAME: &'static str = "ComposeExpandOfExpand";

    fn matches(op: &O) -> bool {
        D::is_expand(op)
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        compose_reassociative::<O, D>(rw, op, true)
    }
}

impl<'a, O: ReshapeRegistry<'a>, D: Shapes<'a, O>> Pattern<'a, O> for ComposeCollapseOfCollapse<D> {
    const NAME: &'static str = "ComposeCollapseOfCollapse";

    fn matches(op: &O) -> bool {
        D::is_collapse(op)
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        compose_reassociative::<O, D>(rw, op, false)
    }
}

/// `collapse(expand(x))` → one reshape or a cast (upstream `ComposeCollapseOfExpandOp`)
pub(crate) struct ComposeCollapseOfExpand<D>(PhantomData<D>);

impl<'a, O: ReshapeRegistry<'a>, D: Shapes<'a, O>> Pattern<'a, O> for ComposeCollapseOfExpand<D> {
    const NAME: &'static str = "ComposeCollapseOfExpandOp";

    fn matches(op: &O) -> bool {
        D::is_collapse(op)
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(e) = D::expand_of(b, b.operand(op, 0)) else { return false };
        let src = b.operand(e, 0);
        let (st, rt) = (b.value_type(src).clone(), b.value_type(b.result(op, 0)).clone());
        if Reshape::non_identity(b.value_type(b.operand(op, 0))) || Reshape::non_identity(&st) || Reshape::non_identity(b.value_type(b.result(e, 0))) {
            return false;
        }
        let (sr, rr) = (Reshape::rank(&st), Reshape::rank(&rt));
        if st == rt {
            return false;
        }
        let (higher, lower) = if sr > rr { (reassociation(b, e), reassociation(b, op)) } else { (reassociation(b, op), reassociation(b, e)) };
        let mut at = 0;
        let mut composed: Reassoc = Vec::new();
        for low in &lower {
            let Some(&last) = low.last() else { return false };
            let mut group = Vec::new();
            while at < higher.len() {
                let right = *higher[at].last().expect("non-empty");
                if right > last {
                    return false;
                }
                group.push(at as i64);
                at += 1;
                if right == last {
                    break;
                }
            }
            composed.push(group);
        }
        if sr > rr {
            D::collapse(rw, op, src, &composed, rt);
        } else if sr < rr {
            let orig = mixed_output_shape(b, e);
            let groups = reassociation(b, op);
            rw.set_before(op);
            let mut shape = Vec::new();
            for g in groups {
                let mut statics = 1i64;
                let mut dynamic = Vec::new();
                for i in g {
                    match ofr_int(rw.ssa(), orig[i as usize]) {
                        Some(c) => statics = statics.wrapping_mul(c),
                        None => dynamic.push(orig[i as usize]),
                    }
                }
                if dynamic.is_empty() {
                    shape.push(Ofr::C(statics));
                    continue;
                }
                let val = |o: &Ofr| if let Ofr::V(v) = o { *v } else { unreachable!("a dynamic size is a value") };
                let mut acc = val(&dynamic[0]);
                for v in &dynamic[1..] {
                    acc = index_mul(rw, acc, val(v));
                }
                if statics != 1 {
                    let k = rw.put(arith::Constant { value: Attribute::index(statics) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None));
                    acc = index_mul(rw, acc, k);
                }
                shape.push(Ofr::V(acc));
            }
            D::expand(rw, op, src, &composed, &shape, rt);
        } else {
            D::cast(rw, op, src, rt);
        }
        true
    }
}

/// `expand(collapse(x))` → one reshape or a cast (upstream `ComposeExpandOfCollapseOp`)
pub(crate) struct ComposeExpandOfCollapse<D>(PhantomData<D>);

fn find_collapse(src_r: &Reassoc, res_r: &Reassoc, src: &[i64], res: &[i64]) -> Option<Reassoc> {
    if src_r.is_empty() {
        return Reshape::for_collapse(src, res);
    }
    let dynamic = |s: &[i64]| s.iter().filter(|x| **x == Dim::DYNAMIC).count();
    let mut out = Vec::new();
    for (si, ri) in src_r.iter().zip(res_r) {
        let (sf, rf) = (si[0] as usize, ri[0] as usize);
        let (ss, rs) = (&src[sf..sf + si.len()], &res[rf..rf + ri.len()]);
        if dynamic(ss) >= 2 && dynamic(rs) >= 2 {
            return None;
        }
        if ss.len() == rs.len() {
            if ss != rs {
                return None;
            }
            out.extend((0..ss.len()).map(|k| vec![(sf + k) as i64]));
            continue;
        }
        for g in Reshape::for_collapse(ss, rs)? {
            out.push(g.iter().map(|i| i + sf as i64).collect());
        }
    }
    Some(out)
}

impl<'a, O: ReshapeRegistry<'a>, D: Shapes<'a, O>> Pattern<'a, O> for ComposeExpandOfCollapse<D> {
    const NAME: &'static str = "ComposeExpandOfCollapseOp";

    fn matches(op: &O) -> bool {
        D::is_expand(op)
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(c) = D::collapse_of(b, b.operand(op, 0)) else { return false };
        let src = b.operand(c, 0);
        let (st, rt) = (b.value_type(src).clone(), b.value_type(b.result(op, 0)).clone());
        if Reshape::non_identity(b.value_type(b.operand(op, 0))) || Reshape::non_identity(&st) || Reshape::non_identity(b.value_type(b.result(c, 0))) {
            let fixed = st.dims().is_some_and(|d| d.iter().all(|x| *x != Dim::DYNAMIC));
            if fixed && memref_cast_compatible(&st, &rt) {
                D::cast(rw, op, src, rt);
                return true;
            }
            return false;
        }
        let (sr, rr) = (Reshape::rank(&st), Reshape::rank(&rt));
        if sr == rr {
            return false;
        }
        let (src_r, res_r) = (reassociation(b, c), reassociation(b, op));
        let (ss, rs) = (st.dims().unwrap_or_default(), rt.dims().unwrap_or_default());
        if sr > rr {
            let Some(composed) = find_collapse(&src_r, &res_r, &ss, &rs) else { return false };
            D::collapse(rw, op, src, &composed, rt);
            return true;
        }
        let Some(composed) = find_collapse(&res_r, &src_r, &rs, &ss) else { return false };
        let shape = mixed_output_shape(b, op);
        D::expand(rw, op, src, &composed, &shape, rt);
        true
    }
}
