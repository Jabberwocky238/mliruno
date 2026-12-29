//! `linalg.pack` / `linalg.unpack` 的规范化（MLIR `LinalgOps.cpp`）：
//!
//! - pack(unpack(x)) / unpack(pack(x))：分块方式相同、没有填充值时就是 `x`；
//! - pack 不需要填充时去掉 `padding_value`；源是 `linalg.fill` 时直接填 dest（`FoldFillWithPack`）；
//! - 源与 dest 两边一个静态一个动态的外层维：两边都补成静态（加 `tensor.cast`）（`inferStaticShape`）；
//! - 操作数是更静态的 `tensor.cast` 的结果：用 cast 的源（`FoldTensorCastPackOp` / `FoldTensorCastUnPackOp`）；
//! - 源是 splat 常量：结果也是 splat 常量（`fold`）；
//! - unpack 的 dest 由目标风格 op 给出：换成那个 op 的 init；唯一的使用是去尾的 `tensor.extract_slice`：先切 dest。

use alloc::vec;
use alloc::vec::Vec;

use mlirformat::ConstQuery;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::Const;
use mlirformat::dialects::linalg::{self, NamedStructured};
use mlirformat::dialects::{arith, tensor};

use crate::behaviors::region_branch::Bound;
use super::bounds::{DYNAMIC, bound_int, mixed, preserves_static_information, split, tensor_like, tensor_shape};
use super::linalg::dps_init;
use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(PackCanonicalize).add(FoldFillWithPack).add(FoldTensorCastPack).add(PackSplat);
    t.add(UnPackCanonicalize).add(FoldTensorCastUnPack).add(UnPackSplat);
}

fn dense(a: Option<Attr>) -> Vec<i64> {
    a.and_then(Attribute::ints).unwrap_or_default()
}

fn is_identity(p: &[i64]) -> bool {
    p.iter().enumerate().all(|(i, &x)| x == i as i64)
}

/// `inv[perm[i]] = i`
fn invert(p: &[i64]) -> Vec<i64> {
    let mut inv = vec![0i64; p.len()];
    for (i, &x) in p.iter().enumerate() {
        if let Some(s) = inv.get_mut(x as usize) {
            *s = i as i64;
        }
    }
    inv
}

fn ty(rw: &Rewriter<'_, '_>, v: ValueId) -> Ty {
    rw.ssa().value(v).ty().clone().into_static()
}

fn is_tensor(t: Ty) -> bool {
    matches!(t, TypeData::Shaped(s) if s.kind == mlircontext::ShapedKind::Tensor)
}

/// 两个分块大小相同（同一个值或同一个常量）
fn same_tile(rw: &Rewriter<'_, '_>, a: Bound, b: Bound) -> bool {
    match (a, b) {
        (Bound::Value(x), Bound::Value(y)) if x == y => true,
        _ => matches!((bound_int(rw, a), bound_int(rw, b)), (Some(x), Some(y)) if x == y),
    }
}

/// pack 与 unpack 的分块位置与外层排列相同（上游 `hasSameInnerOuterAttribute`、`haveSameTiles`）
#[allow(clippy::too_many_arguments)]
fn same_tiling(rw: &Rewriter<'_, '_>, pos_a: Attr, perm_a: Option<Attr>, tiles_a: Vec<Bound>, pos_b: Attr, perm_b: Option<Attr>, tiles_b: Vec<Bound>) -> bool {
    if dense(Some(pos_a)) != dense(Some(pos_b)) {
        return false;
    }
    let (pa, pb) = (dense(perm_a), dense(perm_b));
    if pa != pb && !(is_identity(&pa) && is_identity(&pb)) {
        return false;
    }
    tiles_a.len() == tiles_b.len() && tiles_a.into_iter().zip(tiles_b).all(|(a, b)| same_tile(rw, a, b))
}

fn is_static(t: Ty) -> bool {
    tensor_shape(t).is_some_and(|s| s.iter().all(|&d| d != DYNAMIC))
}

