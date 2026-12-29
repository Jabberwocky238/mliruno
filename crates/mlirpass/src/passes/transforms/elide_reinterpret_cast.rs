//! `ElideReinterpretCast`：去掉只为增删单位维 / 取一段而做的 `memref.reinterpret_cast`（MLIR 的
//! `-memref-elide-reinterpret-cast`，`ElideReinterpretCast.cpp`）：
//!
//! - `memref.copy` 拷进 reinterpret_cast 的结果：源是恒等布局的静态形状、结果同秩且只有一维被收成 1（或结果全是单位维）
//!   时，改成对 reinterpret_cast 源的逐元素 `memref.load` / `memref.store`（非单位维各套一层 `scf.for`）；
//! - `memref.load` 读 reinterpret_cast 的结果：偏移为 0、只增删单位维而非单位维一一对应时，改读源。
//!
//! 同上游（一次 partial conversion）：按先序访问各 op，只改写一次，不折叠、不删死代码。

use crate::consts::CtxBuild;
use functable::MultiThreadExecutor;
use crate::consts::ConstQuery;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, Context, AttrTrait};
use mlirformat::{AffineMap, ApInt, Const, Shaped};
use mlirformat::dialects::{arith, memref, scf};
use mlircontext::{At, StaticSingleAssignment};

use crate::passes::Ofr;
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 去掉 reinterpret_cast
pub struct ElideReinterpretCast {
    behaviors: Behaviors,
}

impl ElideReinterpretCast {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Default for ElideReinterpretCast {
    fn default() -> Self {
        Self::new()
    }
}

impl Pass for ElideReinterpretCast {
    fn name(&self) -> &str {
        "memref-elide-reinterpret-cast"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<memref::CopyOp>() || ssa.op(o).is::<memref::LoadOp>()).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for o in ops {
            if !rw.ssa().op(o).exists() {
                continue;
            }
            if let Some(x) = rw.ssa().op(o).get::<memref::CopyOp>() {
                copy(&mut rw, o, &x);
            } else if let Some(x) = rw.ssa().op(o).get::<memref::LoadOp>() {
                load(&mut rw, o, &x);
            }
        }
        Ok(())
    }
}

fn identity_layout(ctx: &Context, ty: Ty) -> bool {
    Shaped::memref(ty, ctx).is_some_and(|m| m.layout(ctx).is_none_or(|l| AffineMap::of(l, ctx).is_some_and(|a| a.is_identity())))
}

/// 恒等布局的步长
fn identity_strides(shape: &[i64]) -> Vec<i64> {
    let mut s = vec![1i64; shape.len()];
    for i in (0..shape.len().saturating_sub(1)).rev() {
        s[i] = s[i + 1] * shape[i + 1];
    }
    s
}

fn index(rw: &mut Rewriter<'_, '_>, k: i64, at: At) -> ValueId {
    let ctx = rw.ctx();
    let value = Const::int(ApInt::new(64, i128::from(k)), Ty::INDEX).into_attr(ctx);
    let c = rw.create_at(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, at);
    rw.ssa().op(c).results()[0]
}

/// 结果的非单位维，与静态偏移拆到源各维上的下标（上游 `getResultNonUnitDimsAndOffsetsForRC`）
struct DimsAndOffsets {
    non_unit: Vec<usize>,
    /// 偏移是静态时，拆到源各维上的下标
    offsets: Option<Vec<i64>>,
}

