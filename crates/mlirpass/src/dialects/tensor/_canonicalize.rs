use mlirformat::interfaces::destination_style_op_interface::DestinationStyleOpInterface;
use crate::patterns::slice;
use crate::patterns::slice::ofr_fold_list;
use crate::patterns::slice::ofr_in_bounds;
use crate::patterns::slice::ofr_split;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{arith, tensor, Attribute, Dim, Shaped, ShapedKind, Type};
use crate::patterns::slice::ofr_mixed;

use crate::{ComposeCollapseOfExpand, ComposeExpandOfCollapse, ComposeReassociative, Reassoc, Reshape};
use mlirformat::interfaces::types::Ofr;
use crate::{Body, Fold, Folded, Mapping, OpId, Rewriter, ValueId};
use mlirformat::{AffineExpr, AffineMap, Const, Trait};
use mlirformat::{linalg, scf};

struct Tn;

impl Tn {
    fn ranked<'x, 'a>(t: &'x Type<'a>) -> Option<&'x Shaped<'a>> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Tensor && s.shape.is_some() => Some(s),
            _ => None,
        }
    }

    fn tensor<'a>(dims: &[i64], elem: Type<'a>, extras: Vec<Attribute<'a>>) -> Type<'a> {
        let shape = dims.iter().map(|d| if *d == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(*d) }).collect();
        Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Tensor, shape: Some(shape), elem: elem.into(), extras }))
    }

    fn with_dims<'a>(t: &Shaped<'a>, dims: &[i64]) -> Type<'a> {
        Self::tensor(dims, (*t.elem).clone(), t.extras.clone())
    }

    fn static_shape(t: &Type<'_>) -> bool {
        t.dims().is_some_and(|d| !d.contains(&Dim::DYNAMIC))
    }

    fn join<'a>(one: &Type<'a>, two: &Type<'a>) -> Option<Type<'a>> {
        let (Some(a), Some(b)) = (one.dims(), two.dims()) else {
            return Some(if one.dims().is_none() { two.clone() } else { one.clone() });
        };
        if a.len() != b.len() {
            return None;
        }
        let mut join = Vec::new();
        for (x, y) in a.iter().zip(&b) {
            join.push(match (*x, *y) {
                (Dim::DYNAMIC, y) => y,
                (x, Dim::DYNAMIC) => x,
                (x, y) if x == y => x,
                _ => return None,
            });
        }
        Some(Self::tensor(&join, one.element_type().clone(), Vec::new()))
    }

    fn rank_reduction_mask(orig: &[i64], reduced: &[i64], match_dynamic: bool) -> Option<Vec<usize>> {
        let mut unused = Vec::new();
        let mut j = 0;
        for (i, o) in orig.iter().enumerate() {
            if match_dynamic && j < reduced.len() && *o != 1 && (reduced[j] == Dim::DYNAMIC || *o == Dim::DYNAMIC) {
                j += 1;
                continue;
            }
            if j < reduced.len() && *o == reduced[j] {
                j += 1;
                continue;
            }
            unused.push(i);
            if *o != 1 {
                return None;
            }
        }
        (j == reduced.len()).then_some(unused)
    }

    fn rank_reduced(orig: &Type<'_>, cand: &Type<'_>) -> bool {
        let (Some(o), Some(c)) = (orig.dims(), cand.dims()) else { return false };
        o.len() >= c.len() && Self::rank_reduction_mask(&o, &c, false).is_some() && orig.element_type() == cand.element_type()
    }

    fn slice_type<'a>(src: &Shaped<'a>, sizes: &[Ofr]) -> Type<'a> {
        let dims: Vec<i64> = sizes.iter().map(|s| if let Ofr::C(c) = s { *c } else { Dim::DYNAMIC }).collect();
        Self::with_dims(src, &dims)
    }

    fn slice_type_dropping<'a>(src: &Shaped<'a>, original: &[Ofr], sizes: &[Ofr], result: &Type<'a>) -> Type<'a> {
        let inferred = Self::slice_type(src, sizes);
        let (shape, rshape) = (inferred.dims().unwrap_or_default(), result.dims().unwrap_or_default());
        let mut at = rshape.len();
        let mut keep = vec![true; original.len()];
        for (i, o) in original.iter().enumerate().rev() {
            let unit = matches!(o, Ofr::C(1));
            if at == 0 {
                keep[i] = false;
                continue;
            }
            if !unit || rshape[at - 1] == 1 {
                at -= 1;
                continue;
            }
            keep[i] = false;
        }
        let kept: Vec<i64> = shape.iter().zip(&keep).filter(|(_, k)| **k).map(|(d, _)| *d).collect();
        if kept.len() == shape.len() {
            return inferred;
        }
        Self::tensor(&kept, (*src.elem).clone(), src.extras.iter().filter(|x| !x.is_layout()).cloned().collect())
    }

    fn rank_reduced_slice_type<'a>(rank: usize, src: &Shaped<'a>, sizes: &[Ofr]) -> Type<'a> {
        let inferred = Self::slice_type(src, sizes);
        let shape = inferred.dims().unwrap_or_default();
        if shape.len() <= rank {
            return inferred;
        }
        let mut drop = shape.len() - rank;
        let mut kept = Vec::new();
        for d in &shape {
            if *d == 1 && drop > 0 {
                drop -= 1;
                continue;
            }
            kept.push(*d);
        }
        Self::tensor(&kept, (*src.elem).clone(), Vec::new())
    }

    fn pad_type<'a>(src: &Shaped<'a>, low: &[i64], high: &[i64], result: &[i64]) -> Option<Type<'a>> {
        let dims = (Type::Shaped(alloc::boxed::Box::new(src.clone()))).dims()?;
        if low.len() != dims.len() || high.len() != dims.len() || (!result.is_empty() && result.len() != dims.len()) {
            return None;
        }
        let shape: Vec<i64> = (0..dims.len())
            .map(|i| if dims[i] == Dim::DYNAMIC || low[i] == Dim::DYNAMIC || high[i] == Dim::DYNAMIC { if result.is_empty() { Dim::DYNAMIC } else { result[i] } } else { dims[i] + low[i] + high[i] })
            .collect();
        Some(Self::tensor(&shape, (*src.elem).clone(), Vec::new()))
    }

    fn collapsed_type<'a>(src: &Shaped<'a>, r: &Reassoc) -> Type<'a> {
        let dims = (Type::Shaped(alloc::boxed::Box::new(src.clone()))).dims().unwrap_or_default();
        let mut at = 0;
        let mut shape = Vec::new();
        for g in r {
            let band = &dims[at..at + g.len()];
            shape.push(if band.contains(&Dim::DYNAMIC) { Dim::DYNAMIC } else { band.iter().product() });
            at += g.len();
        }
        Self::tensor(&shape, (*src.elem).clone(), Vec::new())
    }

}

