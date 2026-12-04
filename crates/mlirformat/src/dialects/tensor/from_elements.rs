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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept from_elements_accept_0 {
            input: r#"func.func @tensor.from_elements_0d(%arg0: index) -> tensor<index> {
  %0 = tensor.from_elements %arg0 : tensor<index>
  return %0 : tensor<index>
}
"#,
            custom: r#"module {
  func.func @tensor.from_elements_0d(%arg0: index) -> tensor<index> {
    %from_elements = tensor.from_elements %arg0 : tensor<index>
    return %from_elements : tensor<index>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> tensor<index>, sym_name = "tensor.from_elements_0d"}> ({
  ^bb0(%arg0: index):
    %0 = "tensor.from_elements"(%arg0) : (index) -> tensor<index>
    "func.return"(%0) : (tensor<index>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept from_elements_accept_1 {
            input: r#"func.func @from_elements_with_poison() -> tensor<1xindex> {
  %0 = ub.poison : index
  %1 = tensor.from_elements %0 : tensor<1xindex>
  return %1 : tensor<1xindex>
}
"#,
            custom: r#"module {
  func.func @from_elements_with_poison() -> tensor<1xindex> {
    %0 = ub.poison : index
    %from_elements = tensor.from_elements %0 : tensor<1xindex>
    return %from_elements : tensor<1xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<1xindex>, sym_name = "from_elements_with_poison"}> ({
    %0 = "ub.poison"() <{value = #ub.poison}> : () -> index
    %1 = "tensor.from_elements"(%0) : (index) -> tensor<1xindex>
    "func.return"(%1) : (tensor<1xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept from_elements_accept_2 {
            input: r#"func.func @tensor.from_elements_1d(%arg0: index, %arg1: index) -> tensor<2xindex> {
  %0 = tensor.from_elements %arg0, %arg1 : tensor<2xindex>
  return %0 : tensor<2xindex>
}
"#,
            custom: r#"module {
  func.func @tensor.from_elements_1d(%arg0: index, %arg1: index) -> tensor<2xindex> {
    %from_elements = tensor.from_elements %arg0, %arg1 : tensor<2xindex>
    return %from_elements : tensor<2xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> tensor<2xindex>, sym_name = "tensor.from_elements_1d"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "tensor.from_elements"(%arg0, %arg1) : (index, index) -> tensor<2xindex>
    "func.return"(%0) : (tensor<2xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
