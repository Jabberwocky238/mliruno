//! `xegpu-vector-linearize`（MLIR `XeGPUVectorLinearize.cpp`）：把秩 ≥ 2 的向量摊平成一维，好让后面按 SIMD 通道分发。
//!
//! 1. 预降级（贪心）：`broadcast` 降一维、`gather` 逐行再逐元素改成带条件的 `vector.load`、二维 `transpose` 改成 `shape_cast` + 一维 `shuffle`（16×16 时用
//!    `Shuffle16x16` 的 64 个 `shuffle`）；
//! 2. `vector.load` / `store` 按最内维展开成 `vector<1x..x1xN>`；
//! 3. 线性化（MLIR `populateVectorLinearize*`）：vector 方言的 op、常量与可向量化 op 的秩 ≥ 2 向量换成一维，
//!    `extract` / `insert`（及 strided 版）与 `shuffle` 改成一维 `shuffle`；与没改的 op 之间用 `vector.shape_cast` 接上。

use crate::analysis::{fixed_vector_dims, tile_offsets};
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, OpId, Traits, Ty, TypeData, ValueId};
use mlirformat::{Const, Shaped};
use mlirformat::dialects::{affine, arith, memref, scf, ub, vector};
use mlircontext::{At, Def, StaticSingleAssignment};

use crate::passes::Canonicalize;
use crate::passes::conversions::{BroadcastLowering, TransposeUnitDimToShapeCast, UnrollGather};
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// 摊平向量
pub struct XeGPUVectorLinearize {
    lower: Canonicalize,
    unroll: Canonicalize,
    behaviors: Behaviors,
}

impl Default for XeGPUVectorLinearize {
    fn default() -> Self {
        Self::new()
    }
}

impl XeGPUVectorLinearize {
    pub fn new() -> Self {
        // 同 `applyPatternsGreedily` 的缺省：后序、从后往前
        let mut rules = RuleTable::new();
        rules.add(BroadcastLowering).add(UnrollGather).add(GatherToConditionalLoads).add(TransposeUnitDimToShapeCast).add(TransposeToShuffle);
        let mut lower = Canonicalize::new().top_down(false);
        *lower.rules_mut() = rules;
        let mut rules = RuleTable::new();
        rules.add(UnrollLoad).add(UnrollStore);
        let mut unroll = Canonicalize::new().top_down(false);
        *unroll.rules_mut() = rules;
        Self { lower, unroll, behaviors: Behaviors::upstream() }
    }
}

impl Pass for XeGPUVectorLinearize {
    fn name(&self) -> &str {
        "xegpu-vector-linearize"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.lower.run(cx, ssa, op, exec)?;
        self.unroll.run(cx, ssa, op, exec)?;
        let ops: Vec<OpId> = ssa.op(op).preorder().skip(1).collect();
        let mut casts = Casts::default();
        for o in ops {
            if ssa.op(o).exists() {
                linearize(cx, ssa, &self.behaviors, &mut casts, o);
            }
        }
        // 同转换驱动：只留下用得上的 `shape_cast`
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        while let Some(i) = casts.made.iter().rposition(|&c| rw.ssa().op(c).exists() && !rw.ssa().value(rw.ssa().op(c).result(0)).has_uses()) {
            let c = casts.made.remove(i);
            rw.erase(c);
        }
        Ok(())
    }
}


/// 要摊平的向量（秩 ≥ 2、定长；MLIR `isLinearizableVector`）
fn linearizable(ty: Ty) -> bool {
    fixed_vector_dims(ty).is_some_and(|d| d.len() >= 2)
}

fn flat(ty: Ty) -> Ty {
    let n: i64 = fixed_vector_dims(ty).map_or(1, |d| d.iter().product());
    Type::vector(&[n], &[], ty.element_type().owned())
}

fn ints(a: Attr) -> Vec<i64> {
    a.ints().unwrap_or_default()
}

/// 本 pass 建的 `shape_cast`：(原值, 一维值) 的缓存与建过的 op（最后删掉没用上的）
#[derive(Default)]
struct Casts {
    flat: Vec<(ValueId, ValueId)>,
    made: Vec<OpId>,
}

