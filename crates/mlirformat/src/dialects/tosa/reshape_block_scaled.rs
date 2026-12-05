#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Type;

/// `tosa.reshape_block_scaled`: Reshape with support for block scaled tensors.
///
/// Returns a tensor-list with the same type/values as the input, with a new
/// shape specified by the shape argument. Reshape may operate on block-scaled
/// tensors (values tensor followed by scale tensor) of rank 1 or higher; or a
/// single non-block-scaled tensor of any rank. No data conversion happens during
/// a reshape operation. Reshape must retain the relationship between values
/// and their scale in a block for block-scaled content.
///
/// Generic form only (directive `operands`).
#[mlir::op(
    "tosa.reshape_block_scaled",
    custom,
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    ods("block_size" = C::DialectCases(
        "tosa.block_size",
        Pick::OneOf(&[
            "BLOCK_SIZE_1",
            "BLOCK_SIZE_32"
        ])
    )),
    types(
        "input" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ]),
        "new_value_shape" = Tp::Dialect("tosa.shape"),
        "output" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ])
    ),
    verifier
)]
pub struct ReshapeBlockScaledOp<'a> {
    #[slot(input_ty)]
    pub input: Vec<ValueId>,
    #[slot(new_value_shape_ty)]
    pub new_value_shape: ValueId,
    #[attr(dialect = "tosa.block_size")]
    pub block_size: Attribute<'a>,
    pub input_ty: Vec<Type<'a>>,
    #[dtype(strip = "tosa.shape")]
    pub new_value_shape_ty: Type<'a>,
    pub output: Vec<Type<'a>>,
}

/// `tosa.reshape_block_scaled %operands {attrs} : (types) -> results`, an enum by its case alone
impl<'a> crate::Parse<'a> for ReshapeBlockScaledOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (operands, dict, types, results) = super::read_any(p, <Self as mlircontext::Op>::SPEC.name)?;
        if operands.len() < 1 {
            return p.err("too few operands");
        }
        let nvar = operands.len() - 1;
        let input = operands[0..0 + nvar].to_vec();
        let input_ty = types[0..0 + nvar].to_vec();
        let new_value_shape = operands[0 + nvar];
        let new_value_shape_ty = types[0 + nvar].clone();
        let output = results;
        let mut op = ReshapeBlockScaledOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, ReshapeBlockScaledOp::state(ReshapeBlockScaledOpParts { input, new_value_shape, input_ty, new_value_shape_ty, output }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for ReshapeBlockScaledOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ReshapeBlockScaledOp::parts(p.ssa(), op);
        let operands: Vec<ValueId> = [&parts.input[..], core::slice::from_ref(&parts.new_value_shape)].concat();
        let types: Vec<Type<'a>> = [&parts.input_ty[..], core::slice::from_ref(&parts.new_value_shape_ty)].concat();
        let results: Vec<Type<'a>> = [&parts.output[..]].concat();
        let (types, results): (Vec<&Type<'_>>, Vec<&Type<'_>>) = (types.iter().collect(), results.iter().collect());
        super::write_any(p, op, <Self as mlircontext::Op>::SPEC.name, &operands, &types, &results)
    }
}

