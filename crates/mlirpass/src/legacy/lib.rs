#![no_std]

extern crate alloc;
// The macros' paths (`::mlirpass::Run`) name this crate from inside it as from a crate using it.
extern crate self as mlirpass;
#[cfg(feature = "std")]
extern crate std;

use mlirformat::{BlockId, OpId, RegionId, ValueId};

mod aliases;
#[cfg(feature = "dialect.bufferization")]
mod bufferize;
mod cfg_to_scf;
mod conversion;
mod convert;
mod asm_names;
mod calls;
mod control_flow;
mod diag;
mod dialect;
mod effects;
mod emit;
mod dialects;
mod ir;
mod layout;
#[cfg(feature = "dialect.llvm")]
mod llvm;
mod pass;
mod plugin;
#[path = "registry.gen.rs"]
mod registry;
mod passes;
mod patterns;
mod region;
mod rewrite;
mod subsets;
mod symbols;
mod transform;
mod typed;
mod view_like;
mod memory_space_casts;
mod casts;
mod int_range;

#[cfg(feature = "dialect.bufferization")]
pub use bufferize::*;
pub use cfg_to_scf::{transform_cfg_to_scf, At as CfgAt, CfgToScfInterface};
pub use conversion::*;
#[allow(unused_imports)]
pub use convert::*;
pub use diag::{Diagnostic, Note, Severity};
pub use emit::{escape, unescape, Emit, Target};

#[allow(unused_imports)]
pub use dialects::*;
pub use dialect::{BodyCx, Dialect, DialectInliner, InlineAll, Interfaces};
pub use ir::*;
pub use layout::*;
#[cfg(feature = "dialect.llvm")]
pub use llvm::*;
pub use pass::*;
pub use plugin::{Plugin, Registry};
// what a plugin's dialect builds its call and branch interfaces with
pub use calls::symbol_callee;
pub use int_range::{IntRanges, Ranges};
pub use control_flow::{case_successor, group_successor, predecessors_of, region_terminators, successor_block_argument};
pub use passes::*;
pub use transform::{BuildFn, PopulateFn, TransformDialect, TransformLowerings};
pub use patterns::*;
pub use region::*;
pub use rewrite::*;
pub use typed::*;

pub use mlirpass_macros::{blocks, ops, pass, patterns};

/// The extension traits the lowerings into spirv and emitc call on the rewriters.
pub mod prelude {
    #[cfg(all(feature = "dialect.arith", feature = "target.spirv"))]
    pub use crate::ArithSpirvBuild;
    #[cfg(all(feature = "dialect.memref", feature = "target.spirv"))]
    pub use crate::MemrefSpirvBuild;
    #[cfg(feature = "target.emitc")]
    pub use crate::EmitcBuild;
    #[cfg(feature = "target.spirv")]
    pub use crate::SpirvBuild;
    // the lowerings into llvm
    #[cfg(all(feature = "dialect.llvm", feature = "dialect.gpu"))]
    pub use crate::GpuIndexBuild;
    #[cfg(feature = "dialect.llvm")]
    pub use crate::{LlvmLibcalls, LlvmPatterns, LlvmSignatures, LlvmTypes, LlvmValues, MemrefDescAccess, MemrefDescBuild};
}