/// 值的一维形式（MLIR 转换驱动的目标物化）：本身由一维值 `shape_cast` 来的就取那个一维值；否则在值的定义处
/// （块参数在块首）补一个 `shape_cast`，同一个值只补一次
fn flat_of(rw: &mut Rewriter<'_, '_>, casts: &mut Casts, v: ValueId) -> ValueId {
    let ty = rw.ty_of(v);
    if !linearizable(&ty) {
        return v;
    }
    let want = flat(&ty);
    if let Some(c) = rw.ssa().value(v).defining::<vector::ShapeCastOp>()
        && *rw.ssa().value(c.source).ty() == want
    {
        return c.source;
    }
    if let Some(&(_, f)) = casts.flat.iter().find(|(o, _)| *o == v) {
        return f;
    }
    let at = match rw.ssa().value(v).def() {
        Def::Result(d, _) => At::After(d),
        Def::Arg(b, _) => At::Start(b),
        Def::Forward => return v,
    };
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&want);
    let c = rw.create_at(&vector::ShapeCastOp { source: v, result: result_ty, ..Default::default() }, at);
    casts.made.push(c);
    let f = rw.ssa().op(c).result(0);
    casts.flat.push((v, f));
    f
}

/// 一维结果 `lin` 换回 `op` 原来的结果类型，替换 `op`
fn finish(rw: &mut Rewriter<'_, '_>, casts: &mut Casts, op: OpId, lin: ValueId) {
    let orig = rw.ty_of(rw.ssa().op(op).result(0));
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&orig);
    let c = rw.create(&vector::ShapeCastOp { source: lin, result: result_ty, ..Default::default() }, op);
    casts.made.push(c);
    let back = rw.ssa().op(c).result(0);
    rw.replace(op, &[back]);
}

/// 小形状按 `offsets` 嵌进大形状时各元素在大形状里的线性下标（MLIR `getStridedSliceInsertionIndices`）
fn slice_indices(small: &[i64], large: &[i64], offsets: &[i64]) -> Vec<i64> {
    let mut strides = vec![1i64; large.len()];
    for i in (0..large.len().saturating_sub(1)).rev() {
        strides[i] = strides[i + 1] * large[i + 1];
    }
    // 偏移只给前几维时，其余维从 0 起；小形状只给后几维时前面补 1
    let pad = large.len() - small.len();
    let small: Vec<i64> = core::iter::repeat_n(1, pad).chain(small.iter().copied()).collect();
    let n: i64 = small.iter().product();
    (0..n)
        .map(|mut k| {
            let mut idx = 0;
            for d in (0..large.len()).rev() {
                let j = k % small[d];
                k /= small[d];
                idx += (offsets.get(d).copied().unwrap_or(0) + j) * strides[d];
            }
            idx
        })
        .collect()
}

/// 线性下标：`pos` 处在形状 `shape` 里的起点
fn linear_offset(shape: &[i64], pos: &[i64]) -> i64 {
    let mut size: i64 = shape.iter().product();
    let mut off = 0;
    for (i, p) in pos.iter().enumerate() {
        size /= shape[i];
        off += p * size;
    }
    off
}

fn shuffle(rw: &mut Rewriter<'_, '_>, v1: ValueId, v2: ValueId, mask: &[i64], ty: Ty, before: OpId) -> ValueId {
    rw.create_value(&vector::Shuffle { v1, v2, mask: Attribute::dense_i64(mask), vector: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() }, before)
}

