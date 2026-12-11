//! tensor 方言的可缓冲化（上游 `Tensor/Transforms/BufferizableOpInterfaceImpl.cpp`）。

use crate::BufferizeError;
use alloc::vec::Vec;

use mlircontext::{Dim, OpId, ShapedType, TensorType, Type, ValueId};
use mlirformat::dialects::{bufferization, memref, tensor};

use super::{Alias, BufferAnalysis, Bufferize, Bufferizer};

/// `tensor.dim` → `memref.dim`；不读不写
impl<'a> Bufferize<'a> for tensor::DimOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let source = b.buffer(self.source)?;
        b.replace_with(op, &memref::DimOp { source, index: self.index, result: Type::Index, ..Default::default() });
        Ok(())
    }
}

/// `tensor.rank` → `memref.rank`；不读不写
impl<'a> Bufferize<'a> for tensor::RankOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let memref = b.buffer(self.tensor)?;
        b.replace_with(op, &memref::RankOp { memref, result: Type::Index, ..Default::default() });
        Ok(())
    }
}

/// 新分配，内容未定义（没有张量操作数）
impl<'a> Bufferize<'a> for tensor::EmptyOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn allocation(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        true
    }

    fn result_writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        false
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let r = b.ssa().op(op).result(0);
        if !b.ssa().value(r).has_uses() {
            b.rw().erase(op);
            return Ok(());
        }
        let t = b.allocate_tensor(r, false, op)?;
        b.rw().replace(op, &[t]);
        Ok(())
    }
}

/// `tensor.extract` → `memref.load`；只读
impl<'a> Bufferize<'a> for tensor::ExtractOp {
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
        let memref = b.buffer(self.tensor)?;
        b.replace_with(op, &memref::LoadOp { memref, indices: self.indices.clone(), result: self.result.clone(), ..Default::default() });
        Ok(())
    }
}

/// 新分配，逐个 `memref.store` 元素（没有张量操作数）
impl<'a> Bufferize<'a> for tensor::FromElementsOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn allocation(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        true
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let r = b.ssa().op(op).result(0);
        let shape: Vec<i64> = match TensorType::try_from(&self.result).ok().and_then(|t| t.shape()) {
            Some(d) => d.iter().map(|x| if let Dim::Static(n) = x { *n } else { 0 }).collect(),
            None => return Err(BufferizeError::from("")),
        };
        let t = b.allocate_tensor(r, false, op)?;
        let ty = b.buffer_type(t)?;
        let buffer = b.rw().create_value(&bufferization::ToBufferOp { tensor: t, buffer: ty, ..Default::default() }, op);
        if self.elements.is_empty() {
            b.replace(op, &[buffer]);
            return Ok(());
        }
        if shape.is_empty() {
            b.rw().create(&memref::StoreOp { value: self.elements[0], memref: buffer, ..Default::default() }, op);
            b.replace(op, &[buffer]);
            return Ok(());
        }
        let max = shape.iter().copied().max().unwrap_or(0);
        let consts: Vec<ValueId> = (0..max).map(|i| b.index(i, op)).collect();
        // 按行优先的下标顺序逐个写（上游 `createStores`）
        let mut idx = alloc::vec![0usize; shape.len()];
        for &e in &self.elements {
            let indices = idx.iter().map(|&i| consts[i]).collect();
            b.rw().create(&memref::StoreOp { value: e, memref: buffer, indices, ..Default::default() }, op);
            for d in (0..shape.len()).rev() {
                idx[d] += 1;
                if (idx[d] as i64) < shape[d] {
                    break;
                }
                idx[d] = 0;
            }
        }
        b.replace(op, &[buffer]);
        Ok(())
    }
}

/// `tensor.insert` → `memref.store`；写目的张量（第 1 个操作数），结果与它等价
impl<'a> Bufferize<'a> for tensor::InsertOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 1
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        if i != 1 {
            return Vec::new();
        }
        alloc::vec![Alias::equivalent(a.ssa().op(op).result(0))]
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let dest = b.buffer(self.dest)?;
        b.rw().create(&memref::StoreOp { value: self.scalar, memref: dest, indices: self.indices.clone(), ..Default::default() }, op);
        b.replace(op, &[dest]);
        Ok(())
    }
}
