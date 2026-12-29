//! `ShardPartition`：按 `shard.shard` 标注把函数改写成单设备上的 SPMD 形式（上游 `-shard-partition`，`Shard/Transforms/Partition.cpp`，SPEC 12.21）。
//!
//! - 只处理含 `shard.shard` 的块，先查是否全标注（上游 `checkFullyAnnotated`）；
//! - 新建块，块参数换成分片后的类型，旧块里的 op 按映射逐个分区到新块，最后删掉旧块；
//! - `shard.sharding` 不复制；`shard.get_sharding` 复制源的分片定义；`shard.shard` 链上重分片；
//!   其余 op 按 [`PartitionTable`] 里的实现分区，没登记的全复制；
//! - 函数类型改成入口块参数与 `return` 操作数的类型。

use mlirformat::Shaped;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{TypeData, OpId, Traits, Ty, ValueId, Context};
use mlirformat::dialects::{func, shard};
use mlircontext::BlockId;
use mlircontext::{Mapping, StaticSingleAssignment};

use crate::behaviors::{CombineTable, PartitionTable, Partitioner, Sharding};
use crate::{Pass, PassCx, PassError};

/// 按分片标注改写成 SPMD 形式
pub struct ShardPartition {
    table: PartitionTable,
    /// 认归约的组合运算（外部扩展往里登记）
    combine: CombineTable,
}

impl Default for ShardPartition {
    fn default() -> Self {
        Self { table: PartitionTable::upstream(), combine: CombineTable::upstream() }
    }
}

impl ShardPartition {
    pub fn new() -> Self {
        Self::default()
    }

    /// 分区的实现表（外部扩展往里登记）
    pub fn table_mut(&mut self) -> &mut PartitionTable {
        &mut self.table
    }

    /// 组合运算表（外部扩展往里登记）
    pub fn combine_mut(&mut self) -> &mut CombineTable {
        &mut self.combine
    }
}

const NAME: &str = "shard-partition";

fn fail(op: OpId, msg: String) -> PassError {
    PassError::new(NAME, msg).at(op)
}

/// 秩大于 0 的有秩张量
fn ranked_nonzero(ctx: &Context, ty: Ty) -> bool {
    Shaped::of(ty, ctx).is_some_and(|s| s.kind == mlircontext::ShapedKind::Tensor && s.dims().is_some_and(|d| !d.is_empty()))
}

/// 有秩张量（秩可为 0）
fn ranked(ctx: &Context, ty: Ty) -> bool {
    Shaped::of(ty, ctx).is_some_and(|s| s.kind == mlircontext::ShapedKind::Tensor && s.shape.is_some())
}

/// 值 `v` 由 `shard.shard` 定义时的那个 op
fn shard_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(OpId, shard::ShardOp)> {
    let d = ssa.value(v).defining_op()?;
    Some((d, ssa.op(d).get::<shard::ShardOp>()?))
}

/// 上游 `checkFullyAnnotated(Block &)`：用到的张量块参数恰一处使用，且是 `shard.shard`
fn check_block(ssa: &StaticSingleAssignment<'_>, b: BlockId, index: usize, func: OpId) -> Result<(), PassError> {
    let ctx = ssa.ctx();
    for (n, &a) in ssa.block(b).args().iter().enumerate() {
        let uses = ssa.value(a).uses();
        if !ranked_nonzero(ctx, ssa.value(a).ty()) || uses.is_empty() {
            continue;
        }
        if uses.len() != 1 {
            return Err(fail(func, format!("Cannot partition: expected a single use for block argument {n} in block {index}")));
        }
        if !ssa.op(uses[0].op).is::<shard::ShardOp>() {
            return Err(fail(func, format!("Cannot partition: expected a shard.shard op for block argument {n} in block {index}")));
        }
    }
    Ok(())
}

