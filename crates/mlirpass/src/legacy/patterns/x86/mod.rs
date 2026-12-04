//! The X86 dialect's vector rewrites (mlir/lib/Dialect/X86/Transforms, X86Utils.cpp), which its
//! `transform.apply_patterns.x86.*` descriptors populate

mod amx;
mod bf16_fma;

pub use amx::VectorContractToAmxDotProduct;
pub use bf16_fma::VectorContractBf16ToFma;

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{arith, scf, vector, x86};
use mlirformat::{AffineExpr, AffineMap, Attribute, FloatKind, Type};

use crate::{Body, OpId, Rewriter, ValueId};

type Rw<'r, 'a> = Rewriter<'r, 'a>;

/// The shape of the vector type `t`
pub(crate) fn vdims(t: &Type<'_>) -> Option<Vec<i64>> {
    match t {
        Type::Shaped(s) if s.kind == mlirformat::ShapedKind::Vector => s.dims(),
        _ => None,
    }
}

/// `vector<shape x elem>`
pub(crate) fn vty<'a>(shape: &[i64], elem: Type<'a>) -> Type<'a> {
    Type::vector(shape, &vec![false; shape.len()], elem)
}

pub(crate) fn non_unit(dims: &[i64]) -> Vec<i64> {
    dims.iter().copied().filter(|d| *d != 1).collect()
}

pub(crate) fn is_f32(t: &Type<'_>) -> bool {
    matches!(t, Type::Float(FloatKind::F32))
}

pub(crate) fn is_bf16(t: &Type<'_>) -> bool {
    matches!(t, Type::Float(FloatKind::BF16))
}

pub(crate) fn is_signless(t: &Type<'_>, width: u32) -> bool {
    matches!(t, Type::Integer { signedness: mlirformat::Signedness::Signless, width: w } if *w == width)
}

/// The contraction's combining kind is `add`
pub(crate) fn kind_is_add(c: &vector::ContractionOp<'_>) -> bool {
    match &c.kind {
        None => true,
        Some(Attribute::Extended { ext, .. }) => ext.inner().is_none_or(|k| k == "add"),
        Some(_) => false,
    }
}

/// The contraction's indexing maps
pub(crate) fn indexing_maps(c: &vector::ContractionOp<'_>) -> Option<Vec<AffineMap>> {
    match &c.indexing_maps {
        Attribute::Array(a) => a.iter().map(|m| AffineMap::try_from(m).ok()).collect(),
        _ => None,
    }
}

impl<'a> Rw<'_, 'a> {
    pub(crate) fn x86_cast(&mut self, ty: Type<'a>, v: ValueId) -> ValueId {
        let source_ty = self.body[v].ty.clone();
        self.put(vector::ShapeCastOp { source: v, source_ty, result: ty, ..Default::default() })
    }

    pub(crate) fn x86_bitcast(&mut self, ty: Type<'a>, v: ValueId) -> ValueId {
        let source_ty = self.body[v].ty.clone();
        self.put(vector::BitCastOp { source: v, source_ty, result: ty, ..Default::default() })
    }

    pub(crate) fn x86_bcast(&mut self, ty: Type<'a>, v: ValueId) -> ValueId {
        let source_ty = self.body[v].ty.clone();
        self.put(vector::BroadcastOp { source: v, source_ty, vector: ty, ..Default::default() })
    }

    pub(crate) fn x86_shuffle(&mut self, ty: Type<'a>, v1: ValueId, v2: ValueId, mask: &[i64]) -> ValueId {
        let (v1_ty, v2_ty) = (self.body[v1].ty.clone(), self.body[v2].ty.clone());
        self.put(vector::Shuffle { v1, v2, mask: Attribute::dense_i64(mask), v1_ty, v2_ty, vector: ty, ..Default::default() })
    }

    pub(crate) fn x86_index(&mut self, v: i64) -> ValueId {
        self.put(arith::Constant { value: Attribute::index(v), result: Type::Index, ..Default::default() })
    }

    /// Moves `op` right after `after`
    pub(crate) fn move_after(&mut self, op: OpId, after: OpId) {
        let block = self.body[after].parent.expect("placed");
        let next = self.body.next_op(after);
        if next == Some(op) {
            return;
        }
        self.move_before(op, block, next);
    }

    /// Moves `op` right before `before`
    pub(crate) fn move_op_before(&mut self, op: OpId, before: OpId) {
        if op == before {
            return;
        }
        let block = self.body[before].parent.expect("placed");
        self.move_before(op, block, Some(before));
    }
}

