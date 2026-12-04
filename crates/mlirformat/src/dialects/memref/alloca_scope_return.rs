#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.alloca_scope.return`: terminator for alloca_scope operation
///
/// `memref.alloca_scope.return` operation returns zero or more SSA values
/// from the region within `memref.alloca_scope`. If no values are returned,
/// the return operation may be omitted. Otherwise, it has to be present
/// to indicate which values are going to be returned. For example:
///
/// ```mlir
/// memref.alloca_scope.return %value : f32
/// ```
#[mlir::op("memref.alloca_scope.return", format = "attr-dict ($results^ `:` type($results))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [crate::dialects::memref::AllocaScopeOp], IsTerminator, ReturnLike), effects())]
pub struct AllocaScopeReturnOp<'a> {
    #[slot(results_ty)]
    pub results: Vec<ValueId>,
    pub results_ty: Vec<Type<'a>>,
}
