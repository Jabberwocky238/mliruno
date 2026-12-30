//! `scf.execute_region` 的可缓冲化：结果与唯一的 `scf.yield` 的值等价；缓冲化时 region 整个挪到新 op。
//! 多个 yield 不支持；非入口块的张量参数按前驱分支传来的操作数处理（见 `unstructured.rs`）。

use crate::BufferizeError;
use alloc::vec::Vec;

use mlircontext::{OpId, RegionId, Ty, ValueId, Context};
use mlirformat::dialects::{bufferization, scf};
use mlircontext::{At, Def, StaticSingleAssignment};

use crate::behaviors::bufferize::{Alias, AliasingOperand, BufferAnalysis, Bufferize, Bufferizer, Relation};

/// region 里唯一以 `scf.yield` 结尾的块的那个 yield（上游 `getUniqueYieldOp`）
struct UniqueYield;

impl UniqueYield {
    fn of(ssa: &StaticSingleAssignment<'_>, r: RegionId) -> Option<OpId> {
        let mut found = None;
        for &blk in ssa.region(r).blocks() {
            let Some(t) = ssa.block(blk).last_op() else { continue };
            if ssa.op(t).is::<scf::YieldOp>() {
                if found.is_some() {
                    return None;
                }
                found = Some(t);
            }
        }
        found
    }
}

impl<'a> Bufferize<'a> for scf::ExecuteRegion {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn writable(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        true
    }

    /// 非入口块的块参数取前驱传来的操作数的缓冲区类型
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, op: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        if crate::behaviors::bufferize::unstructured::non_entry_arg(a.ssa(), v) {
            return crate::behaviors::bufferize::unstructured::arg_buffer_type(ctx, a, v, stack);
        }
        a.default_buffer_type(ctx, op, v, stack)
    }

    /// 结果与唯一的 yield 的对应值等价；非入口块的块参数与前驱分支传来的操作数可能等价
    fn aliasing_operands(&self, _: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId) -> Vec<AliasingOperand> {
        if crate::behaviors::bufferize::unstructured::non_entry_arg(a.ssa(), v) {
            return crate::behaviors::bufferize::unstructured::arg_aliasing_operands(a, v);
        }
        let Def::Result(_, j) = a.ssa().value(v).def() else { return Vec::new() };
        let Some(y) = UniqueYield::of(a.ssa(), self.region) else { return Vec::new() };
        alloc::vec![AliasingOperand { op: y, index: j as usize, relation: Relation::Equivalent, definite: true }]
    }

    /// 要有唯一的 `scf.yield`
    fn verify_analysis(&self, a: &BufferAnalysis<'_, 'a>, _: OpId) -> Result<(), BufferizeError> {
        match UniqueYield::of(a.ssa(), self.region) {
            Some(_) => Ok(()),
            None => Err(BufferizeError::from("'scf.execute_region' op op without unique scf.yield is not supported")),
        }
    }

    /// 建结果为 yield 的值类型的新 op，region 挪过去；结果依次用 `to_tensor` 包回
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let y = UniqueYield::of(b.ssa(), self.region).ok_or_else(|| BufferizeError::from("'scf.execute_region' op op without unique scf.yield is not supported"))?;
        let types: Vec<Ty> = b.ssa().op(y).operands().iter().map(|&v| b.ssa().value(v).ty()).collect();
        let blocks = b.ssa().region(self.region).blocks().to_vec();
        let result_ty = types;
        let new = b.rw().create(&scf::ExecuteRegion { no_inline: self.no_inline, result: result_ty, ..Default::default() }, op);
        let dst = b.ssa().op(new).regions()[0];
        b.rw().inline_region(self.region, dst);
        for blk in blocks {
            b.bufferize_block_signature(ctx, blk)?;
        }
        let olds = b.ssa().op(op).results().to_vec();
        let news = b.ssa().op(new).results().to_vec();
        let mut at = At::After(new);
        let mut with = Vec::with_capacity(news.len());
        for (&o, &n) in olds.iter().zip(&news) {
            let ty_id = b.ssa().value(o).ty();
            let ty = b.ssa().value(o).ty();
            if !BufferAnalysis::is_tensor(ctx, ty) {
                with.push(n);
                continue;
            }
            let t = b.rw().create_at(&bufferization::ToTensorOp { buffer: n, result: ty_id, ..Default::default() }, at);
            at = At::After(t);
            with.push(b.ssa().op(t).results()[0]);
        }
        b.rw().replace(op, &with);
        Ok(())
    }
}