impl Body<'_> {
    fn in_same_block(&self, a: OpId, b: OpId) -> bool {
        self[a].parent.is_some() && self[a].parent == self[b].parent
    }

    /// Whether `a` is before `b` in their block
    pub(crate) fn before_in_block(&self, a: OpId, b: OpId) -> bool {
        self.in_same_block(a, b) && self.is_before(a, b)
    }

    fn is_read_like(&self, op: OpId) -> bool {
        self[op].is::<vector::TransferReadOp>() || self[op].is::<vector::LoadOp>()
    }

    /// The memref and indices a `vector.transfer_read` or `vector.load` reads
    fn read_source(&self, op: OpId) -> Option<(ValueId, Vec<ValueId>)> {
        if let Some(r) = self[op].typed::<vector::TransferReadOp>() {
            return Some((r.base, r.indices.clone()));
        }
        self[op].typed::<vector::LoadOp>().map(|l| (l.base, l.indices.clone()))
    }

    /// traceToVectorReadLikeParentOperation: the read `v` comes from, through `scf.for` iter args
    pub(crate) fn trace_to_read(&self, mut v: ValueId) -> Option<OpId> {
        loop {
            match self[v].def {
                crate::Def::Result(o, _) => return self.is_read_like(o).then_some(o),
                crate::Def::Arg(blk, n) => {
                    let parent = self.block_owner(blk)?;
                    let f = self[parent].typed::<scf::For>()?;
                    if n == 0 {
                        return None;
                    }
                    v = *f.init_args.get(n as usize - 1)?;
                }
            }
        }
    }

    /// traceToVectorWriteLikeUserOperation: the write `v` ends in, through `scf` yields and loops
    pub(crate) fn trace_to_write(&self, v: ValueId) -> Option<OpId> {
        let uses = &self[v].uses;
        if uses.len() > 1 {
            return None;
        }
        for u in uses.iter() {
            let user = u.op;
            if self[user].is::<vector::TransferWriteOp>() || self[user].is::<vector::StoreOp>() {
                return Some(user);
            }
            if self[user].is::<vector::Shuffle>() {
                return None;
            }
            if self[user].is::<scf::YieldOp>() {
                let parent = self.parent_op(user)?;
                if let Some(r) = self[parent].results.get(u.index as usize).and_then(|r| self.trace_to_write(*r)) {
                    return Some(r);
                }
                continue;
            }
            if self[user].is::<scf::For>() {
                // the result of an init arg: operands after the bounds and step
                if let Some(r) = (u.index as usize).checked_sub(3).and_then(|i| self[user].results.get(i)).and_then(|r| self.trace_to_write(*r)) {
                    return Some(r);
                }
                continue;
            }
            for r in &self[user].results {
                if let Some(found) = self.trace_to_write(*r) {
                    return Some(found);
                }
            }
        }
        None
    }

    /// validatePairVectorContract
    pub(crate) fn valid_contract_pair(&self, a: OpId, b: OpId, rhs_multi: bool, non_unit: i64) -> bool {
        if a == b {
            return false;
        }
        let (Some(ca), Some(cb)) = (self[a].typed::<vector::ContractionOp>(), self[b].typed::<vector::ContractionOp>()) else { return false };
        if rhs_multi && ca.lhs != cb.lhs {
            return false;
        }
        if !rhs_multi && ca.rhs != cb.rhs {
            return false;
        }
        let (x, y) = if rhs_multi { (ca.rhs, cb.rhs) } else { (ca.lhs, cb.lhs) };
        let source = |v: ValueId| -> Option<(ValueId, Vec<ValueId>)> {
            let d = self.def_op(v)?;
            if let Some(r) = self.read_source(d) {
                return Some(r);
            }
            self[d].typed::<vector::ShapeCastOp>().map(|s| (s.source, Vec::new()))
        };
        let (Some((src_a, idx_a)), Some((src_b, idx_b))) = (source(x), source(y)) else { return false };
        let shuffle = |v: ValueId| self.def_op(v).and_then(|d| self[d].typed::<vector::Shuffle>()).map(|s| (s.v1, s.v2));
        if let (Some(la), Some(lb)) = (shuffle(src_a), shuffle(src_b)) {
            return la == lb;
        }
        if src_a != src_b {
            return false;
        }
        let mut one_offset = false;
        for (i, va) in idx_a.iter().enumerate() {
            let Some(vb) = idx_b.get(i) else { return false };
            if va == vb {
                continue;
            }
            let (Some(c0), Some(c1)) = (self.const_index(*va), self.const_index(*vb)) else { return false };
            if c1 - c0 != non_unit {
                return false;
            }
            one_offset = true;
        }
        one_offset
    }
}

/// inferIteratorsFromOutMap: a dim the output map names is parallel, others reductions
fn iterators_from_out(map: &AffineMap) -> Option<Vec<bool>> {
    let mut seen = Vec::new();
    for r in &map.results {
        let AffineExpr::Dim(d) = r else { return None };
        if seen.contains(d) {
            return None;
        }
        seen.push(*d);
    }
    let mut parallel = vec![false; map.dims as usize];
    for d in seen {
        parallel[d as usize] = true;
    }
    Some(parallel)
}

