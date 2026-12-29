//! 子组坐标（MLIR `DistributeLayoutAttr::computeDistributedCoords`）：子组号按 `sg_layout`、`order` 拆成各维下标，
//! 乘 `sg_data` 得到分布单元里的偏移，再加上各分布单元的起点、对整形状取模。
//!
//! 上游用 `createOrFold` 建这些 index 运算：能折的当场折掉（`x + 0`、`x * 1`、`x % 1`、两个常量等），折成常量的
//! 在原地新建一个常量；这里照做，保证输出的 op 序列与上游一致。

use crate::analysis::{tile_offsets, LayoutOps};
use mlirformat::ApInt;
use crate::consts::ConstQuery;
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::{arith, gpu, index, scf};

use crate::passes::dialects::xegpu::common::{Ofr, index};
use mlirformat::dialects::xegpu::DistributeLayout as Layout;
use crate::Rewriter;

/// 常量值转成静态的（MLIR `getAsOpFoldResult`）
pub(super) fn as_ofr(rw: &Rewriter<'_, '_>, v: ValueId) -> Ofr {
    rw.ssa().const_int(v).and_then(ApInt::as_i64).map_or(Ofr::V(v), Ofr::C)
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Bin {
    Add,
    Sub,
    Mul,
    RemU,
    DivU,
}

fn eval(k: Bin, a: i64, b: i64) -> Option<i64> {
    Some(match k {
        Bin::Add => a.wrapping_add(b),
        Bin::Sub => a.wrapping_sub(b),
        Bin::Mul => a.wrapping_mul(b),
        Bin::RemU => (a as u64).checked_rem(b as u64)? as i64,
        Bin::DivU => (a as u64).checked_div(b as u64)? as i64,
    })
}

/// 一次折叠（MLIR 各 op 的 `fold`）：`Some(Ok(v))` 折成已有值，`Some(Err(k))` 折成常量
fn fold_once(rw: &Rewriter<'_, '_>, k: Bin, a: ValueId, b: ValueId) -> Option<Result<ValueId, i64>> {
    let (ca, cb) = (rw.ssa().const_int(a).and_then(ApInt::as_i64), rw.ssa().const_int(b).and_then(ApInt::as_i64));
    match k {
        Bin::Add if cb == Some(0) => return Some(Ok(a)),
        Bin::Sub if a == b => return Some(Err(0)),
        Bin::Sub if cb == Some(0) => return Some(Ok(a)),
        Bin::Mul if cb == Some(0) => return Some(Ok(b)),
        Bin::Mul if cb == Some(1) => return Some(Ok(a)),
        Bin::RemU if cb == Some(1) => return Some(Err(0)),
        Bin::DivU if cb == Some(1) => return Some(Ok(a)),
        _ => {}
    }
    Some(Err(eval(k, ca?, cb?)?))
}

/// 建一个 index 二元运算，能折就折（MLIR `createOrFold`；可交换的先把常量换到右边再折）
pub(super) fn fold_bin(rw: &mut Rewriter<'_, '_>, k: Bin, a: ValueId, b: ValueId, before: OpId) -> ValueId {
    let (mut a, mut b) = (a, b);
    let mut r = fold_once(rw, k, a, b);
    if r.is_none() && matches!(k, Bin::Add | Bin::Mul) && rw.ssa().const_int(a).and_then(ApInt::as_i64).is_some() && rw.ssa().const_int(b).and_then(ApInt::as_i64).is_none() {
        core::mem::swap(&mut a, &mut b);
        r = fold_once(rw, k, a, b);
    }
    match r {
        Some(Ok(v)) => v,
        Some(Err(c)) => index(rw, c, before),
        None => bin(rw, k, a, b, before),
    }
}

/// 不折叠直接建
pub(super) fn bin(rw: &mut Rewriter<'_, '_>, k: Bin, lhs: ValueId, rhs: ValueId, before: OpId) -> ValueId {
    let result = Ty::INDEX;
    match k {
        Bin::Add => rw.create_value(&arith::AddI { lhs, rhs, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, before),
        Bin::Sub => rw.create_value(&arith::SubI { lhs, rhs, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, before),
        Bin::Mul => rw.create_value(&arith::MulI { lhs, rhs, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, before),
        Bin::RemU => rw.create_value(&arith::RemUI { lhs, rhs, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, before),
        Bin::DivU => rw.create_value(&arith::DivUI { lhs, rhs, result: rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, before),
    }
}

/// 静态或动态的值（静态的新建常量，MLIR `getValueOrCreateConstantIndexOp`）
pub(super) fn value(rw: &mut Rewriter<'_, '_>, x: Ofr, before: OpId) -> ValueId {
    match x {
        Ofr::C(k) => index(rw, k, before),
        Ofr::V(v) => v,
    }
}

/// 逐对相加，短的一组右对齐（MLIR `addWithRightAligned`）
pub(super) fn add_right_aligned(rw: &mut Rewriter<'_, '_>, lhs: &[Ofr], rhs: &[Ofr], before: OpId) -> Vec<Ofr> {
    let (a, b) = if lhs.len() >= rhs.len() { (lhs, rhs) } else { (rhs, lhs) };
    let lead = a.len() - b.len();
    let mut out: Vec<Ofr> = a[..lead].to_vec();
    for (&l, &r) in a[lead..].iter().zip(b) {
        let (l, r) = (value(rw, l, before), value(rw, r, before));
        let s = fold_bin(rw, Bin::Add, l, r, before);
        out.push(Ofr::V(s));
    }
    out
}

/// `gpu.subgroup_id`；外层带 `sg_id_range` 的 `scf.if` 起点不为 0 时减去起点。子组数与范围对不上时为 `None`
pub(super) fn sg_id(rw: &mut Rewriter<'_, '_>, op: OpId, layout: Option<&Layout>, before: OpId) -> Option<ValueId> {
    let result_ty = Ty::INDEX;
    let id = rw.create_value(&gpu::SubgroupIdOp { result: result_ty, ..Default::default() }, before);
    let Some((start, end)) = range_of(rw, op) else { return Some(id) };
    if let Some(l) = layout
        && l.num_subgroups() != end - start
    {
        return None;
    }
    if start > 0 {
        let s = index(rw, start, before);
        return Some(rw.create_value(&index::SubOp { lhs: id, rhs: s, result: Ty::INDEX, ..Default::default() }, before));
    }
    Some(id)
}

/// 外层 `scf.if` 的 `sg_id_range = #xegpu.range<[起, 止]>`
fn range_of(rw: &Rewriter<'_, '_>, op: OpId) -> Option<(i64, i64)> {
    let ssa = rw.ssa();
    ssa.op(op).ancestors().filter(|&p| ssa.op(p).is::<scf::If>()).find_map(|p| {
        let a = ssa.op(p).data().attr(ssa.cfg().interners(), "sg_id_range")?.clone();
        let AttrData::Extended { ext, .. } = a else { return None };
        let body = ext.body.as_deref()?;
        let inner = body.trim().strip_prefix("<[")?.strip_suffix("]>")?;
        let mut it = inner.split(',').map(|x| x.split(':').next().unwrap_or("").trim().parse::<i64>().ok());
        Some((it.next()??, it.next()??))
    })
}

/// 子组号拆成各维下标（MLIR `delinearizeId`：按 `order` 从最快的维起取余、整除）；切片布局去掉切片维
fn delinearize(rw: &mut Rewriter<'_, '_>, layout: &Layout, id: ValueId, before: OpId) -> Option<Vec<ValueId>> {
    let (root, dims) = layout.flatten();
    let sizes = root.sg_layout();
    let order = root.root_order();
    if order.len() != sizes.len() || sizes.is_empty() {
        return None;
    }
    let mut ids = alloc::vec![id; sizes.len()];
    let mut rem = id;
    for (i, &d) in order.iter().enumerate() {
        let d = usize::try_from(d).ok()?;
        let n = index(rw, *sizes.get(d)?, before);
        ids[d] = fold_bin(rw, Bin::RemU, rem, n, before);
        if i + 1 < order.len() {
            rem = fold_bin(rw, Bin::DivU, rem, n, before);
        }
    }
    Some(ids.into_iter().enumerate().filter(|(i, _)| !dims.contains(&(*i as i64))).map(|(_, v)| v).collect())
}

/// 子组 `id` 在形状 `shape` 上拿到的各块起点（MLIR `computeDistributedCoords` + `genCoordinates`）
pub(super) fn coords(rw: &mut Rewriter<'_, '_>, layout: &Layout, id: ValueId, shape: &[i64], before: OpId) -> Option<Vec<Vec<ValueId>>> {
    let (sizes, sub) = (layout.sg_layout(), layout.sg_data());
    if sub.is_empty() || sizes.len() != shape.len() || sub.len() != shape.len() {
        return None;
    }
    let ids = delinearize(rw, layout, id, before)?;
    let unit: Vec<i64> = shape.iter().enumerate().map(|(i, &s)| s.min(sizes[i] * sub[i])).collect();
    let mut local = Vec::new();
    for (i, &v) in ids.iter().enumerate() {
        let c = index(rw, sub[i], before);
        local.push(fold_bin(rw, Bin::Mul, v, c, before));
    }
    let mut out = Vec::new();
    for offs in tile_offsets(shape, &unit) {
        let base: Vec<ValueId> = offs.iter().map(|&d| index(rw, d, before)).collect();
        let adds: Vec<ValueId> = base.iter().zip(&local).map(|(&b, &l)| fold_bin(rw, Bin::Add, b, l, before)).collect();
        let mut mods = Vec::new();
        for (&a, &s) in adds.iter().zip(shape) {
            let c = index(rw, s, before);
            mods.push(fold_bin(rw, Bin::RemU, a, c, before));
        }
        out.push(mods);
    }
    Some(out)
}