/// 更静态的 `tensor.cast` 的源（上游 `canFoldIntoConsumerOp`）
fn cast_source(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<ValueId> {
    let c = rw.ssa().value(v).defining::<tensor::CastOp>()?;
    preserves_static_information(rw.ssa().cfg().interners().legacy_type(c.dest), rw.ssa().value(c.source).ty()).then_some(c.source)
}

/// 换成新类型后的分块大小：新打包类型尾部静态的维直接用（上游 `getNewMixedTileSizes`）
fn new_tiles(packed: Ty, tiles: &[Bound]) -> Option<Vec<Bound>> {
    let shape = tensor_shape(packed)?;
    let tail = &shape[shape.len().checked_sub(tiles.len())?..];
    Some(tail.iter().zip(tiles).map(|(&d, &t)| if d == DYNAMIC { t } else { Bound::Index(d) }).collect())
}

/// 用新的 source / dest 补静态形状（上游 `inferStaticShape`）：`outer_to_src` 由外层（dest 一侧的非分块维）映到源侧；
/// 返回新的（源形状, 另一侧形状），没变化时为 `None`
fn infer_static(src: &[i64], dst: &[i64], rank: usize, inner: &[i64], perm: &[i64], src_from_dst: bool) -> Option<(Vec<i64>, Vec<i64>)> {
    let (mut s, mut d) = (src.to_vec(), dst.to_vec());
    let inv = if perm.is_empty() { Vec::new() } else { invert(perm) };
    let mut changed = false;
    for i in 0..rank as i64 {
        if inner.contains(&i) {
            continue;
        }
        let (mut sp, mut dp) = (i as usize, i as usize);
        if !inv.is_empty() {
            if src_from_dst {
                sp = inv[dp] as usize;
            } else {
                dp = inv[sp] as usize;
            }
        }
        let (Some(&a), Some(&b)) = (s.get(sp), d.get(dp)) else { return None };
        if (a == DYNAMIC) == (b == DYNAMIC) {
            continue;
        }
        let size = if a == DYNAMIC { b } else { a };
        s[sp] = size;
        d[dp] = size;
        changed = true;
    }
    changed.then_some((s, d))
}

/// `v` 换成形状 `shape` 的类型（不同时加 `tensor.cast`）
fn cast_to_shape(rw: &mut Rewriter<'_, '_>, v: ValueId, shape: &[i64], before: OpId) -> Option<ValueId> {
    let t = ty(rw, v);
    if tensor_shape(&t)? == shape {
        return Some(v);
    }
    let nt = tensor_like(&t, shape, true)?;
    Some(rw.create_value(&tensor::CastOp { source: v, dest: rw.ssa().cfg().interners().legacy_ty(&nt), ..Default::default() }, before))
}

// ---------------------------------------------------------------- pack

/// pack 不需要填充：分块全静态，动态的源维分块为 1，各静态维整除（上游 `paddingIsNotNeeded`）
fn padding_not_needed(rw: &Rewriter<'_, '_>, r: &linalg::PackOp) -> bool {
    let Some(src) = tensor_shape(&ty(rw, r.source)) else { return false };
    let tiles = dense(Some(&r.static_inner_tiles));
    if tiles.contains(&DYNAMIC) {
        return false;
    }
    let pos = dense(Some(&r.inner_dims_pos));
    for (&p, &t) in pos.iter().zip(&tiles) {
        let Some(&s) = src.get(p as usize) else { return false };
        if s == DYNAMIC && t != 1 {
            return false;
        }
        if s != DYNAMIC && (t == 0 || s % t != 0) {
            return false;
        }
    }
    true
}

/// `PackOp::canonicalize`
struct PackCanonicalize;

impl<'a> Rule<'a> for PackCanonicalize {
    type Root = linalg::PackOp;

    fn rewrite(&self, r: &linalg::PackOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let dest_ty = ty(rw, r.dest);
        if !is_tensor(&dest_ty) {
            return false;
        }
        if let Some(u) = rw.ssa().value(r.source).defining::<linalg::UnPackOp>() {
            let same = ty(rw, u.source) == dest_ty
                && r.padding_value.is_empty()
                && same_tiling(
                    rw,
                    &r.inner_dims_pos,
                    r.outer_dims_perm.as_ref(),
                    mixed(&r.static_inner_tiles, &r.inner_tiles),
                    &u.inner_dims_pos,
                    u.outer_dims_perm.as_ref(),
                    mixed(&u.static_inner_tiles, &u.inner_tiles),
                );
            if same {
                rw.replace(op, &[u.source]);
                return true;
            }
        }
        if !r.padding_value.is_empty() && padding_not_needed(rw, r) {
            rw.set_operand_group(op, 2, &[]);
            return true;
        }
        let (Some(src), Some(dst)) = (tensor_shape(&ty(rw, r.source)), tensor_shape(&dest_ty)) else { return false };
        let inner = dense(Some(&r.inner_dims_pos));
        let perm = dense(r.outer_dims_perm.as_ref());
        let Some((ns, nd)) = infer_static(&src, &dst, src.len(), &inner, &perm, false) else { return false };
        let Some(source) = cast_to_shape(rw, r.source, &ns, op) else { return false };
        let Some(dest) = cast_to_shape(rw, r.dest, &nd, op) else { return false };
        let new_ty = ty(rw, dest);
        let result_ty: Vec<Ty> = (&vec![new_ty.clone()]).iter().map(|t| rw.ssa().cfg().interners().legacy_ty(t)).collect();
        let v = rw.create_value(&linalg::PackOp { source, dest, result: result_ty, ..r.clone() }, op);
        let dest_ty = rw.ssa().cfg().interners().legacy_ty(&dest_ty);
        let v = if new_ty == *rw.ssa().cfg().interners().legacy_type(dest_ty) { v } else { rw.create_value(&tensor::CastOp { source: v, dest: dest_ty, ..Default::default() }, op) };
        rw.replace(op, &[v]);
        true
    }
}

struct FoldFillWithPack;

impl<'a> Rule<'a> for FoldFillWithPack {
    type Root = linalg::PackOp;

    fn rewrite(&self, r: &linalg::PackOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(f) = rw.ssa().value(r.source).defining::<linalg::Fill>() else { return false };
        let Some(&value) = f.parts(rw.ssa()).inputs.first() else { return false };
        if let Some(&pad) = r.padding_value.first() {
            let fold = rw.behaviors().fold();
            let same = pad == value
                || matches!((fold.constant_attr(rw.ctx(), rw.ssa(), pad), fold.constant_attr(rw.ctx(), rw.ssa(), value)), (Some(a), Some(b)) if a == b);
            if !same {
                return false;
            }
        }
        if rw.ssa().value(r.dest).uses().len() != 1 {
            return false;
        }
        let t = ty(rw, r.dest);
        rw.replace_with(op, &linalg::Fill { inputs: vec![value], outputs: vec![r.dest], result_tensors: vec![rw.ssa().cfg().interners().legacy_ty(&t)], ..Default::default() })
    }
}

struct FoldTensorCastPack;

impl<'a> Rule<'a> for FoldTensorCastPack {
    type Root = linalg::PackOp;

    fn rewrite(&self, r: &linalg::PackOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let old_ty = ty(rw, r.dest);
        if !is_tensor(&old_ty) {
            return false;
        }
        let (s, d) = (cast_source(rw, r.source), cast_source(rw, r.dest));
        if s.is_none() && d.is_none() {
            return false;
        }
        let (source, dest) = (s.unwrap_or(r.source), d.unwrap_or(r.dest));
        let new_ty = ty(rw, dest);
        let Some(tiles) = new_tiles(&new_ty, &mixed(&r.static_inner_tiles, &r.inner_tiles)) else { return false };
        if tiles.iter().any(|t| matches!(t, Bound::Index(0))) {
            return false;
        }
        let (inner_tiles, static_inner_tiles) = split(&tiles);
        let result_ty: Vec<Ty> = (&vec![new_ty.clone()]).iter().map(|t| rw.ssa().cfg().interners().legacy_ty(t)).collect();
        let v = rw.create_value(&linalg::PackOp { source, dest, inner_tiles, static_inner_tiles, result: result_ty, ..r.clone() }, op);
        let dest_ty = rw.ssa().cfg().interners().legacy_ty(&old_ty);
        let v = if new_ty == old_ty { v } else { rw.create_value(&tensor::CastOp { source: v, dest: dest_ty, ..Default::default() }, op) };
        rw.replace(op, &[v]);
        true
    }
}

/// splat 常量打包（填充值也是那个常量或没有）：结果的 splat 常量
struct PackSplat;

impl<'a> Rule<'a> for PackSplat {
    type Root = linalg::PackOp;

    fn rewrite(&self, r: &linalg::PackOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let t = ty(rw, r.dest);
        if !is_tensor(&t) || !is_static(&t) {
            return false;
        }
        let Some(s) = rw.ssa().const_splat(r.source) else { return false };
        if let Some(&pad) = r.padding_value.first() {
            let c = rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), pad);
            if c.and_then(|k| k.values.first().copied()) != Some(s) {
                return false;
            }
        }
        rw.replace_with(op, &arith::Constant { value: Attribute::from(Const::splat(s, t.clone())), result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() })
    }
}