/// 摊平一个 op（不支持的形式原样保留）
fn linearize(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, behaviors: &Behaviors, casts: &mut Casts, o: OpId) {
    let data = ssa.op(o).data();
    let name = ssa.op(o).name();
    let constant = cx.ctx().has_trait(data, Traits::CONSTANT_LIKE);
    let vectorizable = cx.ctx().has_trait(data, Traits::VECTORIZABLE);
    if !(name.starts_with("vector.") || constant || vectorizable) || ssa.op(o).is::<vector::ShapeCastOp>() {
        return;
    }
    let touches = ssa.op(o).operands().iter().chain(ssa.op(o).results()).any(|&v| linearizable(ssa.value(v).ty()));
    if !touches {
        return;
    }
    let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
    if typed(&mut rw, casts, o) || !vectorizable {
        return;
    }
    // 可向量化的 op（arith、math 等）：操作数换成一维，结果类型就地改成一维，再 `shape_cast` 回去
    let operands = rw.ssa().op(o).operands().to_vec();
    for (i, v) in operands.into_iter().enumerate() {
        let f = flat_of(&mut rw, casts, v);
        if f != v {
            rw.set_operand(o, i, f);
        }
    }
    drop(rw);
    let results = ssa.op(o).results().to_vec();
    let mut changed = Vec::new();
    for r in results {
        let ty = ssa.value(r).ty().owned();
        if linearizable(&ty) {
            let h_ty = ssa.cfg().interners().legacy_ty(&flat(&ty));
            ssa.value_mut(r).set_ty(h_ty);
            changed.push((r, ty));
        }
    }
    let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
    for (r, ty) in changed.into_iter().rev() {
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&ty);
        let c = rw.create_at(&vector::ShapeCastOp { source: r, result: result_ty, ..Default::default() }, At::After(o));
        casts.made.push(c);
        let back = rw.ssa().op(c).result(0);
        rw.replace_all_uses(r, back);
        rw.set_operand(c, 0, r);
    }
}

