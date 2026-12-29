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

use mlircontext::{Attr, AttrData, OpId, Ty, ValueId, Context};
use mlirformat::dialects::shard;

use crate::behaviors::region_branch::Bound;
use super::bounds::{fold_constants, mixed, split};
use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(EmptyAllGather)
        .add(EmptyAllReduce)
        .add(EmptyAllSlice)
        .add(EmptyAllToAll)
        .add(EmptyBroadcast)
        .add(EmptyGather)
        .add(EmptyRecv)
        .add(EmptyReduce)
        .add(EmptyReduceScatter)
        .add(EmptyScatter)
        .add(EmptySend)
        .add(NormalizeSharding)
        .add(FoldDuplicateShard);
}

/// `grid_axes` 为空（没写或空数组）且结果类型同输入：结果换成输入，删掉 `op`
fn empty_grid_axes(rw: &mut Rewriter<'_, '_>, op: OpId, axes: Option<Attr>, input: ValueId, result: &Ty) -> bool {
    let ctx = rw.ctx();
    if axes.and_then(|a| Const::ints_of(ctx, a)).is_some_and(|v| !v.is_empty()) {
        return false;
    }
    if rw.ssa().value(input).ty() != *result {
        return false;
    }
    rw.replace(op, &[input]);
    true
}

struct EmptyAllGather;

impl<'a> Rule<'a> for EmptyAllGather {
    type Root = shard::AllGatherOp;

    fn rewrite(&self, r: &shard::AllGatherOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        empty_grid_axes(rw, op, r.grid_axes, r.input, &r.result)
    }
}

struct EmptyAllReduce;

impl<'a> Rule<'a> for EmptyAllReduce {
    type Root = shard::AllReduceOp;

    fn rewrite(&self, r: &shard::AllReduceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        empty_grid_axes(rw, op, r.grid_axes, r.input, &r.result)
    }
}

struct EmptyAllSlice;

impl<'a> Rule<'a> for EmptyAllSlice {
    type Root = shard::AllSliceOp;

    fn rewrite(&self, r: &shard::AllSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        empty_grid_axes(rw, op, r.grid_axes, r.input, &r.result)
    }
}

struct EmptyAllToAll;

impl<'a> Rule<'a> for EmptyAllToAll {
    type Root = shard::AllToAllOp;

    fn rewrite(&self, r: &shard::AllToAllOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        empty_grid_axes(rw, op, r.grid_axes, r.input, &r.result)
    }
}

struct EmptyBroadcast;

impl<'a> Rule<'a> for EmptyBroadcast {
    type Root = shard::BroadcastOp;

    fn rewrite(&self, r: &shard::BroadcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        empty_grid_axes(rw, op, r.grid_axes, r.input, &r.result)
    }
}

struct EmptyGather;

impl<'a> Rule<'a> for EmptyGather {
    type Root = shard::GatherOp;

    fn rewrite(&self, r: &shard::GatherOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        empty_grid_axes(rw, op, r.grid_axes, r.input, &r.result)
    }
}

struct EmptyRecv;

impl<'a> Rule<'a> for EmptyRecv {
    type Root = shard::RecvOp;

    fn rewrite(&self, r: &shard::RecvOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        empty_grid_axes(rw, op, r.grid_axes, r.input, &r.result)
    }
}

struct EmptyReduce;

impl<'a> Rule<'a> for EmptyReduce {
    type Root = shard::ReduceOp;

    fn rewrite(&self, r: &shard::ReduceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        empty_grid_axes(rw, op, r.grid_axes, r.input, &r.result)
    }
}

struct EmptyReduceScatter;

impl<'a> Rule<'a> for EmptyReduceScatter {
    type Root = shard::ReduceScatterOp;

    fn rewrite(&self, r: &shard::ReduceScatterOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        empty_grid_axes(rw, op, r.grid_axes, r.input, &r.result)
    }
}

struct EmptyScatter;

impl<'a> Rule<'a> for EmptyScatter {
    type Root = shard::ScatterOp;

    fn rewrite(&self, r: &shard::ScatterOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        empty_grid_axes(rw, op, r.grid_axes, r.input, &r.result)
    }
}

struct EmptySend;

impl<'a> Rule<'a> for EmptySend {
    type Root = shard::SendOp;

    fn rewrite(&self, r: &shard::SendOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        empty_grid_axes(rw, op, r.grid_axes, r.input, &r.result)
    }
}

/// `shard.sharding` 的规整
struct NormalizeSharding;

impl<'a> Rule<'a> for NormalizeSharding {
    type Root = shard::ShardingOp;

    fn rewrite(&self, r: &shard::ShardingOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let empty = ctx.dense_i64(&[]);
        let mut halos = mixed(ctx, *r.static_halo_sizes.as_ref().unwrap_or(&empty), &r.dynamic_halo_sizes);
        let mut offs = mixed(ctx, *r.static_sharded_dims_offsets.as_ref().unwrap_or(&empty), &r.dynamic_sharded_dims_offsets);
        // 常量的动态值换成静态的（MLIR `foldDynamicIndexList(.., onlyNonNegative = true)`）
        let mut modified = fold_constants(rw, &mut halos, true, false);
        modified |= fold_constants(rw, &mut offs, true, false);
        let all_static = |bs: &[Bound]| bs.iter().all(|b| matches!(b, Bound::Index(_)));
        let ints = |bs: &[Bound]| -> Vec<i64> {
            bs.iter()
                .map(|b| match b {
                    Bound::Index(k) => *k,
                    Bound::Value(_) => 0,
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
        let (dh, sh) = split(ctx, &halos);
        let (doffs, soffs) = split(ctx, &offs);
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

    fn rewrite(&self, r: &shard::ShardOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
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
fn same_sharding(rw: &Rewriter<'_, '_>, a: ValueId, b: ValueId) -> bool {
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
    let mut s = alloc::format!("{a}", a = Printer::attr_text(ctx, a)).replace(' ', "");
    while let Some(t) = s.strip_suffix(",[]]") {
        s = alloc::format!("{t}]");
    }
    s
}