fn dim_at(m: &AffineMap, i: usize) -> Option<u32> {
    match m.results.get(i)? {
        AffineExpr::Dim(d) => Some(*d),
        _ => None,
    }
}

/// isInVnniLayout: a contraction of A [..][K/vnni][vnni] and B [..][K/vnni][N][vnni]
pub(crate) fn in_vnni_layout(b: &Body<'_>, op: OpId, maps: &[AffineMap], blocking: Option<i64>) -> bool {
    if maps.len() != 3 {
        return false;
    }
    let Some(parallel) = iterators_from_out(&maps[2]) else { return false };
    let dims_of = |m: &AffineMap, par: bool| -> Vec<u32> { m.results.iter().filter_map(|e| if let AffineExpr::Dim(d) = e { Some(*d) } else { None }).filter(|d| parallel[*d as usize] == par).collect() };
    let (ra, rb) = (dims_of(&maps[0], false), dims_of(&maps[1], false));
    let k = ra.iter().filter(|d| rb.contains(d)).count();
    let operands = b[op].operands();
    let (Some(sa), Some(sb)) = (vdims(&b[operands[0]].ty), vdims(&b[operands[1]].ty)) else { return false };
    let (rank_a, rank_b) = (sa.len(), sb.len());
    if rank_a < 3 || rank_b < 3 || k < 2 {
        return false;
    }
    let (ma, mb) = (&maps[0], &maps[1]);
    let (Some(va), Some(vb)) = (dim_at(ma, rank_a - 1), dim_at(mb, rank_b - 1)) else { return false };
    if va != vb || parallel[va as usize] {
        return false;
    }
    let (Some(da), Some(db)) = (dim_at(ma, rank_a - 2), dim_at(mb, rank_b - 3)) else { return false };
    if da != db || parallel[da as usize] {
        return false;
    }
    let Some(pb) = dim_at(mb, rank_b - 2) else { return false };
    if !parallel[pb as usize] {
        return false;
    }
    let vnni = *sb.last().expect("rank 3");
    if vnni == mlirformat::Dim::DYNAMIC || vnni == 0 || vnni % 2 != 0 || *sa.last().expect("rank 3") != vnni {
        return false;
    }
    if blocking.is_some_and(|f| f != vnni) {
        return false;
    }
    sa[rank_a - 2] == sb[rank_b - 3]
}

/// getShuffleMasks
fn shuffle_masks(non_unit_acc: i64, int8_avx2: bool) -> (&'static [i64], &'static [i64]) {
    const LO8: [i64; 8] = [0, 8, 1, 9, 2, 10, 3, 11];
    const HI8: [i64; 8] = [4, 12, 5, 13, 6, 14, 7, 15];
    const LO8_AVX2_INT8: [i64; 8] = [0, 1, 2, 3, 8, 9, 10, 11];
    const HI8_AVX2_INT8: [i64; 8] = [4, 5, 6, 7, 12, 13, 14, 15];
    const LO16: [i64; 16] = [0, 1, 2, 3, 16, 17, 18, 19, 4, 5, 6, 7, 20, 21, 22, 23];
    const HI16: [i64; 16] = [8, 9, 10, 11, 24, 25, 26, 27, 12, 13, 14, 15, 28, 29, 30, 31];
    if non_unit_acc == 16 {
        (&LO16, &HI16)
    } else if int8_avx2 {
        (&LO8_AVX2_INT8, &HI8_AVX2_INT8)
    } else {
        (&LO8, &HI8)
    }
}

/// shuffleAfterReadLikeOp: the accumulators read by `a` and `b` interleaved for the contractions
/// and loops that use them
pub(crate) fn shuffle_after_read<'a>(rw: &mut Rw<'_, 'a>, a: OpId, b: OpId, non_unit_acc: i64, acc_ty: &Type<'a>) -> bool {
    if !rw.body.is_read_like(a) || !rw.body.is_read_like(b) {
        return false;
    }
    let after = if rw.body.before_in_block(a, b) { b } else { a };
    rw.set_after(after);
    let loc = rw.body[after].loc();
    let saved = rw.loc.clone();
    rw.loc = loc;
    let elem = acc_ty.element_type().clone();
    let flat = vty(&[non_unit_acc], elem.clone());
    let (ra, rb) = (rw.body[a].results[0], rw.body[b].results[0]);
    let ca = rw.x86_cast(flat.clone(), ra);
    let cb = rw.x86_cast(flat.clone(), rb);
    let (lo, hi) = shuffle_masks(non_unit_acc, is_signless(&elem, 32) && non_unit_acc == 8);
    let slo = rw.x86_shuffle(flat.clone(), ca, cb, lo);
    let shi = rw.x86_shuffle(flat, ca, cb, hi);
    let na = rw.x86_cast(acc_ty.clone(), slo);
    let nb = rw.x86_cast(acc_ty.clone(), shi);
    rw.loc = saved;
    let pick = |b: &Body<'a>, u: crate::Use| b[u.op].is::<vector::ContractionOp>() || b[u.op].is::<scf::For>();
    rw.replace_uses_if(ra, na, pick);
    rw.replace_uses_if(rb, nb, pick);
    true
}

