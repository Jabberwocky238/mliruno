//! mpi 方言自己的结构约束（`MPIOps.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4）。报错同上游。

use alloc::string::String;

use mlircontext::{Context, MemRefType, OpId, ShapedType as _, ValueId};

use crate::{Constraint, SsaCfg};

/// `SameBufferElementType(sendbuf, recvbuf)`：两个缓冲区元素类型相同（`ReduceScatterBlockOp::verify`）
pub struct SameBufferElementType;

impl Constraint<(&ValueId, &ValueId)> for SameBufferElementType {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (send, recv): (&ValueId, &ValueId)) -> Result<(), String> {
        let (Ok(a), Ok(b)) = (MemRefType::try_from(ssa.value(*send).ty()), MemRefType::try_from(ssa.value(*recv).ty())) else { return Ok(()) };
        if a.elem() != b.elem() {
            return Err(String::from("sendbuf and recvbuf must have the same element type"));
        }
        Ok(())
    }
}
