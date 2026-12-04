//! LLVM 部分：llvm 方言及其优化与降级。
//!
//! The LLVM type converter, `convert-to-llvm` and every lowering into the llvm dialect (and nvvm,
//! rocdl, xevm), on top of mlirpass; and from the llvm dialect, CPU machine code ([`codegen`]:
//! upstream LLVM's `CodeGen` and `Target/*`). Its passes register with [`add_passes`]; [`passes`]
//! is mlirpass's and these.

#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

// What the code here and the macros' `crate::` paths name: mlirpass's IR, rewriting and passes.
#[allow(unused_imports)]
use mlirpass::*;
// The ids of the IR, mlirformat's.
#[allow(unused_imports)]
use mlirformat::{BlockId, OpId, RegionId, ValueId};

pub mod codegen;
pub mod intrinsics;
pub mod ir;
mod passes;
mod patterns;
mod plugin;
#[path = "registry.gen.rs"]
mod registry;
mod targets;
mod transform;

pub use codegen::*;
// Empty when no dialect the crate lowers is on.
#[allow(unused_imports)]
pub use passes::*;
#[allow(unused_imports)]
pub use patterns::*;
pub use plugin::{Plugin, Registry};
pub use registry::{add_passes, passes};
pub use targets::*;
pub use transform::{implement, interfaces};

/// The extension traits the lowerings into llvm call on mlirpass's rewriters.
pub mod prelude {
    #[cfg(feature = "dialect.gpu")]
    pub use crate::GpuIndexBuild;
    pub use crate::{LlvmLibcalls, LlvmPatterns, LlvmSignatures, LlvmTypes, LlvmValues, MemrefDescAccess, MemrefDescBuild};
}