fn dims_and_offsets(ssa: &StaticSingleAssignment<'_>, rc: &memref::ReinterpretCastOp) -> Option<DimsAndOffsets> {
    let ctx = ssa.ctx();
    let src_ty = ssa.value(rc.source).ty();
    let src = ctx.static_shape(src_ty)?;
    let res = ctx.static_shape(rc.result)?;
    if src.len() != res.len() || !identity_layout(ctx, src_ty) {
        return None;
    }
    let non_unit: Vec<usize> = (0..res.len()).filter(|&d| res[d] != 1).collect();
    let offs = Ofr::mixed_attr(ctx, rc.static_offsets, &rc.offsets);
    let [offset] = offs.as_slice() else { return None };
    let scalar = non_unit.is_empty();
    let dynamic = matches!(offset, Ofr::V(_));
    if !scalar {
        if dynamic {
            return None;
        }
        let strides = Ofr::mixed_attr(ctx, rc.static_strides, &rc.strides);
        let ids = identity_strides(&src);
        if strides.len() != ids.len() || !strides.iter().zip(&ids).all(|(s, &i)| matches!(s, Ofr::C(k) if *k == i)) {
            return None;
        }
        // 恰好一维被收成 1，其余不变
        let mut collapsed = 0;
        for (&s, &r) in src.iter().zip(&res) {
            if s == r {
                continue;
            }
            if s != 1 && r == 1 {
                collapsed += 1;
                continue;
            }
            return None;
        }
        if collapsed != 1 {
            return None;
        }
    }
    let Ofr::C(off) = *offset else {
        if src.iter().filter(|&&s| s != 1).count() != 1 {
            return None;
        }
        return Some(DimsAndOffsets { non_unit, offsets: None });
    };
    let mut idx = vec![0i64; src.len()];
    let mut rem = off;
    for (d, s) in identity_strides(&src).into_iter().enumerate() {
        idx[d] = rem / s;
        rem %= s;
    }
    Some(DimsAndOffsets { non_unit, offsets: Some(idx) })
}

/// `memref.copy` 进 reinterpret_cast → 逐元素 load / store（上游 `CopyToLoadAndStore`）
fn copy(rw: &mut Rewriter<'_, '_>, op: OpId, x: &memref::CopyOp) -> bool {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let Some(cp_shape) = ctx.static_shape(ssa.value(x.source).ty()) else { return false };
    let Some(rc) = ssa.value(x.target).defining::<memref::ReinterpretCastOp>() else { return false };
    let Some(rc_op) = ssa.value(x.target).defining_op() else { return false };
    let Some(d) = dims_and_offsets(ssa, &rc) else { return false };
    let dst = rc.source;
    let Some(dst_shape) = ctx.static_shape(ssa.value(dst).ty()) else { return false };
    let Some(res_shape) = ctx.static_shape(rc.result) else { return false };
    if let Some(offs) = &d.offsets
        && res_shape.iter().enumerate().any(|(i, &n)| offs[i] + n > dst_shape[i])
    {
        return false;
    }
    let at = At::Before(op);
    // 0 与 1 只建一次
    let mut cached: [Option<ValueId>; 2] = [None, None];
    let mut constant = |rw: &mut Rewriter<'_, '_>, k: i64| -> ValueId {
        if k == 0 || k == 1 {
            let slot = &mut cached[k as usize];
            return *slot.get_or_insert_with(|| index(rw, k, at));
        }
        index(rw, k, at)
    };
    let uppers: Vec<ValueId> = d.non_unit.iter().map(|&i| constant(rw, res_shape[i])).collect();
    let mut store_idx: Vec<ValueId> = if dst_shape.is_empty() { Vec::new() } else { vec![constant(rw, 0); dst_shape.len()] };
    if let Some(offs) = &d.offsets {
        for (i, &o) in offs.iter().enumerate() {
            if o != 0 {
                store_idx[i] = constant(rw, o);
            }
        }
    } else {
        let Some(pos) = (0..dst_shape.len()).find(|&i| dst_shape[i] != 1) else { return false };
        let Some(Ofr::V(v)) = Ofr::mixed_attr(ctx, rc.static_offsets, &rc.offsets).first().copied() else { return false };
        store_idx[pos] = v;
    }
    let mut load_idx: Vec<ValueId> = if cp_shape.is_empty() { Vec::new() } else { vec![constant(rw, 0); cp_shape.len()] };
    let mut here = at;
    if !d.non_unit.is_empty() {
        let lb = constant(rw, 0);
        let step = constant(rw, 1);
        let zero = constant(rw, 0);
        for (k, &dim) in d.non_unit.iter().enumerate() {
            let f = rw.create_at(&scf::For { lower_bound: lb, upper_bound: uppers[k], step, ..Default::default() }, here);
            let r = rw.ssa().op(f).regions()[0];
            let b = rw.add_block(r);
            let iv = rw.add_arg(b, mlircontext::Ty::INDEX);
            let y = rw.create_at(&scf::YieldOp::default(), At::End(b));
            here = At::Before(y);
            load_idx[dim] = iv;
            if store_idx[dim] == zero {
                store_idx[dim] = iv;
            } else {
                let a = rw.create_at(&arith::AddI { lhs: store_idx[dim], rhs: iv, result: Ty::INDEX, ..Default::default() }, here);
                store_idx[dim] = rw.ssa().op(a).results()[0];
            }
        }
    }
    let elem = ctx.elem(rw.ssa().value(x.source).ty());
    let result_ty = elem;
    let l = rw.create_at(&memref::LoadOp { memref: x.source, indices: load_idx, result: result_ty, ..Default::default() }, here);
    let val = rw.ssa().op(l).results()[0];
    rw.create_at(&memref::StoreOp { value: val, memref: dst, indices: store_idx, ..Default::default() }, here);
    let erase_rc = rw.ssa().value(x.target).uses().len() == 1;
    rw.erase(op);
    if erase_rc {
        rw.erase(rc_op);
    }
    true
}

