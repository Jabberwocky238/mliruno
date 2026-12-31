//! shard 方言的规范化规则（MLIR `ShardOps.cpp` 的 `getCanonicalizationPatterns`）。
//!
//! - 集合通信 op（`all_gather` / `all_reduce` / `all_slice` / `all_to_all` / `broadcast` / `gather` / `recv` /
//!   `reduce` / `reduce_scatter` / `scatter` / `send`）：`grid_axes` 为空、结果类型同输入时就是输入
//!   （`EmptyGridAxesCanonicalizationPattern`）；
//! - `shard.sharding`：常量的动态 halo / 分片偏移换成静态的；全零的 halo、等距的偏移去掉（`NormalizeSharding`）；
//! - `shard.shard`：同一个值在前面已有一个 `shard.shard`：分片相同就用前面那个的结果，否则改以前面那个的结果为源
//!   （`FoldDuplicateShardOp`）。

use mlirformat::{Const, Printer};
use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, OpId, Ty, ValueId, Context};
use mlirformat::dialects::shard;

use crate::behaviors::Ofr;
use super::bounds::{fold_constants};
use super::{RuleRewriter, Rule, RuleTable, op_rule};

pub(super) fn register(t: &mut RuleTable) {
    t.add(op_rule(|r: &shard::AllGatherOp, op, rw| empty_grid_axes(rw, op, r.grid_axes, r.input, r.result)));
    t.add(op_rule(|r: &shard::AllReduceOp, op, rw| empty_grid_axes(rw, op, r.grid_axes, r.input, r.result)));
    t.add(op_rule(|r: &shard::AllSliceOp, op, rw| empty_grid_axes(rw, op, r.grid_axes, r.input, r.result)));
    t.add(op_rule(|r: &shard::AllToAllOp, op, rw| empty_grid_axes(rw, op, r.grid_axes, r.input, r.result)));
    t.add(op_rule(|r: &shard::BroadcastOp, op, rw| empty_grid_axes(rw, op, r.grid_axes, r.input, r.result)));
    t.add(op_rule(|r: &shard::GatherOp, op, rw| empty_grid_axes(rw, op, r.grid_axes, r.input, r.result)));
    t.add(op_rule(|r: &shard::RecvOp, op, rw| empty_grid_axes(rw, op, r.grid_axes, r.input, r.result)));
    t.add(op_rule(|r: &shard::ReduceOp, op, rw| empty_grid_axes(rw, op, r.grid_axes, r.input, r.result)));
    t.add(op_rule(|r: &shard::ReduceScatterOp, op, rw| empty_grid_axes(rw, op, r.grid_axes, r.input, r.result)));
    t.add(op_rule(|r: &shard::ScatterOp, op, rw| empty_grid_axes(rw, op, r.grid_axes, r.input, r.result)));
    t.add(op_rule(|r: &shard::SendOp, op, rw| empty_grid_axes(rw, op, r.grid_axes, r.input, r.result)));
    t.add(NormalizeSharding).add(FoldDuplicateShard);
}

/// `grid_axes` 为空（没写或空数组）且结果类型同输入：结果换成输入，删掉 `op`
fn empty_grid_axes(rw: &mut RuleRewriter<'_, '_>, op: OpId, axes: Option<Attr>, input: ValueId, result: Ty) -> bool {
    let ctx = rw.ctx();
    if axes.and_then(|a| Const::ints_of(ctx, a)).is_some_and(|v| !v.is_empty()) {
        return false;
    }
    if rw.ssa().value(input).ty() != result {
        return false;
    }
    rw.replace(op, &[input]);
    true
}

/// `shard.sharding` 的规整
struct NormalizeSharding;

impl<'a> Rule<'a> for NormalizeSharding {
    type Root = shard::ShardingOp;

