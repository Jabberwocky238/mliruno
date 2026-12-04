#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.extract_value`: Extracts a value from a sparse tensor using an iterator.
///
/// The `sparse_tensor.extract_value` operation extracts the value
/// pointed to by a sparse iterator from a sparse tensor.
///
/// Example:
///
/// ```mlir
/// %val = sparse_tensor.extract_value %sp at %it
///      : tensor<?x?xf32, #CSR>, !sparse_tensor.iterator<#CSR, lvl = 1>
/// ```
#[mlir::op(
    "sparse_tensor.extract_value",
    format = "$tensor `at` $iterator attr-dict `:` type($tensor)`,` qualified(type($iterator))",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Tensor,
        K::Any
    ]),
    types(
        "tensor" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "iterator" = Tp::Dialect("sparse_tensor.iterator"),
        "result" = Tp::Not(&Tp::Token)
    ),
    matches("result type matches element type of tensor" = With(
        "tensor",
        "result",
        Xf::Elem
    ))
)]
pub struct ExtractValOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(iterator_ty)]
    pub iterator: ValueId,
    pub tensor_ty: Type<'a>,
    #[dtype(strip = "sparse_tensor.iterator")]
    pub iterator_ty: Type<'a>,
    #[dtype(el = tensor_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extract_value_accept_0 {
            input: r#"#COO = #sparse_tensor.encoding<{
  map = (i, j) -> (
    i : compressed(nonunique),
    j : singleton(soa)
  )
}>

func.func @sparse_extract_value(%sp : tensor<4x8xf32, #COO>, %it1 : !sparse_tensor.iterator<#COO, lvls = 1>) -> f32 {
  %f = sparse_tensor.extract_value %sp at %it1 : tensor<4x8xf32, #COO>, !sparse_tensor.iterator<#COO, lvls = 1>
  return %f : f32
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
module {
  func.func @sparse_extract_value(%arg0: tensor<4x8xf32, #sparse>, %arg1: !sparse_tensor.iterator<#sparse, lvls = 1>) -> f32 {
    %0 = sparse_tensor.extract_value %arg0 at %arg1 : tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 1>
    return %0 : f32
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 1>) -> f32, sym_name = "sparse_extract_value"}> ({
  ^bb0(%arg0: tensor<4x8xf32, #sparse>, %arg1: !sparse_tensor.iterator<#sparse, lvls = 1>):
    %0 = "sparse_tensor.extract_value"(%arg0, %arg1) : (tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 1>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
