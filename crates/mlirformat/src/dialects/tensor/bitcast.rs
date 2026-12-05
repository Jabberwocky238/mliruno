#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from tensor.gen.rs ----

/// `tensor.bitcast`: tensor bitcast operation
///
/// Bitcast a tensor from one type to another type of equivalent element width.
/// If both are ranked, then the rank should be the same and static dimensions
/// should match.
///
/// Example:
///
/// ```mlir
/// // Bitcast from unsigned to signed or signless integer.
/// %2 = tensor.bitcast %1 : tensor<4xui32> to tensor<4xi32>
/// ```
#[mlir::op(
    "tensor.bitcast",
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
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    None,
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    None,
                    Some(Sign::Signed)
                ),
                Tp::AnyFloat
            ]))
        ]),
        "dest" = Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    None,
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    None,
                    Some(Sign::Signed)
                ),
                Tp::AnyFloat
            ]))
        ])
    )
)]
pub struct BitcastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for BitcastOp<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_one_to_one(inputs, outputs).is_some_and(|(a, b)| matches!((a, b), (Type::Shaped(x), Type::Shaped(y)) if x.shape == y.shape) && a.bit_width().is_some() && a.bit_width() == b.bit_width())
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bitcast_accept_0 {
            input: r#"func.func @tensor_bitcast_chain_ok(%input: tensor<2xi32>) -> tensor<2xf32> {
  %0 = tensor.bitcast %input : tensor<2xi32> to tensor<2xui32>
  %1 = tensor.bitcast %0 : tensor<2xui32> to tensor<2xf32>
  return %1 : tensor<2xf32>
}
"#,
            custom: r#"module {
  func.func @tensor_bitcast_chain_ok(%arg0: tensor<2xi32>) -> tensor<2xf32> {
    %0 = tensor.bitcast %arg0 : tensor<2xi32> to tensor<2xui32>
    %1 = tensor.bitcast %0 : tensor<2xui32> to tensor<2xf32>
    return %1 : tensor<2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2xi32>) -> tensor<2xf32>, sym_name = "tensor_bitcast_chain_ok"}> ({
  ^bb0(%arg0: tensor<2xi32>):
    %0 = "tensor.bitcast"(%arg0) : (tensor<2xi32>) -> tensor<2xui32>
    %1 = "tensor.bitcast"(%0) : (tensor<2xui32>) -> tensor<2xf32>
    "func.return"(%1) : (tensor<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitcast_accept_1 {
            input: r#"func.func @tensor_bitcast_chain_nop(%input: tensor<4xi32>) -> tensor<4xi32> {
  %0 = tensor.bitcast %input : tensor<4xi32> to tensor<4xui32>
  %1 = tensor.bitcast %0 : tensor<4xui32> to tensor<4xi32>
  return %1 : tensor<4xi32>
}
"#,
            custom: r#"module {
  func.func @tensor_bitcast_chain_nop(%arg0: tensor<4xi32>) -> tensor<4xi32> {
    %0 = tensor.bitcast %arg0 : tensor<4xi32> to tensor<4xui32>
    %1 = tensor.bitcast %0 : tensor<4xui32> to tensor<4xi32>
    return %1 : tensor<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4xi32>) -> tensor<4xi32>, sym_name = "tensor_bitcast_chain_nop"}> ({
  ^bb0(%arg0: tensor<4xi32>):
    %0 = "tensor.bitcast"(%arg0) : (tensor<4xi32>) -> tensor<4xui32>
    %1 = "tensor.bitcast"(%0) : (tensor<4xui32>) -> tensor<4xi32>
    "func.return"(%1) : (tensor<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
