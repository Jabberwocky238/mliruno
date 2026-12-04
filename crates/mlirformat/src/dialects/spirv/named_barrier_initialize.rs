#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.NamedBarrierInitialize`: Initialize a named barrier with a subgroup count.
///
/// Declare a new named-barrier object.
///
/// Result Type must be the type OpTypeNamedBarrier.
///
/// Subgroup Count must be a 32-bit integer type scalar representing the
/// number of subgroups that must reach the current point of execution.
///
/// Capability: NamedBarrier
///
/// Missing before version 1.1.
///
/// #### Example:
///
/// ```mlir
/// %nb = spirv.NamedBarrierInitialize %subgroup_count : i32 -> !spirv.named_barrier
/// ```
#[mlir::op("spirv.NamedBarrierInitialize", format = "$subgroup_count attr-dict `:` type($subgroup_count) `->` type($result)", results(result), kinds(operands = [K::Integer]))]
pub struct NamedBarrierInitializeOp<'a> {
    #[slot(subgroup_count_ty)]
    pub subgroup_count: ValueId,
    #[dtype(is = i32)]
    pub subgroup_count_ty: Type<'a>,
    pub result: Type<'a>,
}
