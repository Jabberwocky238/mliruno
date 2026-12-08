//! bufferization 方言自身的可缓冲化（上游 `BufferizationOps.cpp` / `.td` 里的实现）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Type, ValueId};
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
    fn result_writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        self.copy.is_some()
    }

    /// 恒等布局；内存空间取属性，否则取 `copy` 的，否则默认
    fn buffer_type(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'static>, String> {
        let space = if let Some(s) = &self.memory_space {
            Some(s.clone())
        } else if let Some(c) = self.copy {
            let t = a.buffer_type_in(c, stack)?;
            t.shaped().and_then(|s| s.memory_space()).map(Attribute::owned)
        } else {
            a.default_memory_space(&self.result).ok_or_else(|| String::from("could not infer memory space"))?
        };
        Ok(BufferAnalysis::memref_of(&self.result, LayoutMap::Identity, space))
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
        if !b.ssa().value(b.ssa().op(op).result(0)).has_uses() {
            b.rw().erase(op);
            return Ok(());
        }
        let copy = match self.copy {
            Some(c) => Some(b.buffer(c)?),
            None => None,
        };
        let ty = b.buffer_type(b.ssa().op(op).result(0))?;
        let mut dynamic = self.dynamic_sizes.clone();
        if let Some(c) = copy {
            dynamic = b.dynamic_dims(c, op);
        }
        let alloc = b.alloc(ty, dynamic, op);
        if let Some(c) = copy {
            b.memcpy(c, alloc, op);
        }
        b.replace(op, &[alloc]);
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

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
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

    fn buffer_type(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId, _: &mut Vec<ValueId>) -> Result<Type<'static>, String> {
        Ok(a.ssa().value(self.buffer).ty().owned())
    }

    fn bufferize(&self, _: OpId, _: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
        Ok(())
    }
}
