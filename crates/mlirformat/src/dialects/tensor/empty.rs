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
#[mlir::op(
    "tensor.empty",
    format = "`(`$dynamicSizes`)` attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Tensor]),
    types(
        "dynamicSizes" = Tp::Index,
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct EmptyOp<'a> {
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept empty_accept_0 {
            input: r#"func.func @tensor.empty() -> tensor<5xf32> {
  %0 = tensor.empty() : tensor<5xf32>
  return %0 : tensor<5xf32>
}
"#,
            custom: r#"module {
  func.func @tensor.empty() -> tensor<5xf32> {
    %0 = tensor.empty() : tensor<5xf32>
    return %0 : tensor<5xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<5xf32>, sym_name = "tensor.empty"}> ({
    %0 = "tensor.empty"() : () -> tensor<5xf32>
    "func.return"(%0) : (tensor<5xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept empty_accept_1 {
            input: r#"func.func @empty(%sz: index) -> tensor<5x?x6xf32> {
  %0 = tensor.empty(%sz) : tensor<5x?x6xf32>
  return %0 : tensor<5x?x6xf32>
}
"#,
            custom: r#"module {
  func.func @empty(%arg0: index) -> tensor<5x?x6xf32> {
    %0 = tensor.empty(%arg0) : tensor<5x?x6xf32>
    return %0 : tensor<5x?x6xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> tensor<5x?x6xf32>, sym_name = "empty"}> ({
  ^bb0(%arg0: index):
    %0 = "tensor.empty"(%arg0) : (index) -> tensor<5x?x6xf32>
    "func.return"(%0) : (tensor<5x?x6xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept empty_accept_2 {
            input: r#"func.func @main() {
  %c4 = arith.constant 4 : index
  %tensor = tensor.empty() : tensor<1xf32>

  %dim = tensor.dim %tensor, %c4 : tensor<1xf32>

  return
}
"#,
            custom: r#"module {
  func.func @main() {
    %c4 = arith.constant 4 : index
    %0 = tensor.empty() : tensor<1xf32>
    %dim = tensor.dim %0, %c4 : tensor<1xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 4 : index}> : () -> index
    %1 = "tensor.empty"() : () -> tensor<1xf32>
    %2 = "tensor.dim"(%1, %0) : (tensor<1xf32>, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
