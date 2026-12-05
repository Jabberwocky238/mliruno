#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.cast`: tensor cast operation
///
/// Convert a tensor from one type to an equivalent type without changing any
/// data elements. The source and destination types must both be tensor types
/// with the same element type. If both are ranked, then the rank should be the
/// same and static dimensions should match. The operation is invalid if
/// converting to a mismatching constant dimension.
///
/// Example:
///
/// ```mlir
/// // Convert from unknown rank to rank 2 with unknown dimension sizes.
/// %2 = tensor.cast %1 : tensor<*xf32> to tensor<?x?xf32>
///
/// // Convert to a type with more known dimensions.
/// %3 = tensor.cast %2 : tensor<?x?xf32> to tensor<4x?xf32>
///
/// // Discard static dimension and rank information.
/// %4 = tensor.cast %3 : tensor<4x?xf32> to tensor<?x?xf32>
/// %5 = tensor.cast %4 : tensor<?x?xf32> to tensor<*xf32>
/// ```
#[mlir::op(
    "tensor.cast",
    asm_name = "cast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    results(dest),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    ),
    types(
        "source" = Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dest" = Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct CastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for CastOp<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_shaped(inputs, outputs, mlircontext::ShapedKind::Tensor, false)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cast_accept_0 {
            input: r#"func.func @tensor.cast(%arg0: tensor<?xindex>) -> tensor<2xindex> {
  %0 = tensor.cast %arg0 : tensor<?xindex> to tensor<2xindex>
  return %0 : tensor<2xindex>
}
"#,
            custom: r#"module {
  func.func @tensor.cast(%arg0: tensor<?xindex>) -> tensor<2xindex> {
    %cast = tensor.cast %arg0 : tensor<?xindex> to tensor<2xindex>
    return %cast : tensor<2xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<2xindex>, sym_name = "tensor.cast"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "tensor.cast"(%arg0) : (tensor<?xindex>) -> tensor<2xindex>
    "func.return"(%0) : (tensor<2xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cast_accept_1 {
            input: r#"func.func @tensor.cast_to_unranked(%arg0: tensor<2xf32>) -> tensor<*xf32> {
  %0 = tensor.cast %arg0 : tensor<2xf32> to tensor<*xf32>
  return %0 : tensor<*xf32>
}
"#,
            custom: r#"module {
  func.func @tensor.cast_to_unranked(%arg0: tensor<2xf32>) -> tensor<*xf32> {
    %cast = tensor.cast %arg0 : tensor<2xf32> to tensor<*xf32>
    return %cast : tensor<*xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2xf32>) -> tensor<*xf32>, sym_name = "tensor.cast_to_unranked"}> ({
  ^bb0(%arg0: tensor<2xf32>):
    %0 = "tensor.cast"(%arg0) : (tensor<2xf32>) -> tensor<*xf32>
    "func.return"(%0) : (tensor<*xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cast_accept_2 {
            input: r#"func.func @tensor.cast_from_unranked(%arg0: tensor<*xf32>) -> tensor<2xf32> {
  %0 = tensor.cast %arg0 : tensor<*xf32> to tensor<2xf32>
  return %0 : tensor<2xf32>
}
"#,
            custom: r#"module {
  func.func @tensor.cast_from_unranked(%arg0: tensor<*xf32>) -> tensor<2xf32> {
    %cast = tensor.cast %arg0 : tensor<*xf32> to tensor<2xf32>
    return %cast : tensor<2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>) -> tensor<2xf32>, sym_name = "tensor.cast_from_unranked"}> ({
  ^bb0(%arg0: tensor<*xf32>):
    %0 = "tensor.cast"(%arg0) : (tensor<*xf32>) -> tensor<2xf32>
    "func.return"(%0) : (tensor<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
