//! tensor 方言的可缓冲化（上游 `Tensor/Transforms/BufferizableOpInterfaceImpl.cpp`）。

use crate::BufferizeError;
use alloc::vec::Vec;

use mlircontext::{Dim, OpId, Ty, TypeData, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{bufferization, memref, tensor};

use super::{Alias, BufferAnalysis, Bufferize, Bufferizer, ViewTypes};
use crate::passes::{ComposedApply, Ofr};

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
        b.replace_with(op, &memref::DimOp { source, index: self.index, result: Ty::INDEX, ..Default::default() });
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
        b.replace_with(op, &memref::RankOp { memref, result: Ty::INDEX, ..Default::default() });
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
        b.replace_with(op, &memref::LoadOp { memref, indices: self.indices.clone(), result: b.ssa().cfg().interners().legacy_ty(&b.ssa().cfg().interners().legacy_type(self.result)), ..Default::default() });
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
        let shape: Vec<i64> = match Shaped::tensor(b.ssa().cfg().interners().legacy_type(self.result)).ok().and_then(|t| t.shape()) {
            Some(d) => d.iter().map(|x| if let Dim::Static(n) = x { *n } else { 0 }).collect(),
            None => return Err(BufferizeError::from("")),
        };
        let t = b.allocate_tensor(r, false, op)?;
        let ty = b.buffer_type(t)?;
        let buffer_ty = b.rw().ssa().cfg().interners().legacy_ty(&ty);
        let buffer = b.rw().create_value(&bufferization::ToBufferOp { tensor: t, buffer: buffer_ty, ..Default::default() }, op);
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

/// `tensor.concat` → 新分配的缓冲区，每个输入拷进沿拼接维依次排开的子视图；只读输入，结果是新分配的
impl<'a> Bufferize<'a> for tensor::ConcatOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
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
        let t = b.allocate_tensor(r, false, op)?;
        let shape = b.ssa().cfg().interners().legacy_type(self.result).dims().ok_or_else(|| BufferizeError::from(""))?;
        let elem = b.ssa().cfg().interners().legacy_type(self.result).element_type().clone();
        // 恒等布局、无内存空间（上游：有内存空间的未实现）
        let TypeData::Shaped(ts) = Type::tensor(&shape, elem) else { return Err(BufferizeError::from("")) };
        let memref_ty = TypeData::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: mlircontext::ShapedKind::MemRef, ..*ts }));
        let buffer_ty = b.rw().ssa().cfg().interners().legacy_ty(&memref_ty);
        let dst = b.rw().create_value(&bufferization::ToBufferOp { tensor: t, buffer: buffer_ty, ..Default::default() }, op);
        let dim = self.dim.as_i64().ok_or_else(|| BufferizeError::from(""))? as usize;
        let rank = shape.len();
        let mut sizes: Vec<Ofr> = Vec::new();
        for (i, &d) in shape.iter().enumerate() {
            sizes.push(mixed_size(b, dst, i, d, op));
        }
        let sum = mlirformat::AffineMap { dims: 0, syms: 2, results: alloc::vec![mlirformat::AffineExpr::Sym(0).add(mlirformat::AffineExpr::Sym(1))] };
        let mut offset = Ofr::C(0);
        for &input in &self.inputs {
            let src = b.buffer(input)?;
            let in_shape = b.ssa().value(input).ty().dims().ok_or_else(|| BufferizeError::from(""))?;
            let mut offsets = alloc::vec![Ofr::C(0); rank];
            offsets[dim] = offset;
            let size = mixed_size(b, src, dim, in_shape[dim], op);
            sizes[dim] = size;
            let strides = alloc::vec![Ofr::C(1); rank];
            let st = |xs: &[Ofr]| xs.iter().map(|x| if let Ofr::C(k) = x { *k } else { i64::MIN }).collect::<Vec<i64>>();
            let result = ViewTypes::subview(&memref_ty, &st(&offsets), &st(&sizes), &st(&strides), &in_shape).ok_or_else(|| BufferizeError::from(""))?;
            let (offs, static_offsets) = Ofr::split(&offsets);
            let (szs, static_sizes) = Ofr::split(&sizes);
            let (strs, static_strides) = Ofr::split(&strides);
            let v = memref::SubViewOp { source: dst, offsets: offs, sizes: szs, strides: strs, static_offsets, static_sizes, static_strides, result: b.ssa().cfg().interners().legacy_ty(&result), ..Default::default() };
            let view = b.rw().create_value(&v, op);
            b.memcpy(src, view, op);
            offset = ComposedApply::new(b.rw(), op).apply(&sum, &[offset, size]);
        }
        b.replace(op, &[dst]);
        Ok(())
    }
}

/// 缓冲区第 `i` 维的大小：静态的为常量，动态的建 `memref.dim`（上游 `memref::getMixedSize`）
fn mixed_size(b: &mut Bufferizer<'_, '_, '_>, buf: ValueId, i: usize, d: i64, before: OpId) -> Ofr {
    if d != i64::MIN {
        return Ofr::C(d);
    }
    let index = b.index(i as i64, before);
    Ofr::V(b.rw().create_value(&memref::DimOp { source: buf, index, result: Ty::INDEX, ..Default::default() }, before))
}
