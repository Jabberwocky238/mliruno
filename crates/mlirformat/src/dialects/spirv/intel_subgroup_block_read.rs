#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.SubgroupBlockRead`: See extension SPV_INTEL_subgroups
///
/// Reads one or more components of Result data for each invocation in the
/// subgroup from the specified Ptr as a block operation.
///
/// The data is read strided, so the first value read is:
/// Ptr[ SubgroupLocalInvocationId ]
///
/// and the second value read is:
/// Ptr[ SubgroupLocalInvocationId + SubgroupMaxSize ]
/// etc.
///
/// Result Type may be a scalar or vector type, and its component type must be
/// equal to the type pointed to by Ptr.
///
/// The type of Ptr must be a pointer type, and must point to a scalar type.
///
/// <!-- End of AutoGen section -->
///
/// ```text
/// subgroup-block-read-INTEL-op ::= ssa-id `=` `spirv.INTEL.SubgroupBlockRead`
///                             storage-class ssa_use `:` spirv-element-type
/// ```
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.INTEL.SubgroupBlockRead "StorageBuffer" %ptr : i32
/// ```
#[mlir::op("spirv.INTEL.SubgroupBlockRead", format = "$ptr attr-dict `:` type($ptr) `->` type($value)", results(value))]
pub struct INTELSubgroupBlockReadOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub ptr_ty: Type<'a>,
    pub value: Type<'a>,
}