/// shuffleBeforeWriteLikeOp: the vectors `a` and `b` write interleaved before the first
pub(crate) fn shuffle_before_write<'a>(rw: &mut Rw<'_, 'a>, a: OpId, b: OpId, non_unit_acc: i64, acc_ty: &Type<'a>) -> bool {
    let written = |b: &Body<'a>, op: OpId| b[op].typed::<vector::TransferWriteOp>().map(|w| w.value_to_store).or_else(|| b[op].typed::<vector::StoreOp>().map(|s| s.value_to_store));
    let (Some(va), Some(vb)) = (written(rw.body, a), written(rw.body, b)) else { return false };
    let before = if rw.body.before_in_block(a, b) { a } else { b };
    rw.set_before(before);
    let loc = rw.body[before].loc();
    let saved = rw.loc.clone();
    rw.loc = loc;
    let elem = acc_ty.element_type().clone();
    let flat = vty(&[non_unit_acc], elem.clone());
    let ca = rw.x86_cast(flat.clone(), va);
    let cb = rw.x86_cast(flat.clone(), vb);
    let (lo, hi) = shuffle_masks(non_unit_acc, is_signless(&elem, 32) && non_unit_acc == 8);
    let slo = rw.x86_shuffle(flat.clone(), ca, cb, lo);
    let shi = rw.x86_shuffle(flat, ca, cb, hi);
    let na = rw.x86_cast(acc_ty.clone(), slo);
    let nb = rw.x86_cast(acc_ty.clone(), shi);
    rw.loc = saved;
    rw.modify(a, |body| body.set_operand(a, 0, na));
    rw.modify(b, |body| body.set_operand(b, 0, nb));
    true
}

/// populateVectorContractToFMAPatterns
pub struct VectorContractToFma;

#[crate::patterns]
impl VectorContractToFma {
    /// An outer product contraction of f32 as a broadcast and an FMA
    #[rewrite(vector::ContractionOp)]
    fn contract_outer_product_to_fma<'a>(rw: &mut Rw<'_, 'a>, op: OpId, c: vector::ContractionOp<'a>) -> bool {
        if !kind_is_add(&c) {
            return false;
        }
        let lhs_ty = rw.body[c.lhs].ty.clone();
        let rhs_ty = rw.body[c.rhs].ty.clone();
        if !is_f32(lhs_ty.element_type()) {
            return false;
        }
        let (Some(ls), Some(rs)) = (vdims(&lhs_ty), vdims(&rhs_ty)) else { return false };
        let (nl, nr) = (non_unit(&ls), non_unit(&rs));
        if !nl.is_empty() && !nr.is_empty() {
            return false;
        }
        if nl.len() != 1 && nr.len() != 1 {
            return false;
        }
        let acc_ty = rw.body[c.acc].ty.clone();
        let Some(acs) = vdims(&acc_ty) else { return false };
        if !is_f32(acc_ty.element_type()) {
            return false;
        }
        let na = non_unit(&acs);
        if na.len() != 1 {
            return false;
        }
        rw.set_before(op);
        let f32t = Type::Float(FloatKind::F32);
        let cast_acc = rw.x86_cast(vty(&[na[0]], f32t.clone()), c.acc);
        let fma = if !nr.is_empty() {
            let cl = rw.x86_cast(vty(&[1], f32t.clone()), c.lhs);
            let cr = rw.x86_cast(vty(&[nr[0]], f32t.clone()), c.rhs);
            let t = rw.body[cr].ty.clone();
            let bl = rw.x86_bcast(t.clone(), cl);
            rw.put(vector::FMAOp { lhs: bl, rhs: cr, acc: cast_acc, result: t, ..Default::default() })
        } else {
            let cl = rw.x86_cast(vty(&[nl[0]], f32t.clone()), c.lhs);
            let cr = rw.x86_cast(vty(&[1], f32t.clone()), c.rhs);
            let t = rw.body[cl].ty.clone();
            let br = rw.x86_bcast(t.clone(), cr);
            rw.put(vector::FMAOp { lhs: cl, rhs: br, acc: cast_acc, result: t, ..Default::default() })
        };
        let r = rw.x86_cast(acc_ty, fma);
        rw.replace_op(op, &[r]);
        true
    }
}

/// populateVectorContractToPackedTypeDotProductPatterns
pub struct VectorContractToPackedTypeDotProduct;

