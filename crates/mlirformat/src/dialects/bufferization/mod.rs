//! bufferization 方言：张量与缓冲（memref）之间的桥（one-shot bufferize 的基础）。注册哪些 op 由使用者负责：
//! `BufferizationDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Type, ValueId};

use crate::mlir;

#[mlir::dialect("bufferization")]
pub struct BufferizationDialect;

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
