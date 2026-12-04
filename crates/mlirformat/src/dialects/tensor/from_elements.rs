#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.from_elements`: tensor from elements operation.
///
/// Create a N-D tensor from a range of same-type arguments. The number of
/// provided `elements` should equal to the number of the elements in the
/// result type. The `elements` correspond to a flattened tensor.
///
/// Example:
///
/// ```mlir
/// tensor.from_elements %a, %b, %c, %d, %e, %f :  tensor<2x3xindex>
/// ```
///
/// will result in a tensor
///
/// [[%a, %b, %c]
///  [%d, %e, %f]]
#[mlir::op("tensor.from_elements", asm_name = "from_elements", format = "$elements attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Tensor]))]
pub struct FromElementsOp<'a> {
    #[slot(elements_ty)]
    pub elements: Vec<ValueId>,
    #[dtype(el = result)]
    pub elements_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