impl VectorContractToPackedTypeDotProduct {
    /// isNonUnitDimOperandShuffled
    fn shuffled(b: &Body<'_>, v: ValueId) -> bool {
        let Some(d) = b.def_op(v) else { return false };
        if b[d].is::<vector::Shuffle>() {
            return true;
        }
        b[d].is::<vector::ShapeCastOp>() && b.def_op(b[d].operands()[0]).is_some_and(|s| b[s].is::<vector::Shuffle>())
    }

    /// rewriteUses: `old` as `new` in the contractions and loops that use it
    fn rewrite_uses(rw: &mut Rw<'_, '_>, old: ValueId, new: ValueId) {
        rw.replace_uses_if(old, new, |b, u| b[u.op].is::<vector::ContractionOp>() || b[u.op].is::<scf::For>());
    }

    /// packNonUnitDimOperandToVNNI: the reads `a` and `b` read again as one VNNI-packed pair
    fn pack_to_vnni<'a>(rw: &mut Rw<'_, 'a>, a: OpId, b: OpId, non_unit_acc: i64, ty: &Type<'a>) {
        let a_first = rw.body.before_in_block(a, b);
        if a_first {
            rw.move_after(b, a);
        } else {
            rw.move_after(a, b);
        }
        let after = if a_first { b } else { a };
        rw.set_after(after);
        let loc = rw.body[after].loc();
        let saved = rw.loc.clone();
        rw.loc = loc;
        let elem = ty.element_type().clone();
        let int8 = is_signless(&elem, 8);
        let read_ty = if int8 { vty(&[2, non_unit_acc / 2], elem.clone()) } else { vty(&[non_unit_acc], elem.clone()) };
        let (src, mut indices) = rw.body.read_source(a).expect("a read");
        let src_ty = rw.body[src].ty.clone();
        let src_rank = src_ty.dims().map_or(0, |d| d.len()) as u32;
        let read_rank = vdims(&read_ty).map_or(0, |d| d.len()) as u32;
        let padding = rw.put(mlirformat::ub::PoisonOp { result: elem.clone(), ..Default::default() });
        let map = AffineMap { dims: src_rank, syms: 0, results: (src_rank - read_rank..src_rank).map(AffineExpr::Dim).collect() };
        let in_bounds = Attribute::Array(vec![Attribute::Bool(true); read_rank as usize]);
        let read = |rw: &mut Rw<'_, 'a>, indices: &[ValueId]| {
            rw.put(vector::TransferReadOp {
                base: src,
                indices: indices.to_vec(),
                padding,
                permutation_map: Attribute::from(&map),
                in_bounds: in_bounds.clone(),
                base_ty: src_ty.clone(),
                indices_ty: Type::Index,
                padding_ty: elem.clone(),
                vector: read_ty.clone(),
                ..Default::default()
            })
        };
        let flat = vty(&[non_unit_acc], elem.clone());
        let mut v1 = read(rw, &indices);
        if int8 {
            v1 = rw.x86_cast(flat.clone(), v1);
        }
        let off = rw.x86_index(if int8 { 2 } else { 1 });
        let at = indices.len() - 2;
        let next = rw.put(arith::AddI { lhs: off, rhs: indices[at], result: Type::Index, ..Default::default() });
        indices[at] = next;
        let mut v2 = read(rw, &indices);
        if int8 {
            v2 = rw.x86_cast(flat.clone(), v2);
        }
        const LO_BF16: [i64; 32] = [0, 32, 1, 33, 2, 34, 3, 35, 8, 40, 9, 41, 10, 42, 11, 43, 16, 48, 17, 49, 18, 50, 19, 51, 24, 56, 25, 57, 26, 58, 27, 59];
        const HI_BF16: [i64; 32] = [4, 36, 5, 37, 6, 38, 7, 39, 12, 44, 13, 45, 14, 46, 15, 47, 20, 52, 21, 53, 22, 54, 23, 55, 28, 60, 29, 61, 30, 62, 31, 63];
        const LO_INT8_AVX2: [i64; 32] = [0, 16, 32, 48, 1, 17, 33, 49, 2, 18, 34, 50, 3, 19, 35, 51, 8, 24, 40, 56, 9, 25, 41, 57, 10, 26, 42, 58, 11, 27, 43, 59];
        const HI_INT8_AVX2: [i64; 32] = [4, 20, 36, 52, 5, 21, 37, 53, 6, 22, 38, 54, 7, 23, 39, 55, 12, 28, 44, 60, 13, 29, 45, 61, 14, 30, 46, 62, 15, 31, 47, 63];
        const LO_INT8_AVX10: [i64; 64] = [
            0, 32, 64, 96, 1, 33, 65, 97, 2, 34, 66, 98, 3, 35, 67, 99, 8, 40, 72, 104, 9, 41, 73, 105, 10, 42, 74, 106, 11, 43, 75, 107, 16, 48, 80, 112, 17, 49, 81, 113, 18, 50, 82, 114, 19, 51, 83, 115, 24, 56, 88, 120, 25, 57, 89, 121, 26, 58,
            90, 122, 27, 59, 91, 123,
        ];
        const HI_INT8_AVX10: [i64; 64] = [
            4, 36, 68, 100, 5, 37, 69, 101, 6, 38, 70, 102, 7, 39, 71, 103, 12, 44, 76, 108, 13, 45, 77, 109, 14, 46, 78, 110, 15, 47, 79, 111, 20, 52, 84, 116, 21, 53, 85, 117, 22, 54, 86, 118, 23, 55, 87, 119, 28, 60, 92, 124, 29, 61,
            93, 125, 30, 62, 94, 126, 31, 63, 95, 127,
        ];
        let (lo, hi): (&[i64], &[i64]) = match (int8, non_unit_acc == 32) {
            (false, _) => (&LO_BF16, &HI_BF16),
            (true, true) => (&LO_INT8_AVX2, &HI_INT8_AVX2),
            (true, false) => (&LO_INT8_AVX10, &HI_INT8_AVX10),
        };
        let slo = rw.x86_shuffle(flat.clone(), v1, v2, lo);
        let shi = rw.x86_shuffle(flat, v1, v2, hi);
        let na = rw.x86_cast(ty.clone(), slo);
        let nb = rw.x86_cast(ty.clone(), shi);
        rw.loc = saved;
        let (ra, rb) = (rw.body[a].results[0], rw.body[b].results[0]);
        Self::rewrite_uses(rw, ra, na);
        Self::rewrite_uses(rw, rb, nb);
    }
}

