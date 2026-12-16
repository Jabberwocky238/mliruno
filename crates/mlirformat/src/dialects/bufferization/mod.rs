//! bufferization 方言：张量与缓冲（memref）之间的桥（one-shot bufferize 的基础）。注册哪些 op 由使用者负责：
//! `BufferizationDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, Type, ValueId};

use crate::mlir;
#[allow(unused_imports)]
use constraints::MaterializeInDestination;

#[mlir::dialect("bufferization")]
pub struct BufferizationDialect;

impl BufferizationDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Bufferization)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AllocTensorOp>();
        d.register_op::<CloneOp>();
        d.register_op::<DeallocOp>();
        d.register_op::<DeallocTensorOp>();
        d.register_op::<MaterializeInDestinationOp>();
        d.register_op::<ToBufferOp>();
        d.register_op::<ToTensorOp>();
        d
    }
}

mod constraints;
mod alloc_tensor;
mod clone;
mod dealloc;
mod dealloc_tensor;
mod materialize_in_destination;
mod to_buffer;
mod to_tensor;

pub use alloc_tensor::AllocTensorOp;
pub use clone::CloneOp;
pub use dealloc::DeallocOp;
pub use dealloc_tensor::DeallocTensorOp;
pub use materialize_in_destination::MaterializeInDestinationOp;
pub use to_buffer::ToBufferOp;
pub use to_tensor::ToTensorOp;

#[cfg(test)]
mod test_verify;