    fn rewrite(&self, r: &shard::ShardingOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let empty = ctx.dense_i64(&[]);
        let mut halos = Ofr::mixed_attr(ctx, *r.static_halo_sizes.as_ref().unwrap_or(&empty), &r.dynamic_halo_sizes);
        let mut offs = Ofr::mixed_attr(ctx, *r.static_sharded_dims_offsets.as_ref().unwrap_or(&empty), &r.dynamic_sharded_dims_offsets);
        // 常量的动态值换成静态的（MLIR `foldDynamicIndexList(.., onlyNonNegative = true)`）
        let mut modified = fold_constants(rw, &mut halos, true, false);
        modified |= fold_constants(rw, &mut offs, true, false);
        let all_static = |bs: &[Ofr]| bs.iter().all(|b| matches!(b, Ofr::C(_)));
        let ints = |bs: &[Ofr]| -> Vec<i64> {
            bs.iter()
                .map(|b| match b {
                    Ofr::C(k) => *k,
                    Ofr::V(_) => 0,
                })
                .collect()
        };
        // 全是 0 的静态 halo 去掉
        if !halos.is_empty() && all_static(&halos) && ints(&halos).iter().all(|&k| k == 0) {
            halos.clear();
            modified = true;
        }
        // 静态的分片偏移相邻差都相同（多于两项）：等距，去掉
        if offs.len() >= 2 && all_static(&offs) {
            let v = ints(&offs);
            let diff = v[1] - v[0];
            if v.len() > 2 && v.windows(2).all(|w| w[1] - w[0] == diff) {
                offs.clear();
                modified = true;
            }
        }
        if !modified {
            return false;
        }
        let (dh, sh) = Ofr::split(ctx, &halos);
        let (doffs, soffs) = Ofr::split(ctx, &offs);
        let new = shard::ShardingOp {
            static_halo_sizes: Some(sh),
            dynamic_halo_sizes: dh,
            static_sharded_dims_offsets: Some(soffs),
            dynamic_sharded_dims_offsets: doffs,
            ..r.clone()
        };
        rw.update(op, &new)
    }
}

/// 同一个值的重复 `shard.shard`
struct FoldDuplicateShard;

impl<'a> Rule<'a> for FoldDuplicateShard {
    type Root = shard::ShardOp;

    fn rewrite(&self, r: &shard::ShardOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let src = ssa.value(r.src);
        if src.uses().len() <= 1 || src.defining::<shard::ShardOp>().is_some() {
            return false;
        }
        for u in src.uses() {
            if u.op == op {
                continue;
            }
            // 别的使用者都须是本块里在前面的 `shard.shard`
            let Some(other) = ssa.op(u.op).get::<shard::ShardOp>() else { return false };
            if ssa.op(u.op).parent_block() != ssa.op(op).parent_block() || !ssa.op(u.op).is_before(op) {
                return false;
            }
            let other_res = ssa.op(u.op).results()[0];
            if same_sharding(rw, other.sharding, r.sharding) {
                rw.replace(op, &[other_res]);
            } else {
                rw.set_operand(op, 0, other_res);
            }
            return true;
        }
        false
    }
}

/// 两个分片值是否相同（MLIR `Sharding::operator==`：同一个值，或两个 `shard.sharding` 的网格、切分轴、
/// halo、偏移都相同；切分轴末尾的空组不计）
fn same_sharding(rw: &RuleRewriter<'_, '_>, a: ValueId, b: ValueId) -> bool {
    let ctx = rw.ctx();
    if a == b {
        return true;
    }
    let ssa = rw.ssa();
    let (Some(x), Some(y)) = (ssa.value(a).defining::<shard::ShardingOp>(), ssa.value(b).defining::<shard::ShardingOp>()) else { return false };
    let norm = |s: &Option<Attr>| s.as_ref().and_then(|a| Const::ints_of(ctx, *a)).unwrap_or_default();
    x.grid == y.grid
        && split_axes(ctx, x.split_axes) == split_axes(ctx, y.split_axes)
        && norm(&x.static_halo_sizes) == norm(&y.static_halo_sizes)
        && x.dynamic_halo_sizes == y.dynamic_halo_sizes
        && norm(&x.static_sharded_dims_offsets) == norm(&y.static_sharded_dims_offsets)
        && x.dynamic_sharded_dims_offsets == y.dynamic_sharded_dims_offsets
}

/// 切分轴 `[[0], [1, 2], []]` 的文本去掉末尾的空组后比较
fn split_axes(ctx: &Context, a: Attr) -> alloc::string::String {
    let mut s = Printer::attr_text(ctx, a).replace(' ', "");
    while let Some(t) = s.strip_suffix(",[]]") {
        s = alloc::format!("{t}]");
    }
    s
}
