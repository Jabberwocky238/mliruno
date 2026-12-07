//! vector 方言的可缓冲化（上游 `Vector/Transforms/BufferizableOpInterfaceImpl.cpp`；`vector.mask` / `vector.yield` 暂缺）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Dim, OpId, ShapedType, VectorType};
use mlirformat::dialects::{arith, vector};

use super::{Alias, BufferAnalysis, Bufferize, Bufferizer};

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

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
        let base = b.buffer(self.base)?;
        b.replace_with(op, &vector::TransferReadOp { base, ..self.clone() });
        Ok(())
    }
}

/// 写目的张量（第 1 个操作数），结果与它等价
impl<'a> Bufferize<'a> for vector::TransferWriteOp {
    /// 只有把整个静态形状的张量从原点、不带掩码地写满时才不读
    fn reads(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        let ssa = a.ssa();
        let shaped = ssa.value(self.base).ty();
        if !shaped.shape().is_some_and(|d| d.iter().all(|x| matches!(x, Dim::Static(_)))) {
            return true;
        }
        let zero = |v| ssa.value(v).defining::<arith::Constant>().and_then(|c| c.as_i64()) == Some(0);
        if !self.indices.iter().all(|&v| zero(v)) || !self.mask.is_empty() {
            return true;
        }
        let vec = ssa.value(self.value_to_store).ty();
        let (Some(ts), Some(vs)) = (shaped.shape(), VectorType::try_from(vec).ok().and_then(|v| v.shape())) else { return true };
        ts.iter().zip(vs).any(|(d0, d1)| match (d0, d1) {
            (Dim::Static(x), Dim::Static(y) | Dim::Scalable(y)) => x > y,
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

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
        let base = b.buffer(self.base)?;
        b.rw().create(&vector::TransferWriteOp { base, result: Vec::new(), ..self.clone() }, op);
        b.replace(op, &[base]);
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

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
        let base = b.buffer(self.base)?;
        b.rw().create(&vector::ScatterOp { base, result: Vec::new(), ..self.clone() }, op);
        b.replace(op, &[base]);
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

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
        let base = b.buffer(self.base)?;
        b.replace_with(op, &vector::GatherOp { base, ..self.clone() });
        Ok(())
    }
}
