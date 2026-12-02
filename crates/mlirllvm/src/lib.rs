//! LLVM 部分：llvm 方言及其优化与降级。
//!
//! The LLVM type converter, `convert-to-llvm` and every lowering into the llvm dialect (and nvvm,
//! rocdl, xevm), on top of mlirpass. Its passes register with [`add_passes`]; [`passes`] is
//! mlirpass's and these.

#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

// What the code here and the macros' `crate::` paths name: mlirpass's IR, rewriting and passes.
#[allow(unused_imports)]
use mlirpass::*;

mod passes;
mod patterns;
#[path = "registry.gen.rs"]
mod registry;
mod targets;

pub use mlirpass;
// Empty when no dialect the crate lowers is on.
#[allow(unused_imports)]
pub use passes::*;
#[allow(unused_imports)]
pub use patterns::*;
pub use registry::{add_passes, passes};
pub use targets::*;

/// The extension traits the lowerings into llvm call on mlirpass's rewriters, and mlirpass's.
pub mod prelude {
    #[allow(unused_imports, reason = "empty without spirv and emitc")]
    pub use mlirpass::prelude::*;
    #[cfg(feature = "dialect.gpu")]
    pub use crate::GpuIndexBuild;
    pub use crate::{LlvmLibcalls, LlvmPatterns, LlvmSignatures, LlvmTypes, LlvmValues, MemrefDescAccess, MemrefDescBuild};
}
