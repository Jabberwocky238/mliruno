//! mlirpass's side of MLIR 23.1.5's `spirv` dialect: the folds of its ops and its canonicalization
//! patterns (one file per op, sharing `_canonicalize.rs`), its constants; `spirv-canonicalize-gl`

use mlircontext::Contains;
use mlirformat::spirv;

use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites};

mod _canonicalize;
mod canonicalize_gl;
mod rewrite_inserts;
mod unify_aliased_resource;
mod map_memref_storage_class;
mod webgpu_prepare;
mod lower_abi_attrs;
#[cfg(feature = "dialect.cf")]
mod cf_to_cf;
mod _layout;
mod _target;
mod _types;
mod decorate_composite_type_layout;
mod promote_to_replicated_constants;
mod access_chain;
mod bitcast;
mod bitwise_and;
mod bitwise_or;
mod bitwise_xor;
mod composite_extract;
mod constant;
mod i_add;
mod i_add_carry;
mod i_equal;
mod i_mul;
mod i_not_equal;
mod i_sub;
mod i_sub_borrow;
mod logical_and;
mod logical_equal;
mod logical_not;
mod logical_not_equal;
mod logical_or;
mod mlir_selection;
mod not;
mod s_div;
mod s_greater_than;
mod s_greater_than_equal;
mod s_less_than;
mod s_less_than_equal;
mod s_mod;
mod s_mul_extended;
mod s_negate;
mod s_rem;
mod r#select;
mod shift_left_logical;
mod shift_right_arithmetic;
mod shift_right_logical;
mod u_div;
mod u_greater_than;
mod u_greater_than_equal;
mod u_less_than;
mod u_less_than_equal;
mod u_mod;
mod u_mul_extended;

pub use canonicalize_gl::SpirvCanonicalizeGl;
pub use rewrite_inserts::SpirvRewriteInserts;
pub use unify_aliased_resource::SpirvUnifyAliasedResource;
pub use map_memref_storage_class::MapMemrefSpirvStorageClass;
pub use webgpu_prepare::SpirvWebgpuPrepare;
pub use lower_abi_attrs::SpirvLowerAbiAttrs;
#[cfg(feature = "dialect.cf")]
pub use cf_to_cf::ConvertSpirvCfToCf;
pub use decorate_composite_type_layout::DecorateSpirvCompositeTypeLayout;
pub use promote_to_replicated_constants::SpirvPromoteToReplicatedConstants;

pub(crate) use _target::TargetEnv;
pub(crate) use map_memref_storage_class::map_memref_storage;
pub(crate) use _types::{SpirvConfig, SpirvDefaults, SpirvEmulation, SpirvGpu, SpirvMemref, SpirvTypes};
use _canonicalize::{SpirvConstants, SpirvRegistry};