// ---------------------------------------------------------------- unpack

/// unpack 的结果只被零偏移、步长 1、只切掉填充的 `tensor.extract_slice` 用（上游 `canFoldSliceOp`）
fn can_fold_slice(rw: &Rewriter<'_, '_>, r: &linalg::UnPackOp, s: &tensor::ExtractSliceOp) -> bool {
    let (Some(after), Some(dest), Some(src)) = (tensor_shape(rw.ssa().cfg().interners().legacy_type(s.result)), tensor_shape(&ty(rw, r.dest)), tensor_shape(&ty(rw, r.source))) else {
        return false;
    };
    if after.len() != dest.len() {
        return false;
    }
    let zero = mixed(&s.static_offsets, &s.offsets).into_iter().all(|b| bound_int(rw, b) == Some(0));
    let one = mixed(&s.static_strides, &s.strides).into_iter().all(|b| bound_int(rw, b) == Some(1));
    if !zero || !one {
        return false;
    }
    // 去掉外层排列后的外层形状
    let mut outer = src[..dest.len()].to_vec();
    let perm = dense(r.outer_dims_perm.as_ref());
    if !perm.is_empty() {
        let inv = invert(&perm);
        outer = inv.iter().map(|&i| outer[i as usize]).collect();
    }
    let mut tiled = vec![false; outer.len()];
    for (&p, &t) in dense(Some(&r.inner_dims_pos)).iter().zip(&dense(Some(&r.static_inner_tiles))) {
        let p = p as usize;
        tiled[p] = true;
        if after[p] == DYNAMIC || outer[p] == DYNAMIC || t == DYNAMIC {
            return false;
        }
        if outer[p] * t - after[p] >= t {
            return false;
        }
    }
    (0..outer.len()).all(|p| tiled[p] || (outer[p] != DYNAMIC && outer[p] == after[p]))
}