impl<'a> Body<'a> {
    fn is_const_index(&self, v: ValueId) -> bool {
        matches!(self.constant_of(v), Some(Attribute::Int { ty: Some(Type::Index), .. }))
    }

    /// The mixed low and high padding of `tensor.pad` `op`, constant operands folded in
    pub fn pad_lists(&self, op: OpId) -> [Vec<Ofr>; 2] {
        let Some(p) = self[op].typed::<tensor::PadOp>() else { return Default::default() };
        let fold = |o: Ofr| match o {
            Ofr::V(v) => self.const_index(v).map_or(Ofr::V(v), Ofr::C),
            c => c,
        };
        let list = |st: &Attribute<'_>, dy: &[ValueId]| ofr_mixed(&crate::view_like::statics(st), dy).into_iter().map(fold).collect();
        [list(&p.static_low, &p.low), list(&p.static_high, &p.high)]
    }

    fn identity_slice(&self, op: OpId, shape: &[i64]) -> bool {
        let [o, s, t] = self.slice_lists(op);
        o.iter().all(|x| self.ofr_int(*x) == Some(0)) && s.iter().zip(shape).all(|(x, d)| self.ofr_int(*x) == Some(*d)) && t.iter().all(|x| self.ofr_int(*x) == Some(1))
    }

    fn cast_into_consumer(&self, cast: OpId) -> bool {
        Body::preserves_static(&self[self[cast].results[0]].ty, &self[self[cast].operands()[0]].ty)
    }

    pub fn cast_into_producer(&self, cast: OpId) -> bool {
        Body::preserves_static(&self[self[cast].operands()[0]].ty, &self[self[cast].results[0]].ty)
    }

    pub fn foldable_cast(&self, v: ValueId) -> Option<OpId> {
        self.def_of::<tensor::CastOp>(v).filter(|c| self.cast_into_consumer(*c))
    }

    fn static_dims(&self, ty: &Type<'a>, dynamic: &[ValueId]) -> (Type<'a>, Vec<ValueId>) {
        let Some(s) = Tn::ranked(ty) else { return (ty.clone(), dynamic.to_vec()) };
        let mut dims = ty.dims().unwrap_or_default();
        let mut kept = Vec::new();
        let mut it = dynamic.iter();
        for d in dims.iter_mut() {
            if *d != Dim::DYNAMIC {
                continue;
            }
            let v = *it.next().expect("one per dynamic dim");
            match self.const_index(v) {
                Some(c) if c >= 0 => *d = c,
                _ => kept.push(v),
            }
        }
        (Tn::with_dims(s, &dims), kept)
    }

