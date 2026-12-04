#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.empty`: empty tensor operation
///
/// `tensor.empty` is an operation that defines a tensor of a particular shape.
/// The shape could be dynamic or static. The contents of the tensor are
/// unspecified and the only purpose of the op result is to materialize the
/// specified shape in IR and make it available to other transformations.
///
/// `tensor.empty` is useful in transformations that expect destination style
/// ops. I.e., ops that implement `DestinationStyleOpInterface`. Ops that are
/// not in destination style can be made compatible with such transformations
/// with a `tensor.empty` destination.
///
/// Note: This op can be lowered to a `bufferization.alloc_tensor`, at which
/// point it turns into an explicit buffer allocation.
#[mlir::op("tensor.empty", format = "`(`$dynamicSizes`)` attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Tensor]))]
pub struct EmptyOp<'a> {
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    pub result: Type<'a>,
}