/// `UnPackOp::canonicalize`
struct UnPackCanonicalize;

impl<'a> Rule<'a> for UnPackCanonicalize {
    type Root = linalg::UnPackOp;

    fn rewrite(&self, r: &linalg::UnPackOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let dest_ty = ty(rw, r.dest);
        if !is_tensor(&dest_ty) {
            return false;
        }
        if let Some(p) = rw.ssa().value(r.source).defining::<linalg::PackOp>() {
            let same = ty(rw, p.source) == dest_ty
                && p.padding_value.is_empty()
                && same_tiling(
                    rw,
                    &p.inner_dims_pos,
                    p.outer_dims_perm.as_ref(),
                    mixed(&p.static_inner_tiles, &p.inner_tiles),
                    &r.inner_dims_pos,
                    r.outer_dims_perm.as_ref(),
                    mixed(&r.static_inner_tiles, &r.inner_tiles),
                );
            if !same {
                return false;
            }
            rw.replace(op, &[p.source]);
            return true;
        }
        if let Some(init) = dps_init(rw, r.dest) {
            return rw.update(op, &linalg::UnPackOp { dest: init, ..r.clone() });
        }
        let result = rw.ssa().op(op).result(0);
        if let [u] = rw.ssa().value(result).uses() {
            let user = u.op;
            if let Some(s) = rw.ssa().op(user).get::<tensor::ExtractSliceOp>()
                && can_fold_slice(rw, r, &s)
            {
                let new_dest = rw.create_value(&tensor::ExtractSliceOp { source: r.dest, ..s.clone() }, op);
                let result_ty: Vec<Ty> = (&vec![rw.ssa().cfg().interners().legacy_type(s.result).clone()]).iter().map(|t| rw.ssa().cfg().interners().legacy_ty(t)).collect();
                let v = rw.create_value(&linalg::UnPackOp { dest: new_dest, result: result_ty, ..r.clone() }, op);
                rw.replace(user, &[v]);
                rw.erase(op);
                return true;
            }
        }
        let (Some(src), Some(dst)) = (tensor_shape(&ty(rw, r.source)), tensor_shape(&dest_ty)) else { return false };
        let inner = dense(Some(&r.inner_dims_pos));
        let perm = dense(r.outer_dims_perm.as_ref());
        let Some((ns, nd)) = infer_static(&src, &dst, dst.len(), &inner, &perm, true) else { return false };
        let Some(source) = cast_to_shape(rw, r.source, &ns, op) else { return false };
        let Some(dest) = cast_to_shape(rw, r.dest, &nd, op) else { return false };
        let new_ty = ty(rw, dest);
        let result_ty: Vec<Ty> = (&vec![new_ty]).iter().map(|t| rw.ssa().cfg().interners().legacy_ty(t)).collect();
        let v = rw.create_value(&linalg::UnPackOp { source, dest, result: result_ty, ..r.clone() }, op);
        rw.replace_with(op, &tensor::CastOp { source: v, dest: rw.ssa().cfg().interners().legacy_ty(&dest_ty), ..Default::default() })
    }
}

