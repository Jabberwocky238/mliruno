#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.initialize_named_barrier`: Initialize a named barrier with a member count.
///
/// Initializes a named barrier object with the given number of participating
/// members (subgroups) and returns a handle to it. All members that will
/// synchronize on this barrier must be accounted for in the count.
///
/// ```mlir
/// %nb = gpu.initialize_named_barrier %num_members : i32 -> !gpu.named_barrier
/// ```
#[mlir::op("gpu.initialize_named_barrier", format = "$member_count attr-dict `:` type($member_count) `->` type($result)", results(result), effects(alloc(op)), kinds(operands = [K::Integer]))]
pub struct InitializeNamedBarrierOp<'a> {
    #[slot(member_count_ty)]
    pub member_count: ValueId,
    #[dtype(is = i32)]
    pub member_count_ty: Type<'a>,
    pub result: Type<'a>,
}