/// 上游 `checkFullyAnnotated(Operation *)`
fn check_op(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
    let ctx = cx.ctx();
    if cx.ctx().has_trait(ssa.op(op).data(), Traits::CONSTANT_LIKE) {
        return Ok(());
    }
    for (i, &v) in ssa.op(op).operands().iter().enumerate() {
        if !ranked_nonzero(ctx, ssa.value(v).ty()) {
            continue;
        }
        let Some((_, s)) = shard_of(ssa, v) else {
            return Err(fail(op, format!("Cannot partition: tensor operand {i} must be defined by a shard.shard operation.")));
        };
        if !s.annotate_for_users {
            return Err(fail(op, format!("Cannot partition: shard.shard for operand {i} must set 'annotate_for_users'.")));
        }
    }
    for (i, &r) in ssa.op(op).results().iter().enumerate() {
        let uses = ssa.value(r).uses();
        if uses.len() != 1 {
            return Err(fail(op, format!("Cannot partition: result {i} must have exactly one use.")));
        }
        let Some(s) = ssa.op(uses[0].op).get::<shard::ShardOp>() else {
            return Err(fail(op, format!("Cannot partition: user of result {i} must be shard.shard operation.")));
        };
        if s.annotate_for_users {
            return Err(fail(op, format!("Cannot partition: shard.shard for result {i} must not set 'annotate_for_users'.")));
        }
    }
    Ok(())
}

