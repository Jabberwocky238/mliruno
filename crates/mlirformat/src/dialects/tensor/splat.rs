#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.splat`: tensor splat or broadcast operation
///
/// Broadcast the operand to all elements of the result tensor.
///
/// An additional argument of type `index` must be provided for each dynamic
/// dimension present in the result type.
///
/// Example for a statically shaped tensor:
///
/// ```mlir
/// %s = arith.constant 1.0 : f32
/// %t = tensor.splat %s : tensor<8x16xf32>
/// ```
///
/// Example for a tensor containing dynamic dimensions:
///
/// ```mlir
/// // Broadcasts %s to a 3D dynamically shaped tensor, with %m and %n binding
/// // to dimensions 0 and 2 of the resulting tensor, respectively.
/// %m = arith.constant 10 : index
/// %n = arith.constant 30 : index
/// %t = tensor.splat %s[%m, %n] : tensor<?x20x?xf32>
/// ```
#[mlir::op("tensor.splat", asm_name = "splat", format = "$input (`[` $dynamicSizes^ `]`)? attr-dict `:` type($aggregate)", results(aggregate), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Tensor]))]
pub struct SplatOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[dtype(el = aggregate)]
    pub input_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    pub aggregate: Type<'a>,
}
