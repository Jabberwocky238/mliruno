#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.concat`: tensor concatenation operation
///
/// The "concat" operation constructs a tensor out of a variadic list of input
/// tensors, concatenated along a static dimension number. All inputs and the
/// result type must share the same rank.
///
/// `dim` specifies the dimension along which to concatenate. The size of the
/// concatenated dimension in the result must be equal to the sum of the sizes
/// of the inputs along that dimension. All other dimensions in both the inputs
/// and result must be the same size.
///
/// Example:
///
/// ```mlir
/// %0 = tensor.concat dim(0) %0, %1, %2 :
///     (tensor<3x6xf32>, tensor<3x6xf32>, tensor<1x6xf32) -> tensor<7x6xf32>
///
/// // Dynamic + dynamic -> static
/// %0 = tensor.concat dim(1) %0, %1, %2 :
///     (tensor<3x?xf32>, tensor<3x2xf32>, tensor<3x?xf32) -> tensor<3x10xf32>
/// ```
#[mlir::op("tensor.concat", asm_name = "concat", format = "`dim` `(` $dim `)` $inputs attr-dict `:` functional-type($inputs, $result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("dim" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }), kinds(results = [K::Tensor]))]
pub struct ConcatOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[attr(int = "i64")]
    pub dim: Attribute<'a>,
    pub inputs_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