impl<'a, O: SpirvRegistry<'a> + Contains<spirv::FuncOp<'a>> + Contains<spirv::SelectionOp<'a>> + Contains<spirv::LoopOp<'a>> + Contains<spirv::KillOp<'a>> + Contains<spirv::ReturnOp<'a>> + Contains<spirv::ReturnValueOp<'a>> + Contains<spirv::BranchOp<'a>>> DialectRewrites<'a, O> for mlirformat::spirv::SpirvDialect<'a> {
    type Folds = (spirv::ConstantOp<'a>, (spirv::IAddOp<'a>, (spirv::IMulOp<'a>, (spirv::ISubOp<'a>, (spirv::SDivOp<'a>, (spirv::UDivOp<'a>, (spirv::SModOp<'a>, (spirv::SRemOp<'a>, (spirv::UModOp<'a>, (spirv::SNegateOp<'a>, (spirv::NotOp<'a>, (spirv::LogicalNotOp<'a>, (spirv::LogicalAndOp<'a>, (spirv::LogicalOrOp<'a>, (spirv::LogicalNotEqualOp<'a>, (spirv::INotEqualOp<'a>, (spirv::LogicalEqualOp<'a>, (spirv::IEqualOp<'a>, (spirv::SGreaterThanOp<'a>, (spirv::SGreaterThanEqualOp<'a>, (spirv::SLessThanOp<'a>, (spirv::SLessThanEqualOp<'a>, (spirv::UGreaterThanOp<'a>, (spirv::UGreaterThanEqualOp<'a>, (spirv::ULessThanOp<'a>, (spirv::ULessThanEqualOp<'a>, (spirv::SelectOp<'a>, (spirv::ShiftLeftLogicalOp<'a>, (spirv::ShiftRightArithmeticOp<'a>, (spirv::ShiftRightLogicalOp<'a>, (spirv::BitwiseAndOp<'a>, (spirv::BitwiseOrOp<'a>, (spirv::BitwiseXorOp<'a>, (spirv::BitcastOp<'a>, (spirv::CompositeExtractOp<'a>, ())))))))))))))))))))))))))))))))))));
    type Canonicalizations = BothPatterns<<spirv::AccessChainOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<spirv::IAddCarryOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<spirv::ISubBorrowOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<spirv::LogicalNotOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<spirv::SelectionOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<spirv::SMulExtendedOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<spirv::UModOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<spirv::UMulExtendedOp<'a> as Canonicalize<'a, O>>::Patterns, ()>>>>>>>>;
    type Constants = SpirvConstants;

    // upstream `SPIRVInlinerInterface`

    fn is_legal_to_inline_call(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::OpId, _: bool) -> bool {
        true
    }

    /// Into a `spirv.func`, `spirv.mlir.selection` or `spirv.mlir.loop`
    fn is_legal_to_inline_region(ssa: &mlircontext::SSA<'a, O>, dest: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        ssa.region_parent(dest).is_some_and(|d| ssa.is::<spirv::FuncOp<'a>>(d) || ssa.is::<spirv::SelectionOp<'a>>(d) || ssa.is::<spirv::LoopOp<'a>>(d))
    }

    /// Not a `spirv.Kill`, nor a selection or loop that returns
    fn is_legal_to_inline_op(ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        if ssa.is::<spirv::KillOp<'a>>(op) {
            return false;
        }
        if ssa.is::<spirv::SelectionOp<'a>>(op) || ssa.is::<spirv::LoopOp<'a>>(op) {
            let returns = ssa.regions(op).first().is_some_and(|r| ssa.blocks(*r).iter().any(|b| ssa.last_op(*b).is_some_and(|t| ssa.is::<spirv::ReturnOp<'a>>(t) || ssa.is::<spirv::ReturnValueOp<'a>>(t))));
            return !returns;
        }
        true
    }

    fn handle_terminator_block(rw: &mut crate::rewrite::Rewriter<'_, 'a, O>, op: mlircontext::OpId, new_dest: mlircontext::BlockId) {
        if !rw.ssa().is::<spirv::ReturnOp<'a>>(op) && !rw.ssa().is::<spirv::ReturnValueOp<'a>>(op) {
            return;
        }
        let target_operands = rw.ssa().operands(op).to_vec();
        let target_operands_ty = target_operands.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
        let loc = rw.ssa().loc(op).cloned();
        let parts = spirv::BranchOpParts { target_operands, target: new_dest, target_operands_ty };
        rw.replace_with(op, spirv::BranchOp::default(), spirv::BranchOp::state(parts, alloc::vec::Vec::new(), loc));
    }

    fn handle_terminator_values(rw: &mut crate::rewrite::Rewriter<'_, 'a, O>, op: mlircontext::OpId, values: &[mlircontext::ValueId]) {
        if !rw.ssa().is::<spirv::ReturnValueOp<'a>>(op) {
            return;
        }
        let returned = rw.ssa().operands(op).to_vec();
        for (v, r) in values.iter().zip(returned) {
            rw.replace_all_uses(*v, r);
        }
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::spirv::SpirvDialect {});