#[crate::patterns]
impl VectorContractToPackedTypeDotProduct {
    /// A contraction of bf16 or i8 as an AVX dot product, packing its operands to VNNI first
    #[rewrite(vector::ContractionOp)]
    fn contract_to_packed_dot<'a>(rw: &mut Rw<'_, 'a>, op: OpId, c: vector::ContractionOp<'a>) -> bool {
        if !kind_is_add(&c) {
            return false;
        }
        let lhs_ty = rw.body[c.lhs].ty.clone();
        let rhs_ty = rw.body[c.rhs].ty.clone();
        let le = lhs_ty.element_type().clone();
        let (bf16, int8) = (is_bf16(&le), is_signless(&le, 8));
        if !bf16 && !int8 {
            return false;
        }
        let blocking: i64 = if bf16 { 2 } else { 4 };
        let Some(maps) = indexing_maps(&c) else { return false };
        let vnni = in_vnni_layout(rw.body, op, &maps, Some(blocking));
        let acc_ty = rw.body[c.acc].ty.clone();
        let Some(acs) = vdims(&acc_ty) else { return false };
        let na = non_unit(&acs);
        if na.len() != 1 {
            return false;
        }
        let nv = na[0];
        if bf16 && !matches!(nv, 4 | 8 | 16) {
            return false;
        }
        if int8 && !matches!(nv, 4 | 8 | 16) {
            return false;
        }
        let (Some(ls), Some(rs)) = (vdims(&lhs_ty), vdims(&rhs_ty)) else { return false };
        let (nl, nr) = (non_unit(&ls), non_unit(&rs));
        // the counts less one, wrapping as C++'s size_t does
        let (nl1, nr1) = (nl.len().wrapping_sub(1), nr.len().wrapping_sub(1));
        if nl1 > 0 && nr1 > 0 {
            return false;
        }
        if nl1 != 1 && nr1 != 1 {
            return false;
        }
        let rhs_multi = nr1 > 0;
        let extra = if rhs_multi { nl.first().copied() } else { nr.first().copied() };
        if !vnni && extra != Some(blocking) {
            return false;
        }
        let ae = acc_ty.element_type().clone();
        if (bf16 && !is_f32(&ae)) || (int8 && !is_signless(&ae, 32)) {
            return false;
        }
        let unit_operand = if rhs_multi { c.lhs } else { c.rhs };
        let mut non_unit_operand = if rhs_multi { c.rhs } else { c.lhs };
        if !vnni {
            let mut pair = None;
            let mut next = rw.body.next_op(op);
            while let Some(n) = next {
                if rw.body[n].is::<vector::ContractionOp>() && rw.body.valid_contract_pair(op, n, rhs_multi, nv) {
                    pair = Some(n);
                    break;
                }
                next = rw.body.next_op(n);
            }
            let acc_read = rw.body.trace_to_read(c.acc);
            if pair.is_none() && (!Self::shuffled(rw.body, non_unit_operand) || acc_read.is_some()) {
                return false;
            }
            if acc_read.is_some() {
                let Some(p) = pair else { return false };
                let pc = rw.body[p].typed::<vector::ContractionOp>().expect("a contraction").clone();
                let (r0, r1) = (rw.body.trace_to_read(c.acc), rw.body.trace_to_read(pc.acc));
                let (w0, w1) = (rw.body.trace_to_write(rw.body[op].results[0]), rw.body.trace_to_write(rw.body[p].results[0]));
                let (Some(r0), Some(r1)) = (r0, r1) else { return false };
                let (Some(w0), Some(w1)) = (w0, w1) else { return false };
                if rw.body.before_in_block(op, r1) {
                    return false;
                }
                if rw.body.before_in_block(w0, p) {
                    return false;
                }
                if !shuffle_after_read(rw, r0, r1, nv, &acc_ty) {
                    return false;
                }
                if !shuffle_before_write(rw, w0, w1, nv, &acc_ty) {
                    return false;
                }
            }
            if !Self::shuffled(rw.body, non_unit_operand) {
                let Some(p) = pair else { return false };
                let pc = rw.body[p].typed::<vector::ContractionOp>().expect("a contraction").clone();
                let pair_operand = if rhs_multi { pc.rhs } else { pc.lhs };
                let (Some(ra), Some(rb)) = (rw.body.trace_to_read(non_unit_operand), rw.body.trace_to_read(pair_operand)) else { return false };
                let ty = if rhs_multi { rhs_ty.clone() } else { lhs_ty.clone() };
                Self::pack_to_vnni(rw, ra, rb, blocking * nv, &ty);
                let now = rw.body[op].typed::<vector::ContractionOp>().expect("still the contraction");
                non_unit_operand = if rhs_multi { now.rhs } else { now.lhs };
            }
        }
        let now = rw.body[op].typed::<vector::ContractionOp>().expect("still the contraction").clone();
        rw.set_before(op);
        let cast_acc = rw.x86_cast(vty(&[nv], ae.clone()), now.acc);
        let (nt, ut) = if rhs_multi { (rhs_ty.clone(), lhs_ty.clone()) } else { (lhs_ty.clone(), rhs_ty.clone()) };
        let i32t = Type::int(32);
        let cast_nu = rw.x86_cast(vty(&[blocking * nv], nt.element_type().clone()), non_unit_operand);
        let cast_u = rw.x86_cast(vty(&[blocking], ut.element_type().clone()), unit_operand);
        let bc_u = rw.x86_bitcast(vty(&[1], i32t.clone()), cast_u);
        let br_u = rw.x86_bcast(vty(&[nv], i32t.clone()), bc_u);
        let pk_ty = rw.body[cast_nu].ty.clone();
        let pk = rw.x86_bitcast(pk_ty.clone(), br_u);
        let dp = if bf16 {
            rw.put(x86::DotBF16Op { src: cast_acc, a: pk, b: cast_nu, a_ty: pk_ty, dst: vty(&[nv], Type::Float(FloatKind::F32)), ..Default::default() })
        } else if na[0] == 16 {
            rw.put(x86::AVX10DotInt8Op { w: cast_acc, a: pk, b: cast_nu, a_ty: pk_ty, dst: vty(&[nv], i32t), ..Default::default() })
        } else {
            rw.put(x86::DotInt8Op { w: cast_acc, a: pk, b: cast_nu, a_ty: pk_ty, dst: vty(&[nv], i32t), ..Default::default() })
        };
        let r = rw.x86_cast(acc_ty, dp);
        rw.replace_op(op, &[r]);
        true
    }
}