/// 只增删单位维时源维与结果维的对应（上游 `getNonUnitDimMapping`）
fn non_unit_mapping(ssa: &StaticSingleAssignment<'_>, rc: &memref::ReinterpretCastOp) -> Option<Vec<(usize, usize)>> {
    let ctx = ssa.ctx();
    let offs = Ofr::mixed_attr(ctx, rc.static_offsets, &rc.offsets);
    if !matches!(offs.as_slice(), [Ofr::C(0)]) {
        return None;
    }
    let sizes = Ofr::mixed_attr(ctx, rc.static_sizes, &rc.sizes);
    let strides = Ofr::mixed_attr(ctx, rc.static_strides, &rc.strides);
    if sizes.iter().chain(&strides).any(|x| matches!(x, Ofr::V(_))) {
        return None;
    }
    let input = Shaped::dims_of(ssa.value(rc.source).ty(), ctx)?;
    let output = Shaped::dims_of(rc.result, ctx)?;
    let (mut i, mut o) = (0, 0);
    let mut out = Vec::new();
    while i < input.len() || o < output.len() {
        if i < input.len() && input[i] == 1 {
            i += 1;
            continue;
        }
        if o < output.len() && output[o] == 1 {
            o += 1;
            continue;
        }
        if i == input.len() || o == output.len() {
            return None;
        }
        if input[i] == i64::MIN || output[o] == i64::MIN || input[i] != output[o] {
            return None;
        }
        out.push((i, o));
        i += 1;
        o += 1;
    }
    Some(out)
}

/// `memref.load` 读 reinterpret_cast → 读源（上游 `RewriteLoadFromReinterpretCast`）
fn load(rw: &mut Rewriter<'_, '_>, op: OpId, x: &memref::LoadOp) -> bool {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let Some(rc) = ssa.value(x.memref).defining::<memref::ReinterpretCastOp>() else { return false };
    let Some(rc_op) = ssa.value(x.memref).defining_op() else { return false };
    let Some(mapping) = non_unit_mapping(ssa, &rc) else { return false };
    let rank = Shaped::dims_of(ssa.value(rc.source).ty(), ctx).map_or(0, |d| d.len());
    let zero = match x.indices.iter().copied().find(|&v| ssa.const_index(v) == Some(0)) {
        Some(z) => z,
        None => index(rw, 0, At::Before(op)),
    };
    let mut idx = vec![zero; rank];
    for (i, o) in mapping {
        idx[i] = x.indices[o];
    }
    let erase_rc = rw.ssa().value(x.memref).uses().len() == 1;
    let src = rc.source;
    let new = memref::LoadOp { memref: src, indices: idx, ..x.clone() };
    rw.replace_with(op, &new);
    if erase_rc {
        rw.erase(rc_op);
    }
    true
}