/// 有专门改写的 op；改了返回 `true`
fn typed(rw: &mut Rewriter<'_, '_>, casts: &mut Casts, o: OpId) -> bool {
    let op = rw.ssa().op(o);
    if let Some(e) = op.get::<vector::ExtractStridedSliceOp>() {
        let (Some(large), Some(small)) = (fixed_vector_dims(rw.ssa().value(e.source).ty()), fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(e.result))) else { return false };
        if ints(&e.strides).iter().any(|&s| s != 1) {
            return false;
        }
        let idx = slice_indices(&small, &large, &ints(&e.offsets));
        let src = flat_of(rw, casts, e.source);
        let lin = shuffle(rw, src, src, &idx, flat(rw.ssa().cfg().interners().legacy_type(e.result)), o);
        finish(rw, casts, o, lin);
        return true;
    }
    if let Some(s) = op.get::<vector::InsertStridedSliceOp>() {
        let (Some(small), Some(large)) = (fixed_vector_dims(rw.ssa().value(s.value_to_store).ty()), fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(s.result))) else { return false };
        if ints(&s.strides).iter().any(|&x| x != 1) {
            return false;
        }
        let n: i64 = large.iter().product();
        let mut mask: Vec<i64> = (0..n).collect();
        for (i, k) in slice_indices(&small, &large, &ints(&s.offsets)).into_iter().enumerate() {
            mask[k as usize] = i as i64 + n;
        }
        let dest = flat_of(rw, casts, s.dest);
        let src = flat_of(rw, casts, s.value_to_store);
        let lin = shuffle(rw, dest, src, &mask, flat(rw.ssa().cfg().interners().legacy_type(s.result)), o);
        finish(rw, casts, o, lin);
        return true;
    }
    if let Some(s) = op.get::<vector::Shuffle>() {
        let Some(shape) = fixed_vector_dims(rw.ssa().value(s.v1).ty()) else { return false };
        let len: i64 = shape[1..].iter().product();
        let mask: Vec<i64> = ints(&s.mask).iter().flat_map(|&m| (0..len).map(move |j| if m < 0 { m } else { m * len + j })).collect();
        let (v1, v2) = (flat_of(rw, casts, s.v1), flat_of(rw, casts, s.v2));
        let lin = shuffle(rw, v1, v2, &mask, flat(rw.ssa().cfg().interners().legacy_type(s.vector)), o);
        finish(rw, casts, o, lin);
        return true;
    }
    if let Some(e) = op.get::<vector::ExtractOp>() {
        let Some(shape) = fixed_vector_dims(rw.ssa().value(e.source).ty()) else { return false };
        if !e.dynamic_position.is_empty() {
            return false;
        }
        let off = linear_offset(&shape, &ints(&e.static_position));
        let src = flat_of(rw, casts, e.source);
        match fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(e.result)) {
            None => {
                let result_ty = e.result;
                let v = rw.create_value(&vector::ExtractOp { source: src, static_position: Attribute::dense_i64(&[off]), result: result_ty, ..Default::default() }, o);
                rw.replace(o, &[v]);
            }
            Some(d) => {
                let n: i64 = d.iter().product();
                let idx: Vec<i64> = (off..off + n).collect();
                let lin = shuffle(rw, src, src, &idx, flat(rw.ssa().cfg().interners().legacy_type(e.result)), o);
                if linearizable(rw.ssa().cfg().interners().legacy_type(e.result)) {
                    finish(rw, casts, o, lin);
                } else {
                    rw.replace(o, &[lin]);
                }
            }
        }
        return true;
    }
    if let Some(i) = op.get::<vector::InsertOp>() {
        let Some(shape) = fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(i.result)) else { return false };
        if !i.dynamic_position.is_empty() {
            return false;
        }
        let off = linear_offset(&shape, &ints(&i.static_position));
        let dest = flat_of(rw, casts, i.dest);
        let src = flat_of(rw, casts, i.value_to_store);
        let n: i64 = shape.iter().product();
        let lin = match fixed_vector_dims(rw.ssa().value(i.value_to_store).ty()) {
            None => rw.create_value(&vector::InsertOp { value_to_store: src, dest, static_position: Attribute::dense_i64(&[off]), result: rw.ssa().cfg().interners().legacy_ty(&flat(rw.ssa().cfg().interners().legacy_type(i.result))), ..Default::default() }, o),
            Some(d) => {
                let k: i64 = d.iter().product();
                let mask: Vec<i64> = (0..n).map(|j| if j >= off && j < off + k { n + j - off } else { j }).collect();
                shuffle(rw, dest, src, &mask, flat(rw.ssa().cfg().interners().legacy_type(i.result)), o)
            }
        };
        finish(rw, casts, o, lin);
        return true;
    }
    if let Some(c) = op.get::<arith::Constant>() {
        if !linearizable(rw.ssa().cfg().interners().legacy_type(c.result)) {
            return false;
        }
        let Ok(k) = Const::try_from(&c.value) else { return false };
        let value = Attribute::from(Const { ty: flat(rw.ssa().cfg().interners().legacy_type(c.result)), ..k });
        let h_result = rw.ssa().cfg().interners().legacy_ty(&flat(rw.ssa().cfg().interners().legacy_type(c.result)));
        let lin = rw.create_value(&arith::Constant { value, result: h_result, ..Default::default() }, o);
        finish(rw, casts, o, lin);
        return true;
    }
    if let Some(p) = op.get::<ub::PoisonOp>() {
        if !linearizable(rw.ssa().cfg().interners().legacy_type(p.result)) {
            return false;
        }
        let h_result = rw.ssa().cfg().interners().legacy_ty(&flat(rw.ssa().cfg().interners().legacy_type(p.result)));
        let lin = rw.create_value(&ub::PoisonOp { result: h_result, ..p.clone() }, o);
        finish(rw, casts, o, lin);
        return true;
    }
    if let Some(b) = op.get::<vector::BitCastOp>() {
        let src = flat_of(rw, casts, b.source);
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&flat(rw.ssa().cfg().interners().legacy_type(b.result)));
        let lin = rw.create_value(&vector::BitCastOp { source: src, result: result_ty, ..Default::default() }, o);
        finish(rw, casts, o, lin);
        return true;
    }
    if let Some(l) = op.get::<vector::LoadOp>() {
        if !fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(l.result)).is_some_and(|d| d[..d.len() - 1].iter().all(|&x| x == 1)) {
            return false;
        }
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&flat(rw.ssa().cfg().interners().legacy_type(l.result)));
        let lin = rw.create_value(&vector::LoadOp { result: result_ty, ..l.clone() }, o);
        finish(rw, casts, o, lin);
        return true;
    }
    if let Some(s) = op.get::<vector::StoreOp>() {
        let ty = rw.ty_of(s.value_to_store);
        if !fixed_vector_dims(&ty).is_some_and(|d| d[..d.len() - 1].iter().all(|&x| x == 1)) {
            return false;
        }
        let v = flat_of(rw, casts, s.value_to_store);
        rw.create(&vector::StoreOp { value_to_store: v, ..s.clone() }, o);
        rw.erase(o);
        return true;
    }
    // 其余 vector 方言 op（create_mask、from_elements 等）暂不摊平；别的方言走通用的可向量化路径
    rw.ssa().op(o).name().starts_with("vector.")
}

