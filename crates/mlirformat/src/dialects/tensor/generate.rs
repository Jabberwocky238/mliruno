#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.generate`: Creates a dynamically sized tensor from elements
///
/// This operation creates a dynamically sized tensor with elements of any type.
/// It expects one index operand per dynamic extent of the result tensor.
///
/// The body region defines the tensor's elements. It takes index operands as
/// its region arguments that span the index space. The element at the given
/// position is yielded with the `yield` operation (see `YieldOp`). There is
/// no defined ordering to the invocations of the body. It is conceptually
/// a "parallel map" operation.
///
/// Example:
///
/// ```mlir
///   %tnsr = tensor.generate %m, %n {
///   ^bb0(%i : index, %j : index, %k : index):
///     ...
///     yield %elem : f32
///   } : tensor<?x3x?f32>
/// ```
#[mlir::op("tensor.generate", asm_name = "generated", format = "$dynamicExtents $body attr-dict `:` type($result)", results(result), traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = YieldOp), kinds(results = [K::Tensor]))]
pub struct GenerateOp<'a> {
    #[slot(dynamic_extents_ty, name = "dynamicExtents")]
    pub dynamic_extents: Vec<ValueId>,
    pub body: RegionId,
    #[dtype(is = index)]
    pub dynamic_extents_ty: Type<'a>,
    pub result: Type<'a>,
}