struct FoldTensorCastUnPack;

impl<'a> Rule<'a> for FoldTensorCastUnPack {
    type Root = linalg::UnPackOp;

    fn rewrite(&self, r: &linalg::UnPackOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let old_ty = ty(rw, r.dest);
        if !is_tensor(&old_ty) {
            return false;
        }
        let (s, d) = (cast_source(rw, r.source), cast_source(rw, r.dest));
        if s.is_none() && d.is_none() {
            return false;
        }
        let (source, dest) = (s.unwrap_or(r.source), d.unwrap_or(r.dest));
        let Some(tiles) = new_tiles(&ty(rw, source), &mixed(&r.static_inner_tiles, &r.inner_tiles)) else { return false };
        let (inner_tiles, static_inner_tiles) = split(&tiles);
        let new_ty = ty(rw, dest);
        let result_ty: Vec<Ty> = (&vec![new_ty.clone()]).iter().map(|t| rw.ssa().cfg().interners().legacy_ty(t)).collect();
        let v = rw.create_value(&linalg::UnPackOp { source, dest, inner_tiles, static_inner_tiles, result: result_ty, ..r.clone() }, op);
        let dest_ty = rw.ssa().cfg().interners().legacy_ty(&old_ty);
        let v = if new_ty == old_ty { v } else { rw.create_value(&tensor::CastOp { source: v, dest: dest_ty, ..Default::default() }, op) };
        rw.replace(op, &[v]);
        true
    }
}

struct UnPackSplat;

impl<'a> Rule<'a> for UnPackSplat {
    type Root = linalg::UnPackOp;

    fn rewrite(&self, r: &linalg::UnPackOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let t = ty(rw, r.dest);
        if !is_tensor(&t) || !is_static(&t) {
            return false;
        }
        let Some(s) = rw.ssa().const_splat(r.source) else { return false };
        rw.replace_with(op, &arith::Constant { value: Attribute::from(Const::splat(s, t.clone())), result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() })
    }
}
