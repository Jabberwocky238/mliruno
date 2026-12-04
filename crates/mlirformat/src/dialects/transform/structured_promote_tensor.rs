#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.structured.promote_tensor`: Request a tensor value to live in a specific memory space after bufferization
///
/// Requests that a tensor value lives in a specific memory space for its
/// lifetime. This is achieved by allocating a new tensor in the desired
/// memory space with `bufferization.alloc_tensor` and optionally materializing
/// the source value into that allocation with
/// `bufferization.materialize_in_destination`. All uses of the original value
/// are then redirected to the promoted value.
///
/// The generated code for promoting tensor value %0 resembles the following:
///
///   %1 = bufferization.alloc_tensor(<dynamic dims of %0>)
///        { memory_space = memory_space }
///   // Note: the materialization is omitted if %0 is never read and is only
///   // written into (i.e., it behaves as a result tensor).
///   %2 = bufferization.materialize_in_destination %0 in %1
///   // ...
///   <all users of %0 now use %2 instead>
///
/// Deallocation is not handled by this transform.
///
/// Return modes:
/// - Produces a silenceable failure if the given handle does not point to
///   tensor-typed values.
/// - Succeeds otherwise and returns a handle to the promoted value(s), i.e.,
///   the result of materialization if present and the allocation otherwise.
#[mlir::op("transform.structured.promote_tensor", format = "(`to` $memory_space^)? $tensor attr-dict `:` type($tensor)", results(promoted))]
pub struct PromoteTensorOp<'a> {
    #[slot(promoted)]
    pub tensor: ValueId,
    pub memory_space: Option<Attribute<'a>>,
    pub promoted: Type<'a>,
}
