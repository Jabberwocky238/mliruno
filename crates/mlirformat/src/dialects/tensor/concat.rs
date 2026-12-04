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
#[mlir::op(
    "tensor.concat",
    asm_name = "concat",
    format = "`dim` `(` $dim `)` $inputs attr-dict `:` functional-type($inputs, $result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("dim" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(results = [K::Tensor]),
    types(
        "inputs" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    verifier
)]
pub struct ConcatOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[attr(int = "i64")]
    pub dim: Attribute<'a>,
    pub inputs_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for ConcatOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if v.ssa().operands(op).is_empty() {
                return {
                    Err("requires at least one input".into())
                };
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept concat_accept_0 {
            input: r#"func.func @tensor.concat(%f: tensor<8xf32>) -> tensor<16xf32> {
  %t = tensor.concat dim(0) %f, %f : (tensor<8xf32>, tensor<8xf32>) -> tensor<16xf32>
  return %t : tensor<16xf32>
}
"#,
            custom: r#"module {
  func.func @tensor.concat(%arg0: tensor<8xf32>) -> tensor<16xf32> {
    %concat = tensor.concat dim(0) %arg0, %arg0 : (tensor<8xf32>, tensor<8xf32>) -> tensor<16xf32>
    return %concat : tensor<16xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<8xf32>) -> tensor<16xf32>, sym_name = "tensor.concat"}> ({
  ^bb0(%arg0: tensor<8xf32>):
    %0 = "tensor.concat"(%arg0, %arg0) <{dim = 0 : i64}> : (tensor<8xf32>, tensor<8xf32>) -> tensor<16xf32>
    "func.return"(%0) : (tensor<16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept concat_accept_1 {
            input: r#"func.func @tensor.concat_dynamic(%f: tensor<8x?xf32>, %g: tensor<8x?xf32>) -> tensor<8x?xf32> {
  %t = tensor.concat dim(1) %f, %g : (tensor<8x?xf32>, tensor<8x?xf32>) -> tensor<8x?xf32>
  return %t : tensor<8x?xf32>
}
"#,
            custom: r#"module {
  func.func @tensor.concat_dynamic(%arg0: tensor<8x?xf32>, %arg1: tensor<8x?xf32>) -> tensor<8x?xf32> {
    %concat = tensor.concat dim(1) %arg0, %arg1 : (tensor<8x?xf32>, tensor<8x?xf32>) -> tensor<8x?xf32>
    return %concat : tensor<8x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<8x?xf32>, tensor<8x?xf32>) -> tensor<8x?xf32>, sym_name = "tensor.concat_dynamic"}> ({
  ^bb0(%arg0: tensor<8x?xf32>, %arg1: tensor<8x?xf32>):
    %0 = "tensor.concat"(%arg0, %arg1) <{dim = 1 : i64}> : (tensor<8x?xf32>, tensor<8x?xf32>) -> tensor<8x?xf32>
    "func.return"(%0) : (tensor<8x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept concat_accept_2 {
            input: r#"func.func @tensor.concat_different_shapes(%f: tensor<8x4xf32>, %g: tensor<8x5xf32>) -> tensor<8x9xf32> {
  %t = tensor.concat dim(1) %f, %g : (tensor<8x4xf32>, tensor<8x5xf32>) -> tensor<8x9xf32>
  return %t : tensor<8x9xf32>
}
"#,
            custom: r#"module {
  func.func @tensor.concat_different_shapes(%arg0: tensor<8x4xf32>, %arg1: tensor<8x5xf32>) -> tensor<8x9xf32> {
    %concat = tensor.concat dim(1) %arg0, %arg1 : (tensor<8x4xf32>, tensor<8x5xf32>) -> tensor<8x9xf32>
    return %concat : tensor<8x9xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<8x4xf32>, tensor<8x5xf32>) -> tensor<8x9xf32>, sym_name = "tensor.concat_different_shapes"}> ({
  ^bb0(%arg0: tensor<8x4xf32>, %arg1: tensor<8x5xf32>):
    %0 = "tensor.concat"(%arg0, %arg1) <{dim = 1 : i64}> : (tensor<8x4xf32>, tensor<8x5xf32>) -> tensor<8x9xf32>
    "func.return"(%0) : (tensor<8x9xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify concat_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<8xf32>) -> tensor<16xf32>, sym_name = "tensor.concat"}> ({
  ^bb0(%arg0: tensor<8xf32>):
    %0 = "tensor.concat"() <{dim = 0 : i64}> : () -> tensor<16xf32>
    "func.return"(%0) : (tensor<16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'tensor.concat' op requires at least one input"#,
        }
    }
}
