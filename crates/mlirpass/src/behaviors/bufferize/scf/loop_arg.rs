//! 循环迭代参数的缓冲区类型（上游 `computeLoopRegionIterArgBufferType`）：要与初值、终结符送回的值的缓冲区类型一致。

use crate::BufferizeError;
use alloc::vec::Vec;

use mlircontext::{Ty, TypeData, ValueId, Context};
use mlirformat::Shaped;

use crate::behaviors::bufferize::BufferAnalysis;

/// 一个循环迭代参数：块参数、初值、终结符送回的值
pub(super) struct LoopArg {
    pub(super) arg: ValueId,
    pub(super) init: ValueId,
    pub(super) yielded: ValueId,
}

impl LoopArg {
    /// 终结符送回的值的缓冲区类型：终结符已缓冲化（值是 memref）时就是它的类型
    pub(super) fn yielded_type(ctx: &Context, a: &BufferAnalysis<'_, '_>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let ty = a.ssa().value(v).ty();
        if Shaped::memref(ty, ctx).is_some() { Ok(ty) } else { a.buffer_type_in(ctx, v, stack) }
    }

    /// 初值与送回值的缓冲区类型相同时取它，否则取全动态布局；迭代参数已在求两次时取初值的，免得绕圈
    pub(super) fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, '_>, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let init = a.buffer_type_in(ctx, self.init, stack)?;
        if stack.iter().filter(|&&v| v == self.arg).count() >= 2 {
            return Ok(init);
        }
        let yielded = Self::yielded_type(ctx, a, self.yielded, stack)?;
        if init == yielded {
            return Ok(yielded);
        }
        BufferAnalysis::reconcile(ctx, &init, &yielded).ok_or_else(|| BufferizeError::from("init_arg and yielded value bufferize to incompatible buffer types"))
    }
}