/// 上游 `getOperandShardings`：秩大于 0 的有秩张量操作数取定义它的 `shard.shard` 的分片
fn operand_shardings(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<Sharding> {
    let ctx = ssa.ctx();
    ssa.op(op)
        .operands()
        .iter()
        .map(|&v| {
            if !ranked_nonzero(ctx, ssa.value(v).ty()) {
                return Sharding::default();
            }
            shard_of(ssa, v).and_then(|(_, s)| Sharding::of(ssa, s.sharding)).unwrap_or_default()
        })
        .collect()
}

/// 上游 `getResultShardings`：恰一处使用、使用者是 `shard.shard` 时取它的分片；
/// 0 维张量没有标注时取操作数里 `shard.sharding` 的网格
fn result_shardings(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<Sharding> {
    let ctx = ssa.ctx();
    ssa.op(op)
        .results()
        .iter()
        .map(|&r| {
            let uses = ssa.value(r).uses();
            let ty = ssa.value(r).ty();
            if uses.len() != 1 || !ranked(ctx, ty) {
                return Sharding::default();
            }
            if let Some(s) = ssa.op(uses[0].op).get::<shard::ShardOp>() {
                return Sharding::of(ssa, s.sharding).unwrap_or_default();
            }
            if Shaped::dims_of(ty, ctx).is_some_and(|d| d.is_empty()) {
                for &v in ssa.op(op).operands() {
                    if let Some(g) = Sharding::of(ssa, v).and_then(|s| s.grid().map(String::from)) {
                        return Sharding::with_grid(g);
                    }
                }
            }
            Sharding::default()
        })
        .collect()
}

/// 分区一个 op（上游 `partitionOperation(Operation &, IRMapping &, ..)`）
fn partition_op(cx: PassCx<'_>, table: &PartitionTable, p: &mut Partitioner<'_, '_>, op: OpId) -> Result<(), PassError> {
    let ctx = cx.ctx();
    let ssa = p.ssa();
    if ssa.op(op).is::<shard::ShardingOp>() {
        return Ok(());
    }
    if let Some(g) = ssa.op(op).get::<shard::GetShardingOp>() {
        let Some((_, s)) = shard_of(ssa, g.source) else { return Err(fail(op, String::from("expected a shard op as source of get_sharding"))) };
        let Some(def) = ssa.value(s.sharding).defining_op() else { return Err(fail(op, String::from("expected a shard op as source of get_sharding"))) };
        let r = ssa.op(op).results()[0];
        let c = p.clone_mapped(def);
        let nr = p.ssa().op(c).results()[0];
        p.map_value(r, nr);
        return Ok(());
    }
    if let Some(s) = ssa.op(op).get::<shard::ShardOp>() {
        let r = ssa.op(op).results()[0];
        // 两个 shard.shard 相连时重分片；否则源与目标同一分片，直接用源分区后的值
        let target = match shard_of(ssa, s.src) {
            None => p.mapped(s.src),
            Some((_, src)) => {
                let from = Sharding::of(ssa, src.sharding).unwrap_or_default();
                let to = Sharding::of(ssa, s.sharding).unwrap_or_default();
                let unsharded = ssa.value(src.src).ty();
                let sharded = p.mapped(s.src);
                p.reshard(ctx, sharded, unsharded, &from, &to).map_err(|m| fail(op, m))?
            }
        };
        p.map_value(r, target);
        return Ok(());
    }
    check_op(cx, ssa, op)?;
    let operands: Vec<ValueId> = ssa.op(op).operands().iter().map(|&v| p.mapped(v)).collect();
    let (os, rs) = (operand_shardings(ssa, op), result_shardings(ssa, op));
    let results = ssa.op(op).results().to_vec();
    let new = match table.partition(p, op, &operands, &os, &rs) {
        Some(r) => r.map_err(|m| fail(op, m))?,
        // 没有分区实现：全复制（上游 partitionFullyReplicatedOperation）
        None => {
            let c = p.clone_mapped(op);
            p.ssa().op(c).results().to_vec()
        }
    };
    for (r, n) in results.into_iter().zip(new) {
        p.map_value(r, n);
    }
    Ok(())
}

impl Pass for ShardPartition {
    fn name(&self) -> &str {
        NAME
    }

    fn anchor(&self) -> Option<&str> {
        Some("func.func")
    }

    /// 要往上查模块顶层的 `shard.grid`
    fn reads_outer_symbols(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let Some(mut f) = ssa.op(op).get::<func::FuncOp>() else { return Ok(()) };
        let module = ssa.op(op).ancestors().find(|&a| ssa.op(a).is::<mlirformat::dialects::builtin::ModuleOp>());
        let all = ssa.region(f.body).blocks().to_vec();
        let blocks: Vec<BlockId> = all.iter().copied().filter(|&b| ssa.block(b).ops().any(|o| ssa.op(o).is::<shard::ShardOp>())).collect();
        if blocks.is_empty() {
            return Ok(());
        }
        let mut map = Mapping::new();
        for &b in &blocks {
            let index = all.iter().position(|&x| x == b).unwrap_or(0);
            check_block(ssa, b, index, op)?;
            // 块参数换成分片后的类型（上游 shardedBlockArgumentTypes）
            let args = ssa.block(b).args().to_vec();
            let mut tys = Vec::with_capacity(args.len());
            for &a in &args {
                let ty = ssa.value(a).ty().clone();
                let uses = ssa.value(a).uses();
                let shard = uses.first().and_then(|u| ssa.op(u.op).get::<shard::ShardOp>());
                tys.push(match shard {
                    Some(s) if ranked_nonzero(ctx, ty) => {
                        let sh = Sharding::of(ssa, s.sharding).unwrap_or_default();
                        let grid = sh.grid().and_then(|g| Partitioner::grid_in(ssa, module, g)).unwrap_or_default();
                        sh.shard_type(ctx, ty, &grid)
                    }
                    _ => ty,
                });
            }
            let nb = ssa.region_mut(f.body).add_block();
            for (&a, ty) in args.iter().zip(tys) {
                let h_ty = ty;
                let na = ssa.block_mut(nb).add_arg(h_ty, None);
                map.map_value(a, na);
            }
            let ops: Vec<OpId> = ssa.block(b).ops().collect();
            let mut p = Partitioner::new(ssa, cx.dialects(), &self.combine, &mut map, nb, module);
            for o in ops {
                partition_op(cx, &self.table, &mut p, o)?;
            }
        }
        ssa.erase_blocks(&blocks);
        // 函数类型：入口块参数与 return 操作数的类型
        let body = ssa.region(f.body).blocks().to_vec();
        let ret = body.iter().filter_map(|&b| ssa.block(b).last_op()).find(|&o| cx.ctx().has_trait(ssa.op(o).data(), Traits::RETURN_LIKE));
        if let (Some(r), Some(&entry)) = (ret, body.first()) {
            let inputs = ssa.block(entry).args().iter().map(|&a| ssa.value(a).ty().clone()).collect();
            let results = ssa.op(r).operands().iter().map(|&v| ssa.value(v).ty().clone()).collect();
            f.function_type = ctx.ty(TypeData::Function { inputs, results });
            ssa.op_mut(op).update(&f).map_err(|e| fail(op, format!("{e:?}")))?;
        }
        Ok(())
    }
}