    /// The operand indices of `op`'s inits, through `DestinationStyleOpInterface`: a contiguous
    /// run; `None` if `op` is not destination style
    pub fn dps_inits(&self, op: OpId) -> Option<core::ops::Range<usize>> {
        let i = self.iface::<dyn DestinationStyleOpInterface<'static, crate::BodyCx>>(op)?;
        let at: Vec<usize> = i.get_dps_inits_mutable(self, op).into_iter().map(|(_, k)| k).collect();
        Some(match (at.first(), at.last()) {
            (Some(s), Some(e)) => *s..*e + 1,
            _ => 0..0,
        })
    }

    pub fn constant_padding(&self, pad: OpId) -> Option<ValueId> {
        let region = self[pad].regions()[0];
        let block = *self[region].blocks.first()?;
        let y = self.last_op(block)?;
        if !self[y].is::<tensor::YieldOp>() {
            return None;
        }
        let v = self[y].operands()[0];
        if self.constant_of(v).is_some() {
            return Some(v);
        }
        match self.def_op(v) {
            Some(d) if self[d].parent == Some(block) => None,
            _ if matches!(self[v].def, crate::Def::Arg(b, _) if b == block) => None,
            _ => Some(v),
        }
    }
}

fn reshape_constant<'a>(c: Option<&Attribute<'a>>, ty: &Type<'a>) -> Option<Attribute<'a>> {
    let c = Const::try_from(c?).ok().filter(|c| c.elements && c.is_splat())?;
    Tn::static_shape(ty).then(|| Const { ty: ty.clone(), ..c }.into())
}

impl<'a> Rewriter<'_, 'a> {
    pub fn tensor_cast(&mut self, v: ValueId, ty: Type<'a>) -> ValueId {
        let vt = self.body[v].ty.clone();
        self.put(tensor::CastOp { source: v, source_ty: vt, dest: ty, ..Default::default() })
    }

    fn replace_with_cast(&mut self, op: OpId, v: ValueId, ty: Type<'a>) {
        self.replace_by(op, tensor::CastOp { source: v, source_ty: self.body[v].ty.clone(), dest: ty, ..Default::default() });
    }

    /// `tensor.pad` like `pad`, of `src` padded by `low` and `high` to type `ty`, its region empty
    fn pad_op(&mut self, pad: OpId, src: ValueId, low: &[Ofr], high: &[Ofr], ty: Type<'a>) -> tensor::PadOp<'a> {
        let nofold = self.body[pad].typed::<tensor::PadOp>().is_some_and(|p| p.nofold);
        let ((lo, slo), (hi, shi)) = (slice::ofr_parts(low), slice::ofr_parts(high));
        let region = self.body.new_region();
        tensor::PadOp { source: src, low: lo, high: hi, static_low: slo, static_high: shi, nofold, region, source_ty: self.body[src].ty.clone(), low_ty: Type::Index, high_ty: Type::Index, result: ty, ..Default::default() }
    }

    /// `pad` put before the insertion point, with `from`'s discardable attributes and its region
    /// (taken or cloned)
    fn new_pad(&mut self, pad: tensor::PadOp<'a>, from: OpId, take: bool) -> OpId {
        let new = self.emit(pad);
        let attrs = self.body[from].attributes();
        self.body[new].set_attributes(attrs);
        let (src, into) = (self.body[from].regions()[0], self.body[new].regions()[0]);
        if take {
            self.inline_region_before(src, into, None);
        } else {
            self.clone_region_before(src, into, None, &mut Mapping::default());
        }
        new
    }

    fn before_parallel_parent(&mut self, op: OpId) {
        if let Some(p) = self.body.parent_op(op).filter(|p| self.body[*p].is::<scf::InParallelOp>()) {
            self.set_before(p);
        } else {
            self.set_before(op);
        }
    }
}

