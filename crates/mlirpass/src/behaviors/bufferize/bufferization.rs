//! bufferization 方言自身的可缓冲化（上游 `BufferizationOps.cpp` / `.td` 里的实现）。

use mlirformat::Shaped;
use crate::BufferizeError;
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, ValueId, Context};
use mlirformat::dialects::bufferization;

use super::{Alias, BufferAnalysis, Bufferize, Bufferizer, LayoutMap};

/// 分配新缓冲区，有 `copy` 时拷进去
impl<'a> Bufferize<'a> for bufferization::AllocTensorOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    /// 只有带 `copy` 时才写出内容
    fn result_writes(&self, _: &Context, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        self.copy.is_some()
    }

    /// 恒等布局；内存空间取属性，否则取 `copy` 的，否则默认
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let result = self.result.clone();
        let space = if let Some(s) = &self.memory_space {
            Some(s.clone())
        } else if let Some(c) = self.copy {
            let t = a.buffer_type_in(ctx, c, stack)?;
            Shaped::of(t, ctx).and_then(|s| s.memory_space(ctx))
        } else {
            a.default_memory_space(ctx, result).ok_or_else(|| BufferizeError::from("could not infer memory space"))?
        };
        Ok(BufferAnalysis::memref_of(ctx, result, LayoutMap::Identity, space))
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        if !b.ssa().value(b.ssa().op(op).results()[0]).has_uses() {
            b.rw().erase(op);
            return Ok(());
        }
        let copy = match self.copy {
            Some(c) => Some(b.buffer(ctx, c)?),
            None => None,
        };
        let ty = b.buffer_type(ctx, b.ssa().op(op).results()[0])?;
        let mut dynamic = self.dynamic_sizes.clone();
        if let Some(c) = copy {
            dynamic = b.dynamic_dims(ctx, c, op);
        }
        let alloc = b.alloc(ctx, ty, dynamic, op);
        if let Some(c) = copy {
            b.memcpy(c, alloc, op);
        }
        b.replace(ctx, op, &[alloc]);
        Ok(())
    }
}

/// 读张量的缓冲区；不是 `read_only` 时算写
impl<'a> Bufferize<'a> for bufferization::ToBufferOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        !self.read_only
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        b.fold_to_buffer(op);
        Ok(())
    }
}

/// 已经是缓冲区包成的张量：什么也不做
impl<'a> Bufferize<'a> for bufferization::ToTensorOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    fn buffer_type(&self, _: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId, _: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        Ok(a.ssa().value(self.buffer).ty())
    }

    /// 带 `writable` 时才可写
    fn writable(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        self.writable
    }

    fn bufferize(&self, _: OpId, _: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        Ok(())
    }
}

/// 源拷进目的：目的是张量时结果与目的等价；目的是 memref 时没有结果
impl<'a> Bufferize<'a> for bufferization::MaterializeInDestinationOp {
    /// 只读源
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 0
    }

    /// 写（张量）目的
    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        i == 1
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        if i != 1 {
            return Vec::new();
        }
        a.ssa().op(op).results().first().map(|&r| alloc::vec![Alias::equivalent(r)]).unwrap_or_default()
    }

    fn must_in_place(&self, _: &Context, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn elementwise(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: &[usize]) -> bool {
        true
    }

    /// 目的是张量时可写，否则看 `writable`
    fn writable(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        let ctx = a.ssa().ctx();
        BufferAnalysis::is_tensor(ctx, a.ssa().value(self.dest).ty()) || self.writable
    }

    /// 拷贝到目的缓冲区
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let tensor_dest = BufferAnalysis::is_tensor(ctx, b.ssa().value(self.dest).ty());
        let dest = if tensor_dest { b.buffer(ctx, self.dest)? } else { self.dest };
        let src = b.buffer(ctx, self.source)?;
        b.memcpy(src, dest, op);
        if tensor_dest {
            b.replace(ctx, op, &[dest]);
        } else {
            b.rw().erase(op);
        }
        Ok(())
    }

    fn subset_insertion(&self) -> Option<(usize, usize)> {
        Some((0, 1))
    }

    fn whole_destination(&self) -> bool {
        true
    }

    /// 目的是张量时就是目的；是带 `restrict` 的 memref 时 `to_tensor` 它（把 `restrict` 挪过去），否则做不出
    fn build_subset_extraction(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>, before: OpId) -> Option<ValueId> {
        let ctx = b.rw().ctx();
        let ty = b.ssa().value(self.dest).ty();
        if BufferAnalysis::is_tensor(ctx, ty) {
            return Some(self.dest);
        }
        if !self.restrict {
            return None;
        }
        b.rw().update(op, &bufferization::MaterializeInDestinationOp { restrict: false, ..self.clone() });
        let t = bufferization::ToTensorOp { buffer: self.dest, restrict: true, writable: self.writable, result: BufferAnalysis::tensor_of(ctx, ty), ..Default::default() };
        Some(b.rw().create_value(&t, before))
    }

    fn subset_extraction_values(&self) -> Vec<ValueId> {
        alloc::vec![self.dest]
    }
}