/// 2D 切片上的转置（只有两维大于 1，且这两维互换；MLIR `isTranspose2DSlice`）→ 大于 1 的两维 (m, n)
fn transpose_2d(shape: &[i64], perm: &[i64]) -> Option<(i64, i64)> {
    let big: Vec<usize> = (0..shape.len()).filter(|&i| shape[i] > 1).collect();
    let [d0, d1] = big[..] else { return None };
    let first = perm.iter().find(|&&p| p as usize == d0 || p as usize == d1)?;
    (*first as usize == d1).then_some((shape[d0], shape[d1]))
}

/// 二维转置 → `shape_cast` + `shuffle`（MLIR `TransposeOp2DToShuffleLowering`，`Shuffle16x16`）
struct TransposeToShuffle;

impl<'a> Rule<'a> for TransposeToShuffle {
    type Root = vector::TransposeOp;

    fn rewrite(&self, t: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src_ty = rw.ty_of(t.vector);
        let Some(shape) = fixed_vector_dims(&src_ty) else { return false };
        let Some((m, n)) = transpose_2d(&shape, &ints(&t.permutation)) else { return false };
        let elem = src_ty.element_type().owned();
        let flat_ty = Type::vector(&[m * n], &[], elem.clone());
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&flat_ty);
        let input = rw.create_value(&vector::ShapeCastOp { source: t.vector, result: result_ty, ..Default::default() }, op);
        let res = if m == 16 && n == 16 {
            let square = Type::vector(&[m, n], &[], elem);
            let result_ty = rw.ssa().cfg().interners().legacy_ty(&square);
            let input = rw.create_value(&vector::ShapeCastOp { source: input, result: result_ty, ..Default::default() }, op);
            shuffle_16x16(rw, input, op)
        } else {
            let mask: Vec<i64> = (0..n).flat_map(|j| (0..m).map(move |i| i * n + j)).collect();
            shuffle(rw, input, input, &mask, flat_ty, op)
        };
        let result_ty = t.result;
        let out = rw.create_value(&vector::ShapeCastOp { source: res, result: result_ty, ..Default::default() }, op);
        rw.replace(op, &[out]);
        true
    }
}

/// 每 128 位一组重复 `vals`（512 位、16 个 32 位元素）
fn lane_perm(vals: [i64; 4]) -> Vec<i64> {
    (0..16).step_by(4).flat_map(|i| vals.map(|v| v + i)).collect()
}

/// 4 个 128 位块的选择（同 `_mm512_shuffle_i32x4`）
fn shuffle_128x4(mask: u8) -> Vec<i64> {
    let pick = |base: i64, c: u8| (0..4).map(move |k| base + 4 * i64::from(c) + k);
    pick(0, mask & 3).chain(pick(0, (mask >> 2) & 3)).chain(pick(16, (mask >> 4) & 3)).chain(pick(16, (mask >> 6) & 3)).collect()
}