fn constant_slice_arguments(rw: &mut Rewriter<'_, '_>, op: OpId, insert: bool) -> bool {
    let b = &*rw.body;
    let [mut o, mut s, mut t] = b.slice_lists(op);
    let changed = if insert {
        let a = ofr_fold_list(b, &mut o, true, false);
        let bb = ofr_fold_list(b, &mut s, true, false);
        let c = ofr_fold_list(b, &mut t, false, true);
        a || bb || c
    } else {
        let a = ofr_fold_list(b, &mut o, true, false);
        let bb = ofr_fold_list(b, &mut s, true, false);
        let c = ofr_fold_list(b, &mut t, false, false);
        a || bb || c
    };
    if !changed {
        return false;
    }
    let base = b[op].operands()[usize::from(insert)];
    let Some(bt) = Tn::ranked(&b[base].ty).cloned() else { return false };
    if !ofr_in_bounds(&b[base].ty.dims().unwrap_or_default(), &o, &s, &t) {
        return false;
    }
    let lists = [o, s, t];
    if insert {
        let src = b[op].operands()[0];
        let rank = b[src].ty.dims().map_or(0, |d| d.len());
        let ty = Tn::rank_reduced_slice_type(rank, &bt, &lists[1]);
        let mut to_insert = src;
        if ty != b[src].ty {
            let saved = rw.ip;
            rw.before_parallel_parent(op);
            to_insert = rw.tensor_cast(src, ty);
            rw.ip = saved;
        }
        let dst = rw.body[op].operands()[1];
        let new = slice::insert_like(&rw.body, op, to_insert, dst, &lists).expect("an insert slice");
        rw.set_before(op);
        let n = rw.emit_box(new);
        let results = rw.body[n].results.to_vec();
        rw.replace_op(op, &results);
    } else {
        let rt = b[b[op].results[0]].ty.clone();
        let original = b.slice_lists(op);
        let ty = Tn::slice_type_dropping(&bt, &original[1], &lists[1], &rt);
        rw.set_before(op);
        let new = slice::extract_like(&rw.body, op, base, &lists, ty.clone()).expect("an extract slice");
        let n = rw.emit_box(new);
        let mut v = rw.body[n].results[0];
        if ty != rt {
            v = rw.tensor_cast(v, rt);
        }
        rw.replace_op(op, &[v]);
    }
    true
}

fn insert_slice_cast(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    if b[op].operands().iter().any(|v| b.is_const_index(*v)) {
        return false;
    }
    let (src0, dst0) = (b[op].operands()[0], b[op].operands()[1]);
    let (sc, dc) = (b.foldable_cast(src0).map(|c| b[c].operands()[0]), b.foldable_cast(dst0).map(|c| b[c].operands()[0]));
    if sc.is_none() && dc.is_none() {
        return false;
    }
    let (src, dst) = (sc.unwrap_or(src0), dc.unwrap_or(dst0));
    let (Some(st), Some(dt)) = (Tn::ranked(&b[src].ty).cloned(), Tn::ranked(&b[dst].ty).cloned()) else { return false };
    let sdims = b[src].ty.dims().unwrap_or_default();
    let mut static_sizes = b.dense_i64(op, "static_sizes");
    let Some(mask) = Tn::rank_reduction_mask(&static_sizes, &sdims, true) else { return false };
    let [o, mut s, t] = b.slice_lists(op);
    let mut j = 0;
    for (idx, size) in static_sizes.iter_mut().enumerate() {
        if !mask.contains(&idx) && sdims.get(j).is_some_and(|d| *d != Dim::DYNAMIC) {
            s[idx] = Ofr::C(sdims[j]);
            *size = sdims[j];
            j += 1;
        }
    }
    let expected = Tn::with_dims(&dt, &static_sizes);
    if !Tn::rank_reduced(&expected, &Type::Shaped(alloc::boxed::Box::new(st))) {
        return false;
    }
    if !ofr_in_bounds(&b[dst].ty.dims().unwrap_or_default(), &o, &s, &t) {
        return false;
    }
    let parallel = b[op].is::<tensor::ParallelInsertSliceOp>();
    let old_dst_ty = b[dst0].ty.clone();
    let new_dst_ty = b[dst].ty.clone();
    rw.set_before(op);
    let lists = [o, s, t];
    if parallel {
        rw.emit(slice::parallel_insert_slice(&rw.body, src, dst, &lists));
        rw.erase_op(op);
        return true;
    }
    let mut v = rw.put(slice::insert_slice(&rw.body, src, dst, &lists));
    if new_dst_ty != old_dst_ty {
        v = rw.tensor_cast(v, old_dst_ty);
    }
    rw.replace_op(op, &[v]);
    true
}

fn insert_slice_source_cast(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    let (src, dst) = (b[op].operands()[0], b[op].operands()[1]);
    let (Some(st), Some(sd), Some(dd)) = (Tn::ranked(&b[src].ty).cloned(), b[src].ty.dims(), b[dst].ty.dims()) else { return false };
    if sd.len() != dd.len() {
        return false;
    }
    let lists = b.slice_lists(op);
    let mut shape = sd.clone();
    for (i, d) in shape.iter_mut().enumerate() {
        if let Some(c) = b.ofr_int(lists[1][i]) {
            if c < 0 {
                return false;
            }
            *d = c;
        }
    }
    let new_ty = Tn::with_dims(&st, &shape);
    let compatible = sd.iter().zip(&shape).all(|(a, c)| *a == Dim::DYNAMIC || *c == Dim::DYNAMIC || a == c);
    if b[src].ty == new_ty || !Body::preserves_static(&b[src].ty, &new_ty) || !compatible {
        return false;
    }
    let saved = rw.ip;
    rw.before_parallel_parent(op);
    let cast = rw.tensor_cast(src, new_ty);
    rw.ip = saved;
    let new = slice::insert_like(&rw.body, op, cast, dst, &lists).expect("an insert slice");
    rw.set_before(op);
    let n = rw.emit_box(new);
    let results = rw.body[n].results.to_vec();
    rw.replace_op(op, &results);
    true
}