/// populateShuffleVectorFMAOpsPatterns
pub struct ShuffleVectorFmaOps;

impl ShuffleVectorFmaOps {
    fn is_cvt(b: &Body<'_>, v: ValueId) -> bool {
        b.def_op(v).is_some_and(|d| b[d].is::<x86::CvtPackedEvenIndexedToF32Op>())
    }

    /// validateFMAOperands
    fn valid_operand(b: &Body<'_>, v: ValueId) -> bool {
        b.def_op(v).is_some_and(|d| b[d].is::<x86::CvtPackedEvenIndexedToF32Op>() || b[d].is::<x86::BcstToPackedF32Op>()) && b[v].uses.len() == 1
    }

    /// validateVectorFMAOp
    fn valid(b: &Body<'_>, fma: OpId) -> bool {
        let Some(f) = b[fma].typed::<vector::FMAOp>() else { return false };
        if !Self::is_cvt(b, f.lhs) && !Self::is_cvt(b, f.rhs) {
            return false;
        }
        if !Self::valid_operand(b, f.lhs) || !Self::valid_operand(b, f.rhs) {
            return false;
        }
        let (dl, dr) = (b.def_op(f.lhs).expect("checked"), b.def_op(f.rhs).expect("checked"));
        if b[dl].parent != b[dr].parent || b[dl].parent != b[fma].parent {
            return false;
        }
        let r = b[fma].results[0];
        let Some(u) = b[r].uses.single() else { return false };
        b[u.op].parent == b[fma].parent
    }

