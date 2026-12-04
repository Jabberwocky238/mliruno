#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Tosa as Rules;
use alloc::format;

/// `tosa.pad`: Pads a tensor with value specified.
///
/// Pads a tensor along the borders of each dimension with a supplied value.
/// Returns a new tensor with the padding included. The pad_const value includes
/// the zero point if the tensor uses a zero point.
///
/// Example:
///
/// ```mlir
/// %pad_const = "tosa.const"() {values = dense<3.14> : tensor<1xf32>} : () -> tensor<1xf32>
/// %padding = tosa.const_shape {values = dense<[1, 2, 3, 4]> : tensor<4xindex>} : () -> !tosa.shape<4>
/// tosa.pad %arg0, %padding, %pad_const: (tensor<1x2xf32>, !tosa.shape<4>, tensor<1xf32>)  -> (tensor<4x9xf32>)
/// ```
///
/// Example 2:
///
/// ```mlir
/// %pad_const = "tosa.const"() {values = dense<3.14> : tensor<1xf32>} : () -> tensor<1xf32>
/// %padding = tosa.const_shape {values = dense<[-1, 2, 3, 4]> : tensor<4xindex>} : () -> !tosa.shape<4>
/// tosa.pad %arg0, %padding, %pad_const : (tensor<1x2xf32>, !tosa.shape<4>, tensor<1xf32>)  -> (tensor<?x9xf32>)
/// ```
#[mlir::op(
    "tosa.pad",
    format = "$input1 `,` $padding `,` $pad_const attr-dict `:` functional-type($input1 $padding $pad_const, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(
        operands = [
            K::Tensor,
            K::Any,
            K::Any
        ],
        results = [K::Tensor]
    ),
    types(
        "input1" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ])
        ]),
        "padding" = Tp::Dialect("tosa.shape"),
        "pad_const" = Tp::Or(&[
            Tp::And(&[
                Tp::UnrankedTensor,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ]))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::DimsOne
            ])
        ]),
        "output" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ])
        ])
    ),
    verifier
)]
pub struct PadOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(padding_ty)]
    pub padding: ValueId,
    #[slot(pad_const_ty)]
    pub pad_const: ValueId,
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub padding_ty: Type<'a>,
    pub pad_const_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for PadOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            if __inputs.len() != v.ssa().operands(op).len() || __outputs.len() != v.ssa().results(op).len() {
                        return Ok(());
                    }
            let (ins, out) = (&__inputs, __outputs.first());
            let dims = |i: usize| ins.get(i).and_then(Rules::dims);
            let (Some(i), Some(o)) = (dims(0), out.and_then(Rules::dims)) else { return Ok(()) };
            if i.len() != o.len() {
                return Ok(());
            }
            let Some(pads) = v.ssa().operands(op).get(1).and_then(|x| Rules::const_ints(v, *x)) else { return Ok(()) };
            if pads.len() != i.len() * 2 {
                return Err(format!("padding tensor must have {} * 2 = {} elements, but got {}", i.len(), i.len() * 2, pads.len()));
            }
            for k in 0..i.len() {
                let (a, b) = (pads[2 * k], pads[2 * k + 1]);
                if (a < 0 && a != -1) || (b < 0 && b != -1) {
                    return Err(format!("invalid padding values at dimension {k}: values must be non-negative or -1 for dynamic padding, got [{a}, {b}]"));
                }
                if let (Some(x), Some(y)) = (i[k], o[k])
                    && y != x + a + b
                {
                    return Err(format!("mismatch in output shape at dimension {k}: expected {x} + {a} + {b} = {}, but got {y}", x + a + b));
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept pad_accept_0 {
            input: r#"func.func @test_pad_non_const(%arg0: tensor<13x21x3xi8>, %arg1: tensor<1xi8>) -> tensor<13x22x4xi8> {
  %0 = tosa.const_shape {values = dense<[0, 0, 0, 1, 0, 1]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %1 = tosa.pad %arg0, %0, %arg1 : (tensor<13x21x3xi8>, !tosa.shape<6>, tensor<1xi8>) -> tensor<13x22x4xi8>
  return %1 : tensor<13x22x4xi8>
}
"#,
            custom: r#"module {
  func.func @test_pad_non_const(%arg0: tensor<13x21x3xi8>, %arg1: tensor<1xi8>) -> tensor<13x22x4xi8> {
    %0 = tosa.const_shape  {values = dense<[0, 0, 0, 1, 0, 1]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = tosa.pad %arg0, %0, %arg1 : (tensor<13x21x3xi8>, !tosa.shape<6>, tensor<1xi8>) -> tensor<13x22x4xi8>
    return %1 : tensor<13x22x4xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xi8>, tensor<1xi8>) -> tensor<13x22x4xi8>, sym_name = "test_pad_non_const"}> ({
  ^bb0(%arg0: tensor<13x21x3xi8>, %arg1: tensor<1xi8>):
    %0 = "tosa.const_shape"() <{values = dense<[0, 0, 0, 1, 0, 1]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.pad"(%arg0, %0, %arg1) : (tensor<13x21x3xi8>, !tosa.shape<6>, tensor<1xi8>) -> tensor<13x22x4xi8>
    "func.return"(%1) : (tensor<13x22x4xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pad_accept_1 {
            input: r#"func.func @pad_float_explicit(%arg0 : tensor<1x2xf32>) -> (tensor<4x9xf32>) {
  %0 = tosa.const_shape {values = dense<[1, 2, 3, 4]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %1 = arith.constant dense<42.0> : tensor<1xf32>
  %2 = "tosa.pad"(%arg0, %0, %1)  : (tensor<1x2xf32>, !tosa.shape<4>, tensor<1xf32>)  -> (tensor<4x9xf32>)
  return %2 : tensor<4x9xf32>
}
"#,
            custom: r#"module {
  func.func @pad_float_explicit(%arg0: tensor<1x2xf32>) -> tensor<4x9xf32> {
    %0 = tosa.const_shape  {values = dense<[1, 2, 3, 4]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %cst = arith.constant dense<4.200000e+01> : tensor<1xf32>
    %1 = tosa.pad %arg0, %0, %cst : (tensor<1x2xf32>, !tosa.shape<4>, tensor<1xf32>) -> tensor<4x9xf32>
    return %1 : tensor<4x9xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x2xf32>) -> tensor<4x9xf32>, sym_name = "pad_float_explicit"}> ({
  ^bb0(%arg0: tensor<1x2xf32>):
    %0 = "tosa.const_shape"() <{values = dense<[1, 2, 3, 4]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "arith.constant"() <{value = dense<4.200000e+01> : tensor<1xf32>}> : () -> tensor<1xf32>
    %2 = "tosa.pad"(%arg0, %0, %1) : (tensor<1x2xf32>, !tosa.shape<4>, tensor<1xf32>) -> tensor<4x9xf32>
    "func.return"(%2) : (tensor<4x9xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pad_accept_2 {
            input: r#"func.func @pad_noop(%arg0: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %0 = tosa.const_shape { values = dense<0> : tensor<4xindex>} : () -> !tosa.shape<4>
  %pad_const = "tosa.const"() {values = dense<3.14> : tensor<1xf32>} : () -> tensor<1xf32>
  %1 = tosa.pad %arg0, %0, %pad_const : (tensor<?x?xf32>, !tosa.shape<4>, tensor<1xf32>) -> tensor<?x?xf32>
  return %1 : tensor<?x?xf32>
}
"#,
            custom: r#"module {
  func.func @pad_noop(%arg0: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = tosa.const_shape  {values = dense<0> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = "tosa.const"() <{values = dense<3.140000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %2 = tosa.pad %arg0, %0, %1 : (tensor<?x?xf32>, !tosa.shape<4>, tensor<1xf32>) -> tensor<?x?xf32>
    return %2 : tensor<?x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "pad_noop"}> ({
  ^bb0(%arg0: tensor<?x?xf32>):
    %0 = "tosa.const_shape"() <{values = dense<0> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const"() <{values = dense<3.140000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %2 = "tosa.pad"(%arg0, %0, %1) : (tensor<?x?xf32>, !tosa.shape<4>, tensor<1xf32>) -> tensor<?x?xf32>
    "func.return"(%2) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify pad_reject_verify_3 {
            input: r#"func.func @test_pad_invalid_padding_value(%arg0: tensor<10xi8>, %arg1: tensor<1xi8>) -> tensor<10xi8> {
  %0 = tosa.const_shape {values = dense<[-2, 2]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %1 = tosa.pad %arg0, %0, %arg1 : (tensor<10xi8>, !tosa.shape<2>, tensor<1xi8>) -> tensor<10xi8>
  return %1 : tensor<10xi8>
}
"#,
            error: r#"'tosa.pad' op invalid padding values at dimension 0: values must be non-negative or -1 for dynamic padding, got [-2, 2]"#,
        }
        reject_verify pad_reject_verify_4 {
            input: r#"func.func @test_pad_output_mismatch(%arg0: tensor<13x21x3xi8>, %arg1: tensor<1xi8>) -> tensor<13x21x3xi8> {
  %0 = tosa.const_shape {values = dense<[0, 0, 0, 1, 0, 1]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %1 = tosa.pad %arg0, %0, %arg1 : (tensor<13x21x3xi8>, !tosa.shape<6>, tensor<1xi8>) -> tensor<13x21x3xi8>
  return %1 : tensor<13x21x3xi8>
}
"#,
            error: r#"'tosa.pad' op mismatch in output shape at dimension 1: expected 21 + 0 + 1 = 22, but got 21"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for PadOp<'a> {}
