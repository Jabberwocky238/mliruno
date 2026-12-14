//! llvm 方言专属的 pass：中端优化（SPEC 12.3）

mod add_comdats;
mod const_copy_elim;
mod constraint_elim;
mod di_scope;
mod div_const;
mod export_prep;
mod gvn;
mod indvars;
mod instcombine;
mod licm;
mod loop_rotate;
mod loop_unroll;
mod loops;
mod memory;
mod remat_constants;
mod simplify_cfg;
mod sroa;
mod switch_table;
mod tail_call_elim;

pub use add_comdats::AddComdats;
pub use const_copy_elim::ConstantCopyElim;
pub use constraint_elim::ConstraintElimination;
pub use di_scope::DiScopeForLlvmFunc;
pub use div_const::DivByConstant;
pub use export_prep::{LegalizeForExport, UseDefaultVisibility};
pub use gvn::GlobalValueNumbering;
pub use indvars::IndVarSimplify;
pub use instcombine::InstCombine;
pub use licm::LoopHoist;
pub use loop_rotate::LoopRotate;
pub use loop_unroll::LoopUnroll;
pub use remat_constants::RematerializeConstants;
pub use sroa::ScalarReplacementOfAggregates;
pub use switch_table::SwitchToTable;
pub use tail_call_elim::TailCallElim;