    /// moveFMA: the FMA and its operands' producers right before its consumer (or the consumer
    /// of the shape cast it feeds)
    fn move_fma(rw: &mut Rw<'_, '_>, fma: OpId) {
        let b = &*rw.body;
        let f = b[fma].typed::<vector::FMAOp>().expect("an FMA").clone();
        let (dl, dr) = (b.def_op(f.lhs).expect("checked"), b.def_op(f.rhs).expect("checked"));
        let consumer = b[b[fma].results[0]].uses.first().expect("one use").op;
        if b[consumer].is::<vector::ShapeCastOp>() {
            let sr = b[consumer].results[0];
            if let Some(u) = b[sr].uses.single()
                && b[u.op].parent == b[fma].parent
            {
                let next = u.op;
                rw.move_op_before(dl, next);
                rw.move_op_before(dr, next);
                rw.move_op_before(fma, next);
                rw.move_op_before(consumer, next);
                return;
            }
        }
        rw.move_op_before(dl, consumer);
        rw.move_op_before(dr, consumer);
        rw.move_op_before(fma, consumer);
    }
}

#[crate::patterns]
impl ShuffleVectorFmaOps {
    /// The FMAs after one of converted operands moved each before its consumer
    #[rewrite(vector::FMAOp)]
    fn interleave_fmas<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: vector::FMAOp<'a>) -> bool {
        if !Self::valid(rw.body, op) {
            return false;
        }
        let mut fmas = Vec::new();
        let mut stop_at_dependent = true;
        let mut next = rw.body.next_op(op);
        while let Some(n) = next {
            next = rw.body.next_op(n);
            let Some(f) = rw.body[n].typed::<vector::FMAOp>() else { continue };
            let cvt = Self::is_cvt(rw.body, f.lhs) || Self::is_cvt(rw.body, f.rhs);
            if cvt && stop_at_dependent {
                break;
            }
            if Self::valid(rw.body, n) {
                fmas.push(n);
            }
            stop_at_dependent = false;
        }
        if fmas.is_empty() {
            return false;
        }
        fmas.push(op);
        for f in fmas {
            Self::move_fma(rw, f);
        }
        true
    }
}

/// populateSinkVectorProducerOpsPatterns
pub struct SinkVectorProducerOps;

impl SinkVectorProducerOps {
    /// getSameBlockUsers: the users of `op`'s results, if all are in its block
    fn same_block_users(b: &Body<'_>, op: OpId) -> Option<Vec<OpId>> {
        let mut users = Vec::new();
        for r in &b[op].results {
            for u in &b[*r].uses {
                if b[u.op].parent != b[op].parent {
                    return None;
                }
                users.push(u.op);
            }
        }
        Some(users)
    }

    /// checkLooping
    fn looping(b: &Body<'_>, op: OpId) -> bool {
        let mut ops = vec![op];
        let mut next = b.next_op(op);
        while let Some(n) = next {
            if !b.is_read_like(n) {
                break;
            }
            ops.push(op);
            next = b.next_op(n);
        }
        ops.iter().all(|o| Self::same_block_users(b, *o).is_some_and(|users| next.is_some_and(|n| users.contains(&n))))
    }

    fn sink(rw: &mut Rw<'_, '_>, op: OpId) -> bool {
        let b = &*rw.body;
        let Some(users) = Self::same_block_users(b, op) else { return false };
        if Self::looping(b, op) {
            return false;
        }
        let mut all_users: Vec<(OpId, Vec<OpId>)> = vec![(op, users)];
        let mut first_user: BTreeMap<OpId, OpId> = BTreeMap::new();
        let mut order = Vec::new();
        let mut next = b.next_op(op);
        while let Some(n) = next {
            next = b.next_op(n);
            if b.is_read_like(n) {
                if let Some(u) = Self::same_block_users(b, n)
                    && !all_users.iter().any(|(p, _)| *p == n)
                {
                    all_users.push((n, u));
                }
            } else {
                let hit: Vec<OpId> = all_users.iter().filter(|(_, u)| u.contains(&n)).map(|(p, _)| *p).collect();
                for p in &hit {
                    if first_user.insert(*p, n).is_none() {
                        order.push(*p);
                    }
                }
                all_users.retain(|(p, _)| !hit.contains(p));
            }
        }
        for p in order {
            let consumer = first_user[&p];
            rw.move_op_before(p, consumer);
        }
        true
    }
}

#[crate::patterns]
impl SinkVectorProducerOps {
    /// The reads after a read moved each before its first user
    #[rewrite(vector::TransferReadOp)]
    fn sink_transfer_read<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: vector::TransferReadOp<'a>) -> bool {
        Self::sink(rw, op)
    }

    #[rewrite(vector::LoadOp)]
    fn sink_load<'a>(rw: &mut Rw<'_, 'a>, op: OpId, _: vector::LoadOp<'a>) -> bool {
        Self::sink(rw, op)
    }
}