/// 16×16 转置的 shuffle 序列（MLIR `transposeToShuffle16x16`）
fn shuffle_16x16(rw: &mut Rewriter<'_, '_>, source: ValueId, op: OpId) -> ValueId {
    let src_ty = rw.ty_of(source);
    let elem = src_ty.element_type().owned();
    let row = Type::vector(&[16], &[], elem);
    let vs: Vec<ValueId> = (0..16)
        .map(|i| rw.create_value(&vector::ExtractOp { source, static_position: Attribute::dense_i64(&[i]), result: rw.ssa().cfg().interners().legacy_ty(&row), ..Default::default() }, op))
        .collect();
    let sh = |rw: &mut Rewriter<'_, '_>, a: ValueId, b: ValueId, mask: Vec<i64>| shuffle(rw, a, b, &mask, row.clone(), op);
    let (lo_ps, hi_ps) = (lane_perm([0, 16, 1, 17]), lane_perm([2, 18, 3, 19]));
    let (lo_pd, hi_pd) = (lane_perm([0, 1, 16, 17]), lane_perm([2, 3, 18, 19]));
    let mut t = Vec::with_capacity(16);
    for k in 0..8 {
        t.push(sh(rw, vs[2 * k], vs[2 * k + 1], lo_ps.clone()));
        t.push(sh(rw, vs[2 * k], vs[2 * k + 1], hi_ps.clone()));
    }
    // r0..rf：(t0,t2) (t1,t3) (t4,t6) (t5,t7) ...，每对先 lo 后 hi
    let mut r = Vec::with_capacity(16);
    for g in 0..4 {
        let b = 4 * g;
        for (x, y) in [(b, b + 2), (b + 1, b + 3)] {
            r.push(sh(rw, t[x], t[y], lo_pd.clone()));
            r.push(sh(rw, t[x], t[y], hi_pd.clone()));
        }
    }
    let mut u = vec![source; 16];
    for (half, base) in [(0usize, 0usize), (8, 8)] {
        for k in 0..4 {
            u[half + k] = sh(rw, r[base + k], r[base + k + 4], shuffle_128x4(0x88));
        }
        for k in 0..4 {
            u[half + 4 + k] = sh(rw, r[base + k], r[base + k + 4], shuffle_128x4(0xdd));
        }
    }
    let mut out = vec![source; 16];
    for k in 0..8 {
        out[k] = sh(rw, u[k], u[k + 8], shuffle_128x4(0x88));
    }
    for k in 0..8 {
        out[k + 8] = sh(rw, u[k], u[k + 8], shuffle_128x4(0xdd));
    }
    let h_result = rw.ssa().cfg().interners().legacy_ty(&src_ty);
    let mut res = rw.create_value(&ub::PoisonOp { result: h_result, ..Default::default() }, op);
    for (i, v) in out.into_iter().enumerate() {
        res = rw.create_value(&vector::InsertOp { value_to_store: v, dest: res, static_position: Attribute::dense_i64(&[i as i64]), result: rw.ssa().cfg().interners().legacy_ty(&src_ty), ..Default::default() }, op);
    }
    res
}

/// `vector.load` / `store` 的展开形状 `[1, .., 1, N]`；已是这个形状时不展开
fn native(ty: Ty) -> Option<(Vec<i64>, Vec<i64>)> {
    let d = fixed_vector_dims(ty).filter(|d| d.len() >= 2)?;
    let mut tile = vec![1; d.len()];
    *tile.last_mut()? = *d.last()?;
    (tile != d).then_some((d, tile))
}


/// 下标的后几维加上块的起点（MLIR `sliceLoadStoreIndices`）
fn slice_indices_at(rw: &mut Rewriter<'_, '_>, indices: &[ValueId], offsets: &[i64], before: OpId) -> Vec<ValueId> {
    let skip = indices.len() - offsets.len();
    let mut out = indices.to_vec();
    for (i, &off) in offsets.iter().enumerate() {
        let k = rw.create_value(&arith::Constant { value: Attribute::integer(i128::from(off), Ty::INDEX), result: Ty::INDEX, ..Default::default() }, before);
        out[skip + i] = rw.create_value(&arith::AddI { lhs: indices[skip + i], rhs: k, result: Ty::INDEX, ..Default::default() }, before);
    }
    out
}

/// MLIR `UnrollLoadPattern`
struct UnrollLoad;