/// The tensor ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
enum TensorFold {
    Concat,
    Dim,
    Extract,
    FromElements,
    Gather,
    Insert,
    Rank,
    Reshape,
    ExpandShape,
    CollapseShape,
    ExtractSlice,
    InsertSlice,
    Pad,
    Splat,
}

crate::patterns::canonicalize::op_folds!(implement_folds, TensorCanon::fold;
    tensor::ConcatOp => TensorFold::Concat,
    tensor::DimOp => TensorFold::Dim,
    tensor::ExtractOp => TensorFold::Extract,
    tensor::FromElementsOp => TensorFold::FromElements,
    tensor::GatherOp => TensorFold::Gather,
    tensor::InsertOp => TensorFold::Insert,
    tensor::RankOp => TensorFold::Rank,
    tensor::ReshapeOp => TensorFold::Reshape,
    tensor::ExpandShapeOp => TensorFold::ExpandShape,
    tensor::CollapseShapeOp => TensorFold::CollapseShape,
    tensor::ExtractSliceOp => TensorFold::ExtractSlice,
    tensor::InsertSliceOp => TensorFold::InsertSlice,
    tensor::PadOp => TensorFold::Pad,
    tensor::SplatOp => TensorFold::Splat,
);

pub struct TensorCanon;


pub struct FoldTensorCastProducerOp;

impl crate::Pattern for FoldTensorCastProducerOp {
    fn name(&self) -> &str {
        "FoldTensorCastProducerOp"
    }

    fn root(&self) -> Option<core::any::TypeId> {
        None
    }

    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let b = &*rw.body;
        let Some(inits) = b.dps_inits(op) else { return false };
        if b[op].is::<tensor::InsertSliceOp>() || b.has(op, Trait::LoopLikeOpInterface) || (b[op].is::<linalg::PackOp>() || b[op].is::<linalg::UnPackOp>()) {
            return false;
        }
        let foldable = |v: &ValueId| !matches!(b[*v].def, crate::Def::Arg(..)) && b.foldable_cast(*v).is_some();
        if !b[op].operands().iter().any(foldable) {
            return false;
        }
        let mut types = b.types(&b[op].results);
        let mut ops = Vec::new();
        let mut k = 0;
        for (i, v) in b[op].operands().iter().enumerate() {
            let n = b.foldable_cast(*v).map_or(*v, |c| b[c].operands()[0]);
            ops.push(n);
            if inits.contains(&i) && !matches!(&b[n].ty, Type::Shaped(s) if s.kind == ShapedKind::MemRef) {
                if let Some(t) = types.get_mut(k) {
                    *t = b[n].ty.clone();
                }
                k += 1;
            }
        }
        let old = b.types(&b[op].results);
        let mut map = Mapping::default();
        rw.set_before(op);
        let new = rw.body.clone_op(op, &mut map);
        rw.body.set_operands(new, ops);
        let results = rw.body[new].results.clone();
        for (r, t) in results.iter().zip(&types) {
            rw.body[*r].ty = t.clone();
        }
        rw.insert(new);
        for nested in rw.body.ops_in(new).into_iter().skip(1) {
            rw.notify_inserted(nested);
        }
        let mut repl = Vec::new();
        for (r, t) in results.into_iter().zip(old) {
            repl.push(if rw.body[r].ty != t { rw.tensor_cast(r, t) } else { r });
        }
        rw.replace_op(op, &repl);
        true
    }
}

fn concat_dim(b: &Body<'_>, op: OpId) -> usize {
    match b[op].get("dim") {
        Some(Attribute::Int { lit, .. }) => lit.parse().unwrap_or(0),
        _ => 0,
    }
}

impl<'a> Body<'a> {
    pub fn concat_type(&self, inputs: &[ValueId], dim: usize) -> Option<Type<'a>> {
        let types: Vec<Vec<i64>> = inputs.iter().map(|v| self[*v].ty.dims()).collect::<Option<_>>()?;
        let rank = types.first()?.len();
        let mut sizes = vec![Dim::DYNAMIC; rank];
        for (i, s) in sizes.iter_mut().enumerate() {
            if i == dim {
                *s = types.iter().try_fold(0i64, |acc, t| (t[i] != Dim::DYNAMIC).then(|| acc + t[i])).unwrap_or(Dim::DYNAMIC);
                continue;
            }
            for t in &types {
                if *s == Dim::DYNAMIC {
                    *s = t[i];
                }
            }
        }
        Some(Tn::tensor(&sizes, self[inputs[0]].ty.element_type().clone(), Vec::new()))
    }
}

