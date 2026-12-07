//! 通用变换（不属于某个方言）

mod aarch64_regalloc;
mod affine_expand_index;
mod affine_licm;
mod affine_fold_alias;
mod affine_vectorize;
mod canonicalize;
mod cse;
mod dce;
mod dominance;
mod inline;
mod licm;
mod linalg_fold_elementwise;
mod linalg_fuse;
mod linalg_generalize;
mod linalg_inline_scalar;
mod linalg_morph;
mod sccp;
mod mem2reg;
mod regalloc;
mod regalloc_prog;
mod riscv_regalloc;
mod simplify_regions;
mod symbol_dce;
#[cfg(test)]
mod test_simplify_regions;

pub use aarch64_regalloc::Aarch64RegAlloc;
pub use canonicalize::Canonicalize;
pub use cse::CommonSubexpressionElimination;
pub use dce::DeadCodeElimination;
pub use inline::{Inline, InlineTable, OpRule};
pub use licm::LoopInvariantCodeMotion;
pub use linalg_fold_elementwise::LinalgFoldIntoElementwise;
pub use affine_expand_index::AffineExpandIndexOps;
pub use affine_licm::AffineLoopInvariantCodeMotion;
pub use affine_fold_alias::AffineFoldMemRefAliasOps;
pub use affine_vectorize::AffineVectorize;
pub use linalg_fuse::LinalgFuseElementwise;
pub use linalg_generalize::{GeneralizeTable, LinalgGeneralize};
pub use linalg_inline_scalar::LinalgInlineScalarOperands;
pub use linalg_morph::{LinalgMorph, MorphDirections};
pub use sccp::Sccp;
pub use mem2reg::Mem2Reg;
pub use riscv_regalloc::RiscvRegAlloc;
pub use simplify_regions::RegionSimplify;
pub use symbol_dce::SymbolDce;