impl<'a> Rule<'a> for UnrollLoad {
    type Root = vector::LoadOp;

    fn rewrite(&self, l: &vector::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((shape, tile)) = native(rw.ssa().cfg().interners().legacy_type(l.result)) else { return false };
        let elem = rw.ssa().cfg().interners().legacy_type(l.result).element_type().owned();
        let Some(zero) = mlirformat::Scalar::zero(&elem) else { return false };
        let value = Attribute::from(Const::splat(zero, rw.ssa().cfg().interners().legacy_type(l.result).clone()));
        let h_result = rw.ssa().cfg().interners().legacy_ty(&rw.ssa().cfg().interners().legacy_type(l.result));
        let mut res = rw.create_value(&arith::Constant { value, result: h_result, ..Default::default() }, op);
        let tile_ty = Type::vector(&tile, &[], elem);
        let ones = vec![1; tile.len()];
        for off in tile_offsets(&shape, &tile) {
            let indices = slice_indices_at(rw, &l.indices, &off, op);
            let result_ty = rw.ssa().cfg().interners().legacy_ty(&tile_ty);
            let part = rw.create_value(&vector::LoadOp { indices, result: result_ty, ..l.clone() }, op);
            let ins = vector::InsertStridedSliceOp {
                value_to_store: part,
                dest: res,
                offsets: Attribute::int_array(&off),
                strides: Attribute::int_array(&ones),
                result: l.result.clone(),
                ..Default::default()
            };
            res = rw.create_value(&ins, op);
        }
        rw.replace(op, &[res]);
        true
    }
}

/// MLIR `UnrollStorePattern`
struct UnrollStore;

impl<'a> Rule<'a> for UnrollStore {
    type Root = vector::StoreOp;

    fn rewrite(&self, s: &vector::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ty_of(s.value_to_store);
        let Some((shape, tile)) = native(&ty) else { return false };
        let tile_ty = Type::vector(&tile, &[], ty.element_type().owned());
        let ones = vec![1; tile.len()];
        for off in tile_offsets(&shape, &tile) {
            let indices = slice_indices_at(rw, &s.indices, &off, op);
            let ext = vector::ExtractStridedSliceOp {
                source: s.value_to_store,
                offsets: Attribute::int_array(&off),
                sizes: Attribute::int_array(&tile),
                strides: Attribute::int_array(&ones),
                result: rw.ssa().cfg().interners().legacy_ty(&tile_ty),
                ..Default::default()
            };
            let part = rw.create_value(&ext, op);
            rw.create(&vector::StoreOp { value_to_store: part, indices, ..s.clone() }, op);
        }
        rw.erase(op);
        true
    }
}

/// 一维 `gather` → 逐元素 `scf.if` 里 `vector.load`（MLIR `Gather1DToConditionalLoads`；只做 memref 源）
struct GatherToConditionalLoads;

impl<'a> Rule<'a> for GatherToConditionalLoads {
    type Root = vector::GatherOp;