fn expand_shape<'a>(b: &Body<'a>, src: ValueId, r: &Reassoc, shape: &[Ofr], ty: Type<'a>) -> tensor::ExpandShapeOp<'a> {
    let (st, dy) = ofr_split(shape);
    tensor::ExpandShapeOp { src, output_shape: dy, reassociation: Reshape::attr(r), static_output_shape: Attribute::dense_i64(&st), src_ty: b[src].ty.clone(), output_shape_ty: Type::Index, result: ty, ..Default::default() }
}

fn reshape_with_constant(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    let Some(c) = b.constant_of(b[op].operands()[0]).and_then(|a| Const::try_from(&a).ok()).filter(|c| c.elements && c.is_splat()) else { return false };
    let ty = b[b[op].results[0]].ty.clone();
    if !Tn::static_shape(&ty) {
        return false;
    }
    rw.replace_by(op, arith::Constant { value: Const { ty: ty.clone(), ..c }.into(), result: ty, ..Default::default() });
    true
}

fn reshape_with_splat(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    let Some(s) = b.def_of::<tensor::SplatOp>(b[op].operands()[0]) else { return false };
    if !Tn::static_shape(&b[b[s].results[0]].ty) {
        return false;
    }
    let (input, ty) = (b[s].operands()[0], b[b[op].results[0]].ty.clone());
    rw.replace_by(op, tensor::SplatOp { input, input_ty: rw.body[input].ty.clone(), dynamic_sizes_ty: Type::Index, aggregate: ty, ..Default::default() });
    true
}

fn reshape_with_from_elements(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    let Some(fe) = b.def_of::<tensor::FromElementsOp>(b[op].operands()[0]) else { return false };
    let ty = b[b[op].results[0]].ty.clone();
    if !Tn::static_shape(&ty) {
        return false;
    }
    let els = b[fe].operands();
    { let o_: &[ValueId] = &els; rw.replace_by(op, tensor::FromElementsOp { elements: o_[0..].to_vec(), elements_ty: rw.body.types(&o_[0..]), result: ty, ..Default::default() }) };
    true
}