impl<'a> crate::VerifyOp<'a> for ReshapeBlockScaledOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            if !typed {
                        return Ok(());
                    }
                    fn elem<'t>(t: Option<&'t Type<'t>>) -> Option<&'t Type<'t>> {
                        match t {
                            Some(Type::Shaped(s)) => Some(&*s.elem),
                            _ => None,
                        }
                    }
            if Some((0..v.ssa().spec(op).operands.len()).map(|k| v.ssa().operand_group(op, k).len()).collect::<alloc::vec::Vec<usize>>()).and_then(|g| g.first().copied()) == Some(0) {
                return Err("requires at least one input".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reshape_block_scaled_accept_0 {
            input: r#"func.func @test_reshape_non_block_scaled(%arg0: tensor<13x21x3xf32>) -> tensor<1x819xf32> {
  %1 = tosa.const_shape {values = dense<[1, 819]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %0 = tosa.reshape_block_scaled %arg0, %1 {block_size = #tosa.block_size<BLOCK_SIZE_1> : i32} : (tensor<13x21x3xf32>, !tosa.shape<2>) -> tensor<1x819xf32>
  return %0 : tensor<1x819xf32>
}
"#,
            custom: r#"module {
  func.func @test_reshape_non_block_scaled(%arg0: tensor<13x21x3xf32>) -> tensor<1x819xf32> {
    %0 = tosa.const_shape  {values = dense<[1, 819]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.reshape_block_scaled %arg0, %0 {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<13x21x3xf32>, !tosa.shape<2>) -> tensor<1x819xf32>
    return %1 : tensor<1x819xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<1x819xf32>, sym_name = "test_reshape_non_block_scaled"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.const_shape"() <{values = dense<[1, 819]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.reshape_block_scaled"(%arg0, %0) <{block_size = #tosa.block_size<BLOCK_SIZE_1>}> : (tensor<13x21x3xf32>, !tosa.shape<2>) -> tensor<1x819xf32>
    "func.return"(%1) : (tensor<1x819xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reshape_block_scaled_accept_1 {
            input: r#"func.func @test_reshape_non_block_scaled_unranked_input(%arg0: tensor<*xf32>) -> tensor<1x819xf32> {
  %1 = tosa.const_shape {values = dense<[1, 819]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %0 = tosa.reshape_block_scaled %arg0, %1 {block_size = #tosa.block_size<BLOCK_SIZE_1> : i32} : (tensor<*xf32>, !tosa.shape<2>) -> tensor<1x819xf32>
  return %0 : tensor<1x819xf32>
}
"#,
            custom: r#"module {
  func.func @test_reshape_non_block_scaled_unranked_input(%arg0: tensor<*xf32>) -> tensor<1x819xf32> {
    %0 = tosa.const_shape  {values = dense<[1, 819]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.reshape_block_scaled %arg0, %0 {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<*xf32>, !tosa.shape<2>) -> tensor<1x819xf32>
    return %1 : tensor<1x819xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>) -> tensor<1x819xf32>, sym_name = "test_reshape_non_block_scaled_unranked_input"}> ({
  ^bb0(%arg0: tensor<*xf32>):
    %0 = "tosa.const_shape"() <{values = dense<[1, 819]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.reshape_block_scaled"(%arg0, %0) <{block_size = #tosa.block_size<BLOCK_SIZE_1>}> : (tensor<*xf32>, !tosa.shape<2>) -> tensor<1x819xf32>
    "func.return"(%1) : (tensor<1x819xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reshape_block_scaled_accept_2 {
            input: r#"func.func @test_reshape_non_block_scaled_unranked_output(%arg0: tensor<13x21x3xf32>) -> tensor<*xf32> {
  %1 = tosa.const_shape {values = dense<[21, 13, 3]> : tensor<3xindex>} : () -> !tosa.shape<3>
  %0 = tosa.reshape_block_scaled %arg0, %1 {block_size = #tosa.block_size<BLOCK_SIZE_1> : i32} : (tensor<13x21x3xf32>, !tosa.shape<3>) -> tensor<*xf32>
  return %0 : tensor<*xf32>
}
"#,
            custom: r#"module {
  func.func @test_reshape_non_block_scaled_unranked_output(%arg0: tensor<13x21x3xf32>) -> tensor<*xf32> {
    %0 = tosa.const_shape  {values = dense<[21, 13, 3]> : tensor<3xindex>} : () -> !tosa.shape<3>
    %1 = tosa.reshape_block_scaled %arg0, %0 {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<13x21x3xf32>, !tosa.shape<3>) -> tensor<*xf32>
    return %1 : tensor<*xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<*xf32>, sym_name = "test_reshape_non_block_scaled_unranked_output"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.const_shape"() <{values = dense<[21, 13, 3]> : tensor<3xindex>}> : () -> !tosa.shape<3>
    %1 = "tosa.reshape_block_scaled"(%arg0, %0) <{block_size = #tosa.block_size<BLOCK_SIZE_1>}> : (tensor<13x21x3xf32>, !tosa.shape<3>) -> tensor<*xf32>
    "func.return"(%1) : (tensor<*xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify reshape_block_scaled_reject_verify_3 {
            input: r#"func.func @test_reshape_block_scaled_no_inputs() -> () {
  %s = tosa.const_shape {values = dense<[2, 32]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %0 = "tosa.reshape_block_scaled"(%s) {block_size = #tosa.block_size<BLOCK_SIZE_1> : i32} : (!tosa.shape<2>) -> (tensor<2x32xf8E4M3FN>)
  return
}
"#,
            error: r#"'tosa.reshape_block_scaled' op requires at least one input"#,
        }
        reject_verify reshape_block_scaled_reject_verify_4 {
            input: r#"func.func @test_reshape_block_scaled_rank_mismatch(%arg0 : tensor<?xf32>) -> () {
  %s = tosa.const_shape {values = dense<[2, 4]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %0 = "tosa.reshape_block_scaled"(%arg0, %s) {block_size = #tosa.block_size<BLOCK_SIZE_1> : i32} : (tensor<?xf32>, !tosa.shape<2>) -> tensor<?xf32>
  return
}
"#,
            error: r#"'tosa.reshape_block_scaled' op result does not match new shape rank"#,
        }
    }
}