    fn rewrite(&self, g: &vector::GatherOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(shape) = fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(g.result)).filter(|d| d.len() == 1) else { return false };
        let base_ty = rw.ty_of(g.base);
        let Ok(mem) = Shaped::memref(base_ty) else { return false };
        // 最内维步长须为 1
        if mem.strides_and_offset().is_some_and(|(s, _)| s.last().is_some_and(|&x| x != 1)) && shape[0] != 1 {
            return false;
        }
        let Some(base_shape) = base_ty.dims() else { return false };
        let elem = rw.ssa().cfg().interners().legacy_type(g.result).element_type().owned();
        let one_ty = Type::vector(&[1], &[], elem.clone());
        let idx_ty = rw.ty_of(g.indices);
        let index_vec = if *idx_ty.element_type() == Ty::INDEX {
            g.indices
        } else {
            let to = Type::vector(&fixed_vector_dims(&idx_ty).unwrap_or_default(), &[], Ty::INDEX);
            rw.create_value(&arith::IndexCast { input: g.indices, out: rw.ssa().cfg().interners().legacy_ty(&to), ..Default::default() }, op)
        };
        let mut offsets = g.offsets.clone();
        let last = *offsets.last().unwrap_or(&g.base);
        // 多维 memref：按形状线性化偏移，逐元素再拆回各维
        let delinearize = base_shape.len() > 1;
        let mut basis = (Vec::new(), Vec::new());
        let mut linear = None;
        if delinearize {
            for (d, &n) in base_shape.iter().enumerate() {
                if n == Dim::DYNAMIC {
                    let k = rw.create_value(&arith::Constant { value: Attribute::integer(d as i128, Ty::INDEX), result: Ty::INDEX, ..Default::default() }, op);
                    basis.0.push(rw.create_value(&memref::DimOp { source: g.base, index: k, result: Ty::INDEX, ..Default::default() }, op));
                }
                basis.1.push(n);
            }
            let lin = affine::LinearizeIndexOp {
                multi_index: offsets.clone(),
                dynamic_basis: basis.0.clone(),
                static_basis: Attribute::dense_i64(&basis.1),
                linear_index: Ty::INDEX,
                ..Default::default()
            };
            linear = Some(rw.create_value(&lin, op));
        }
        let mut result = g.pass_thru;
        for i in 0..shape[0] {
            let pos = Attribute::dense_i64(&[i]);
            let result_ty = mlircontext::Ty::I1;
            let cond = rw.create_value(&vector::ExtractOp { source: g.mask, static_position: pos.clone(), result: result_ty, ..Default::default() }, op);
            let result_ty = Ty::INDEX;
            let index = rw.create_value(&vector::ExtractOp { source: index_vec, static_position: pos.clone(), result: result_ty, ..Default::default() }, op);
            if let Some(lin) = linear {
                let flat_idx = rw.create_value(&arith::AddI { lhs: lin, rhs: index, result: Ty::INDEX, ..Default::default() }, op);
                let de = affine::DelinearizeIndexOp {
                    linear_index: flat_idx,
                    dynamic_basis: basis.0.clone(),
                    static_basis: Attribute::dense_i64(&basis.1),
                    multi_index: vec![Ty::INDEX; base_shape.len()],
                    ..Default::default()
                };
                let d = rw.create(&de, op);
                offsets = rw.ssa().op(d).results().to_vec();
            } else if let Some(o) = offsets.last_mut() {
                *o = rw.create_value(&arith::AddI { lhs: last, rhs: index, result: Ty::INDEX, ..Default::default() }, op);
            }
            let res_ty = g.result.clone();
            let results_ty: Vec<Ty> = vec![res_ty];
            let i_op = rw.create(&scf::If { condition: cond, results: results_ty, ..Default::default() }, op);
            let regions = rw.ssa().op(i_op).regions().to_vec();
            let then_b = rw.add_block(regions[0]);
            let result_ty = rw.ssa().cfg().interners().legacy_ty(&one_ty);
            let ld = rw.create_at(&vector::LoadOp { base: g.base, indices: offsets.clone(), alignment: g.alignment.clone(), result: result_ty, ..Default::default() }, At::End(then_b));
            let ld = rw.ssa().op(ld).result(0);
            let result_ty = rw.ssa().cfg().interners().legacy_ty(&elem);
            let e = rw.create_at(&vector::ExtractOp { source: ld, static_position: Attribute::dense_i64(&[0]), result: result_ty, ..Default::default() }, At::End(then_b));
            let e = rw.ssa().op(e).result(0);
            let ins = rw.create_at(&vector::InsertOp { value_to_store: e, dest: result, static_position: pos, result: res_ty, ..Default::default() }, At::End(then_b));
            let ins = rw.ssa().op(ins).result(0);
            rw.create_at(&scf::YieldOp { results: vec![ins], ..Default::default() }, At::End(then_b));
            let else_b = rw.add_block(regions[1]);
            rw.create_at(&scf::YieldOp { results: vec![result], ..Default::default() }, At::End(else_b));
            result = rw.ssa().op(i_op).result(0);
        }
        rw.replace(op, &[result]);
        true
    }
}
