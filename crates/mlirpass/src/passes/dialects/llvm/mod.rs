//! llvm 方言专属的 pass：中端优化（SPEC 12.3）

mod add_comdats;
mod const_copy_elim;
mod constraint_elim;
mod di_scope;
mod div_const;
mod float_pool;
mod export_prep;
mod gvn;
mod indvars;
mod instcombine;
mod licm;
mod loop_rotate;
mod range_split;
mod loop_unroll;

mod memory;
mod remat_constants;
mod stack_coloring;
mod simplify_cfg;
mod sroa;
mod switch_table;
#[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
mod loop_vectorize;
#[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
mod slp_vectorize;
mod tail_call_elim;
mod vec_build;

use mlircontext::{OpId, StaticSingleAssignment};

/// 去掉 op 的这几个可选字段（没有的不管）：挪动或复制后不再成立的标记
fn drop_props(ssa: &mut StaticSingleAssignment<'_>, o: OpId, names: &[&str]) {
    let (d, ctx) = (ssa.op(o).data(), ssa.ctx());
    let ks: alloc::vec::Vec<usize> = names.iter().filter_map(|k| d.prop_index(ctx, k)).filter(|&k| d.props().get(k).is_some_and(|p| p.is_some())).collect();
    if !ks.is_empty() {
        ssa.op_mut(o).edit(|n, _| ks.iter().for_each(|&k| n.props_mut()[k] = None));
    }
}

/// 读挪到（或复制到）原本不一定执行的地方：读出来的指针不再保证非空（`dereferenceable`），去掉（同 LLVM 投机执行时的
/// `dropUBImplyingAttrsAndMetadata`）；留着的话与别处不带标记的读合并后，那边合法的判空会被折掉
fn speculated_load(ssa: &mut StaticSingleAssignment<'_>, o: OpId) {
    drop_props(ssa, o, &["dereferenceable"]);
}

pub use add_comdats::AddComdats;
pub use const_copy_elim::ConstantCopyElim;
pub use constraint_elim::ConstraintElimination;
pub use di_scope::DiScopeForLlvmFunc;
pub use div_const::DivByConstant;
pub use float_pool::{FloatConstantPool, PoolTarget};
pub use export_prep::{LegalizeForExport, UseDefaultVisibility};
pub use gvn::GlobalValueNumbering;
pub use indvars::IndVarSimplify;
pub use instcombine::InstCombine;
pub use licm::LoopHoist;
pub use loop_rotate::LoopRotate;
pub use range_split::RangeCheckSplit;
mod loop_unswitch;
pub use loop_unswitch::LoopUnswitch;
mod reassociate;
pub use reassociate::Reassociate;
mod function_attrs;
pub use function_attrs::FunctionAttrs;
mod jump_threading;
pub use jump_threading::JumpThreading;
pub use loop_unroll::LoopUnroll;
pub use remat_constants::RematerializeConstants;
pub use stack_coloring::StackColoring;
pub use sroa::ScalarReplacementOfAggregates;
pub use switch_table::SwitchToTable;
#[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
pub use loop_vectorize::LoopVectorize;
#[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
pub use slp_vectorize::SlpVectorize;
pub use tail_call_elim::TailCallElim;
