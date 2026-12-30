//! vector 方言的可缓冲化（上游 `Vector/Transforms/BufferizableOpInterfaceImpl.cpp`）。
//!
//! `vector.mask` 的结果与 yield 的值等价；被掩码的 op 缓冲化后不再有张量结果，yield 只留它的结果，其余换成缓冲区。

use crate::BufferizeError;
use alloc::vec::Vec;

use mlircontext::{Dim, OpId, Ty, ValueId, Context};
use mlirformat::Shaped;
use mlirformat::dialects::{arith, bufferization, vector};
use mlircontext::Def;

use super::{Alias, AliasingOperand, BufferAnalysis, Bufferize, Bufferizer, Relation, TensorCopies};

/// 只读张量
impl<'a> Bufferize<'a> for vector::TransferReadOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let base = b.buffer(ctx, self.base)?;
        b.replace_with(ctx, op, &vector::TransferReadOp { base, ..self.clone() });
        Ok(())
    }
}

/// 写目的张量（第 1 个操作数），结果与它等价
impl<'a> Bufferize<'a> for vector::TransferWriteOp {
    /// 只有把整个静态形状的张量从原点、不带掩码地写满时才不读
    fn reads(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        let ctx = a.ssa().ctx();
        let ssa = a.ssa();
        let shaped = ssa.value(self.base).ty();
        if !Shaped::of(shaped, ctx).and_then(|s| s.shape).is_some_and(|d| d.iter().all(|x| matches!(x, Dim::Static(_)))) {
            return true;
        }
        let zero = |v| ssa.value(v).defining::<arith::Constant>().and_then(|c| c.as_i64(ctx)) == Some(0);
        if !self.indices.iter().all(|&v| zero(v)) || !self.mask.is_empty() {
            return true;
        }
        let vec = ssa.value(self.value_to_store).ty();
        let (Some(ts), Some(vs)) = (Shaped::of(shaped, ctx).and_then(|s| s.shape), Shaped::vector(vec, ctx).and_then(|v| v.shape)) else { return true };
        ts.iter().zip(vs).any(|(d0, d1)| match (d0, d1) {
            (Dim::Static(x), Dim::Static(y) | Dim::Scalable(y)) => x > &y,
            _ => true,
        })
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 1
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        if i != 1 {
            return Vec::new();
        }
        a.ssa().op(op).results().first().map(|&r| Alias::equivalent(r)).into_iter().collect()
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let base = b.buffer(ctx, self.base)?;
        b.rw().create(&vector::TransferWriteOp { base, result: Vec::new(), ..self.clone() }, op);
        b.replace(ctx, op, &[base]);
        Ok(())
    }
}

/// 写基址张量（第 0 个操作数），结果与它等价
impl<'a> Bufferize<'a> for vector::ScatterOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        if i != 0 {
            return Vec::new();
        }
        a.ssa().op(op).results().first().map(|&r| Alias::equivalent(r)).into_iter().collect()
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let base = b.buffer(ctx, self.base)?;
        b.rw().create(&vector::ScatterOp { base, result: Vec::new(), ..self.clone() }, op);
        b.replace(ctx, op, &[base]);
        Ok(())
    }
}

/// 只读基址张量
impl<'a> Bufferize<'a> for vector::GatherOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let base = b.buffer(ctx, self.base)?;
        b.replace_with(ctx, op, &vector::GatherOp { base, ..self.clone() });
        Ok(())
    }
}

impl<'a> Bufferize<'a> for vector::MaskOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    /// 结果与 yield 的对应值等价
    fn aliasing_operands(&self, _: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId) -> Vec<AliasingOperand> {
        let ssa = a.ssa();
        let Def::Result(_, j) = ssa.value(v).def() else { return Vec::new() };
        let Some(y) = ssa.region(self.mask_region).blocks().first().and_then(|&blk| ssa.block(blk).last_op()) else { return Vec::new() };
        alloc::vec![AliasingOperand { op: y, index: j as usize, relation: Relation::Equivalent, definite: true }]
    }

    /// 先默认插拷贝；掩码体里出现新分配说明没能原地，报错
    fn resolve_conflicts(&self, ctx: &Context, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        TensorCopies::new(b).resolve(ctx, op)?;
        let ssa = b.ssa();
        let Some(&blk) = ssa.region(self.mask_region).blocks().first() else { return Ok(()) };
        if ssa.block(blk).ops().any(|o| ssa.op(o).is::<bufferization::AllocTensorOp>()) {
            return Err(BufferizeError::from("'vector.mask' op body must bufferize in-place"));
        }
        Ok(())
    }

    /// yield 只留被掩码 op 的结果，其余（已是缓冲区）直接作为替换值；建新 `vector.mask`，掩码体挪过去
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let Some(&blk) = b.ssa().region(self.mask_region).blocks().first() else { return Ok(()) };
        let Some(masked) = b.ssa().block(blk).first_op() else { return Ok(()) };
        if b.analysis().handler(masked).is_none() {
            return Ok(());
        }
        let y = b.ssa().block(blk).last_op().ok_or_else(|| BufferizeError::from("'vector.mask' 没有 vector.yield"))?;
        let masked_results = b.ssa().op(masked).results().to_vec();
        let mut replacements: Vec<Option<ValueId>> = Vec::new();
        let mut kept = Vec::new();
        for &v in b.ssa().op(y).operands() {
            if masked_results.contains(&v) {
                kept.push(v);
                replacements.push(None);
            } else {
                replacements.push(Some(v));
            }
        }
        b.rw().create(&vector::YieldOp { operands: kept.clone(), ..Default::default() }, y);
        b.rw().erase(y);
        let results_ty: Vec<Ty> = kept.iter().map(|&v| b.ssa().value(v).ty()).collect();
        let new = b.rw().create(&vector::MaskOp { mask: self.mask, passthru: self.passthru.clone(), results: results_ty, ..Default::default() }, op);
        let dst = b.ssa().op(new).regions()[0];
        b.rw().inline_region(self.mask_region, dst);
        let mut news = b.ssa().op(new).results().to_vec().into_iter();
        let values: Vec<ValueId> = replacements.into_iter().map(|r| r.or_else(|| news.next()).expect("结果个数")).collect();
        b.replace(ctx, op, &values);
        Ok(())
    }
}

impl<'a> Bufferize<'a> for vector::YieldOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    /// 与父 op 的对应结果等价
    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        let ssa = a.ssa();
        ssa.op(op).parent_op().and_then(|p| ssa.op(p).results().get(i).copied()).map(|r| alloc::vec![Alias::equivalent(r)]).unwrap_or_default()
    }

    fn must_in_place(&self, _: &Context, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    /// 张量换成缓冲区；被掩码的 op 不可缓冲化时不动
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let p = b.ssa().op(op).parent_op().filter(|&p| b.ssa().op(p).is::<vector::MaskOp>()).ok_or_else(|| BufferizeError::from("unsupported vector::YieldOp parent"))?;
        let r = b.ssa().op(p).regions()[0];
        let masked = b.ssa().region(r).blocks().first().and_then(|&blk| b.ssa().block(blk).first_op());
        if masked.is_none_or(|m| b.analysis().handler(m).is_none()) {
            return Ok(());
        }
        let mut operands = Vec::with_capacity(self.operands.len());
        for &v in &self.operands {
            operands.push(if BufferAnalysis::is_tensor(ctx, b.ssa().value(v).ty()) { b.buffer(ctx, v)? } else { v });
        }
        b.replace_with(ctx, op, &vector::YieldOp { operands, ..Default::default() });
        Ok(())
    }
}