impl TensorCanon {
    fn fold<'a>(b: &mut Body<'a>, op: OpId, c: &[Option<Attribute<'a>>], kind: TensorFold) -> Fold<'a> {
        let ops = b[op].operands();
        let Some(&res) = b[op].results.first() else { return Fold::Failed };
        let rt = b[res].ty.clone();
        match kind {
            TensorFold::Concat if ops.len() == 1 && b[ops[0]].ty == rt => Folded::Value(ops[0]).into(),
            TensorFold::Dim => {
                let Some(i) = c[1].as_ref().and_then(|a| Const::try_from(a).ok()).filter(|c| !c.elements).and_then(|c| c.as_int()).map(|i| i.signed() as i64) else { return Fold::Failed };
                let Some(dims) = Tn::ranked(&b[ops[0]].ty).and_then(|_| (b[ops[0]].ty).dims()) else { return Fold::Failed };
                if i < 0 || i as usize >= dims.len() {
                    return Fold::Failed;
                }
                if dims[i as usize] != Dim::DYNAMIC {
                    return Folded::Attr(Attribute::index(dims[i as usize])).into();
                }
                if let Some(g) = b.def_of::<tensor::GenerateOp>(ops[0]) {
                    let k = dims[..i as usize].iter().filter(|d| **d == Dim::DYNAMIC).count();
                    return Folded::Value(b[g].operands()[k]).into();
                }
                if let Some(s) = b.def_of::<tensor::ExtractSliceOp>(ops[0]) {
                    let src_rank = (b[b[s].operands()[0]].ty).dims().map_or(0, |d| d.len());
                    if src_rank == dims.len()
                        && let Ofr::V(v) = b.slice_lists(s)[1][i as usize]
                    {
                        return Folded::Value(v).into();
                    }
                }
                match b.foldable_cast(ops[0]) {
                    Some(cast) => {
                        let src = b[cast].operands()[0];
                        b.set_operand(op, 0, src);
                        Fold::InPlace
                    }
                    None => Fold::Failed,
                }
            }
            TensorFold::Extract => {
                let elements = c[0].as_ref().and_then(Const::elements_attr);
                if let Some(k) = elements.as_ref().filter(|k| k.is_splat()) {
                    return Folded::Attr(Const::scalar(k.values[0], k.ty.element_type().clone()).into()).into();
                }
                let mut idx = Vec::new();
                for a in &c[1..] {
                    let Some(i) = a.as_ref().and_then(|a| Const::try_from(a).ok()).filter(|c| !c.elements).and_then(|c| c.as_int()) else { return Fold::Failed };
                    idx.push(i.signed() as i64);
                }
                if let Some(fe) = b.def_of::<tensor::FromElementsOp>(ops[0]) {
                    let dims = (b[b[fe].results[0]].ty).dims().unwrap_or_default();
                    let (mut flat, mut stride) = (0i64, 1i64);
                    for i in (0..dims.len()).rev() {
                        flat += idx[i] * stride;
                        stride *= dims[i];
                    }
                    if flat < 0 || flat as usize >= b[fe].operands().len() {
                        return Fold::Failed;
                    }
                    return Folded::Value(b[fe].operands()[flat as usize]).into();
                }
                if let Some(k) = elements {
                    let dims = k.ty.dims().unwrap_or_default();
                    if idx.len() == dims.len() && idx.iter().zip(&dims).all(|(i, d)| *i >= 0 && i < d) {
                        let flat = idx.iter().zip(&dims).fold(0i64, |acc, (i, d)| acc * d + i);
                        return Folded::Attr(Const::scalar(k.at(flat as usize), k.ty.element_type().clone()).into()).into();
                    }
                }
                if let Some(ins) = b.def_of::<tensor::InsertOp>(ops[0]) {
                    let same = |x: ValueId, y: ValueId| x == y || b.constant_of(x).is_some_and(|a| Some(a) == b.constant_of(y));
                    let ii = &b[ins].operands()[2..];
                    if b[b[ins].operands()[0]].ty == rt && ii.len() == ops.len() - 1 && ii.iter().zip(&ops[1..]).all(|(x, y)| same(*x, *y)) {
                        return Folded::Value(b[ins].operands()[0]).into();
                    }
                }
                Fold::Failed
            }
            TensorFold::FromElements => {
                let Some(vals) = c.iter().map(|a| a.as_ref().and_then(|a| Const::try_from(a).ok()).filter(|c| !c.elements).map(|c| c.values[0])).collect::<Option<Vec<_>>>() else { return Fold::Failed };
                Folded::Attr(Const { ty: rt, values: vals, elements: true }.into()).into()
            }
            TensorFold::Gather => reshape_constant(c[0].as_ref(), &rt).map_or(Fold::Failed, |a| Folded::Attr(a).into()),
            TensorFold::Insert => {
                let (Some(s), Some(d)) = (c[0].as_ref().and_then(|a| Const::try_from(a).ok()), c[1].as_ref().and_then(|a| Const::try_from(a).ok())) else { return Fold::Failed };
                if d.elements && d.is_splat() && s.values.first() == d.values.first() && d.ty.element_type() == &s.ty {
                    return Folded::Attr(c[1].clone().expect("constant")).into();
                }
                Fold::Failed
            }
            TensorFold::Rank => match b[ops[0]].ty.shape() {
                Some(d) => Folded::Attr(Attribute::index(d.len() as i64)).into(),
                None => Fold::Failed,
            },
            TensorFold::Reshape => {
                if let Some(a) = reshape_constant(c[0].as_ref(), &rt) {
                    return Folded::Attr(a).into();
                }
                if let Some(p) = b.def_of::<tensor::ReshapeOp>(ops[0]) {
                    let s = b[p].operands()[0];
                    b.set_operand(op, 0, s);
                    return Fold::InPlace;
                }
                let src = ops[0];
                if Tn::ranked(&b[src].ty).is_none() || b[src].ty != rt {
                    return Fold::Failed;
                }
                let dims = rt.dims().unwrap_or_default();
                if dims.len() <= 1 {
                    return Folded::Value(src).into();
                }
                if let Some(fe) = b.def_of::<tensor::FromElementsOp>(ops[1]) {
                    let els = &b[fe].operands();
                    let mut noop = dims.len() == els.len();
                    for (id, e) in els.iter().enumerate() {
                        if !noop {
                            break;
                        }
                        if let Some(k) = b.const_index(*e) {
                            noop &= k == dims[id];
                            continue;
                        }
                        if let Some(d) = b.def_of::<tensor::DimOp>(*e) {
                            noop &= b[d].operands()[0] == src && b.const_index(b[d].operands()[1]) == Some(id as i64);
                            continue;
                        }
                        noop = false;
                    }
                    if noop {
                        return Folded::Value(src).into();
                    }
                }
                Fold::Failed
            }
            TensorFold::ExpandShape => b.fold_reshape(op, crate::Shapes::Tensor, true, c[0].as_ref()),
            TensorFold::CollapseShape => b.fold_reshape(op, crate::Shapes::Tensor, false, c[0].as_ref()),
            TensorFold::ExtractSlice => {
                if let Some(a) = reshape_constant(c[0].as_ref(), &rt) {
                    return Folded::Attr(a).into();
                }
                let src = ops[0];
                if b[src].ty == rt && b.identity_slice(op, &rt.dims().unwrap_or_default()) {
                    return Folded::Value(src).into();
                }
                if let Some(ins) = b.def_of::<tensor::InsertSliceOp>(src)
                    && b[b[ins].operands()[0]].ty == rt
                    && b.slice_lists(ins) == b.slice_lists(op)
                {
                    return Folded::Value(b[ins].operands()[0]).into();
                }
                Fold::Failed
            }
            TensorFold::InsertSlice => {
                let (src, dst) = (ops[0], ops[1]);
                if Tn::static_shape(&b[src].ty) && Tn::static_shape(&rt) && b[src].ty == rt && b.identity_slice(op, &rt.dims().unwrap_or_default()) {
                    return Folded::Value(src).into();
                }
                if let Some(prev) = b.def_of::<tensor::InsertSliceOp>(dst)
                    && b[b[prev].operands()[0]].ty == b[src].ty
                    && b.slice_lists(prev) == b.slice_lists(op)
                {
                    let d = b[prev].operands()[1];
                    b.set_operand(op, 1, d);
                    return Fold::InPlace;
                }
                if let Some(ext) = b.def_of::<tensor::ExtractSliceOp>(src)
                    && b[ext].operands()[0] == dst
                    && b.slice_lists(ext) == b.slice_lists(op)
                {
                    return Folded::Value(b[ext].operands()[0]).into();
                }
                if b.slice_lists(op)[1].iter().any(|s| b.ofr_int(*s) == Some(0)) {
                    return Folded::Value(dst).into();
                }
                Fold::Failed
            }
            TensorFold::Pad => {
                let src = ops[0];
                if Tn::static_shape(&rt) && rt == b[src].ty && b[op].get("nofold").is_none() {
                    return Folded::Value(src).into();
                }
                Fold::Failed
            }
            TensorFold::Splat => match &c[0] {
                Some(a @ (Attribute::Int { .. } | Attribute::Float { .. })) if Tn::static_shape(&rt) => match Const::try_from(a) {
                    Ok(k) => Folded::Attr(Const::splat(k.values[0], rt).into()).into(),
                    Err(()) => Fold::Failed,
                },
                _ => Fold::Failed,
            },
            _ => Fold::Failed,
        }
    }

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(FoldTensorCastProducerOp);
        set.add(ChainedTensorBitcast);
        set.add(ChainedTensorCast).add(TensorCastExtractSlice);
        set.add_boxed(alloc::boxed::Box::new(ComposeReassociative { name: "ComposeCollapseOfCollapse", dialect: crate::Shapes::Tensor, expand: false }));
        set.add_boxed(alloc::boxed::Box::new(ComposeCollapseOfExpand { name: "ComposeCollapseOfExpandOp", dialect: crate::Shapes::Tensor }));
        set.add(CollapseWithConstant).add(CollapseWithSplat).add(CollapseWithFromElements).add(FoldCollapseOfCastOp);
        set.add(SingleInputConcatOp).add(InferConcatOperandTypes).add(InferConcatResultType);
        set.add(DimOfCastOp).add(DimOfDestStyleOp).add(DimOfReshapeOp);
        set.add(FoldEmptyTensorWithCastOp).add(FoldEmptyTensorWithDimOp).add(ReplaceEmptyTensorStaticShapeDims);
        set.add_boxed(alloc::boxed::Box::new(ComposeReassociative { name: "ComposeExpandOfExpand", dialect: crate::Shapes::Tensor, expand: true }));
        set.add_boxed(alloc::boxed::Box::new(ComposeExpandOfCollapse { name: "ComposeExpandOfCollapseOp", dialect: crate::Shapes::Tensor }));
        set.add(ConvertToStaticExpandShape).add(ExpandWithConstant).add(ExpandWithSplat).add(ExpandWithFromElements);
        set.add(ExtractFromTensorCast);
        set.add(ExtractSliceConstantArguments).add(ExtractSliceOpCastFolder);
        set.add(ExtractElementFromIndexCast);
        set.add(ExtractFromTensorGenerate).add(StaticTensorGenerate);
        set.add(InsertSliceConstantArguments).add(InsertSliceOpCastFolder).add(InsertSliceOpSourceCastInserter);
        set.add(FoldStaticZeroPadding).add(FoldSourceTensorCast).add(FoldTargetTensorCast).add(FoldOrthogonalPaddings).add(FoldStaticPadding).add(FoldConsecutiveConstantPadding);
        set.add(ParallelInsertSliceConstantArguments).add(ParallelInsertSliceOpCastFolder).add(ParallelInsertSliceOpSourceCastInserter);
    }
}
