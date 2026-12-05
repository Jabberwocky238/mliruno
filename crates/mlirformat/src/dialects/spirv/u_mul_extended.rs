#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.UMulExtended`: Result is the full value of the unsigned integer multiplication of     Operand 1 and Operand 2.
///
/// Result Type must be from OpTypeStruct.  The struct must have two
/// members, and the two members must be the same type.  The member type
/// must be a scalar or vector of integer type, whose Signedness operand is
/// 0.
///
/// Operand 1 and Operand 2 must have the same type as the members of Result
/// Type. These are consumed as unsigned integers.
///
/// Results are computed per component.
///
/// Member 0 of the result gets the low-order bits of the multiplication.
///
/// Member 1 of the result gets the high-order bits of the multiplication.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.UMulExtended %0, %1 : !spirv.struct<(i32, i32)>
/// %2 = spirv.UMulExtended %0, %1 : !spirv.struct<(vector<2xi32>, vector<2xi32>)>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "spirv.UMulExtended",
    verifier,
    custom,
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative
    ),
    effects(),
    types(
        "operand1" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    )
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "operand2" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    )
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "result" = Tp::Dialect("spirv.struct")
    )
)]
pub struct UMulExtendedOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    pub operand2_ty: Type<'a>,
    pub result: Type<'a>,
}

/// `{..} %a, %b : !spirv.struct<(t, t)>`: the operands of the type of the struct's first member
impl<'a> crate::Parse<'a> for UMulExtendedOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let dict = p.opt_dict()?;
        let operands = crate::op::values(p)?;
        let [operand1, operand2] = operands[..] else { return p.err("expected two operands") };
        p.expect(":")?;
        let result = p.ty()?;
        let Some(member) = first_member(&result) else { return p.err("expected spirv.struct type with two members") };
        let member = match crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(&member, |q| q.ty()) {
            Ok(t) => t.owned(),
            Err(e) => return p.err(alloc::format!("{e:?}")),
        };
        let mut op = UMulExtendedOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = UMulExtendedOpParts { operand1, operand2, operand1_ty: member.clone(), operand2_ty: member, result };
        Ok((op, UMulExtendedOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for UMulExtendedOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = UMulExtendedOp::parts(p.ssa(), op);
        let Some(member) = first_member(&parts.result) else { return p.generic(op) };
        if [&parts.operand1_ty, &parts.operand2_ty].iter().any(|t| alloc::format!("{t}") != member) {
            return p.generic(op);
        }
        let attrs = crate::op::visible(p, op, &[]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        if !attrs.is_empty() {
            p.attr_dict("", &attrs, &[])?;
        }
        p.values(&[parts.operand1, parts.operand2], ", ")?;
        write!(p, " : {}", parts.result)
    }
}

impl<'a> crate::VerifyOp<'a> for UMulExtendedOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::extended_binary(ssa, op)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept umulextended_accept_0 {
            input: r#"func.func @umul_extended_scalar(%arg: i32) -> !spirv.struct<(i32, i32)> {
  %0 = spirv.UMulExtended %arg, %arg : !spirv.struct<(i32, i32)>
  return %0 : !spirv.struct<(i32, i32)>
}

func.func @umul_extended_vector(%arg: vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> {
  %0 = spirv.UMulExtended %arg, %arg : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  return %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
}
"#,
            custom: r#"module {
  func.func @umul_extended_scalar(%arg0: i32) -> !spirv.struct<(i32, i32)> {
    %0 = spirv.UMulExtended %arg0, %arg0 : !spirv.struct<(i32, i32)>
    return %0 : !spirv.struct<(i32, i32)>
  }
  func.func @umul_extended_vector(%arg0: vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> {
    %0 = spirv.UMulExtended %arg0, %arg0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    return %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> !spirv.struct<(i32, i32)>, sym_name = "umul_extended_scalar"}> ({
  ^bb0(%arg1: i32):
    %1 = "spirv.UMulExtended"(%arg1, %arg1) : (i32, i32) -> !spirv.struct<(i32, i32)>
    "func.return"(%1) : (!spirv.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>, sym_name = "umul_extended_vector"}> ({
  ^bb0(%arg0: vector<3xi32>):
    %0 = "spirv.UMulExtended"(%arg0, %arg0) : (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    "func.return"(%0) : (!spirv.struct<(vector<3xi32>, vector<3xi32>)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept umulextended_accept_1 {
            input: r#"func.func @umulextended_x_0(%arg0 : i32) -> !spirv.struct<(i32, i32)> {
  %c0 = spirv.Constant 0 : i32
  %0 = spirv.UMulExtended %arg0, %c0 : !spirv.struct<(i32, i32)>

  return %0 : !spirv.struct<(i32, i32)>
}

func.func @umulextended_x_1(%arg0 : i32) -> !spirv.struct<(i32, i32)> {
  %c0 = spirv.Constant 1 : i32
  %0 = spirv.UMulExtended %arg0, %c0 : !spirv.struct<(i32, i32)>

  return %0 : !spirv.struct<(i32, i32)>
}

func.func @const_fold_scalar_umulextended() -> (!spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>) {
  %c5 = spirv.Constant 5 : i32
  %cn5 = spirv.Constant -5 : i32
  %cn8 = spirv.Constant -8 : i32

  %0 = spirv.UMulExtended %c5, %cn8 : !spirv.struct<(i32, i32)>
  %1 = spirv.UMulExtended %cn5, %cn8 : !spirv.struct<(i32, i32)>

  return %0, %1 : !spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>
}

func.func @const_fold_vector_umulextended() -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> {
  %v0 = spirv.Constant dense<[2147483647, -5, -1]> : vector<3xi32>
  %v1 = spirv.Constant dense<[5, -8, 1]> : vector<3xi32>

  %0 = spirv.UMulExtended %v0, %v1 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>

  return %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
}
"#,
            custom: r#"module {
  func.func @umulextended_x_0(%arg0: i32) -> !spirv.struct<(i32, i32)> {
    %cst0_i32 = spirv.Constant 0 : i32
    %0 = spirv.UMulExtended %arg0, %cst0_i32 : !spirv.struct<(i32, i32)>
    return %0 : !spirv.struct<(i32, i32)>
  }
  func.func @umulextended_x_1(%arg0: i32) -> !spirv.struct<(i32, i32)> {
    %cst1_i32 = spirv.Constant 1 : i32
    %0 = spirv.UMulExtended %arg0, %cst1_i32 : !spirv.struct<(i32, i32)>
    return %0 : !spirv.struct<(i32, i32)>
  }
  func.func @const_fold_scalar_umulextended() -> (!spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>) {
    %cst5_i32 = spirv.Constant 5 : i32
    %cst-5_i32 = spirv.Constant -5 : i32
    %cst-8_i32 = spirv.Constant -8 : i32
    %0 = spirv.UMulExtended %cst5_i32, %cst-8_i32 : !spirv.struct<(i32, i32)>
    %1 = spirv.UMulExtended %cst-5_i32, %cst-8_i32 : !spirv.struct<(i32, i32)>
    return %0, %1 : !spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>
  }
  func.func @const_fold_vector_umulextended() -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> {
    %cst_vec_3xi32 = spirv.Constant dense<[2147483647, -5, -1]> : vector<3xi32>
    %cst_vec_3xi32_0 = spirv.Constant dense<[5, -8, 1]> : vector<3xi32>
    %0 = spirv.UMulExtended %cst_vec_3xi32, %cst_vec_3xi32_0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    return %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> !spirv.struct<(i32, i32)>, sym_name = "umulextended_x_0"}> ({
  ^bb0(%arg1: i32):
    %10 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %11 = "spirv.UMulExtended"(%arg1, %10) : (i32, i32) -> !spirv.struct<(i32, i32)>
    "func.return"(%11) : (!spirv.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> !spirv.struct<(i32, i32)>, sym_name = "umulextended_x_1"}> ({
  ^bb0(%arg0: i32):
    %8 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %9 = "spirv.UMulExtended"(%arg0, %8) : (i32, i32) -> !spirv.struct<(i32, i32)>
    "func.return"(%9) : (!spirv.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>), sym_name = "const_fold_scalar_umulextended"}> ({
    %3 = "spirv.Constant"() <{value = 5 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = -5 : i32}> : () -> i32
    %5 = "spirv.Constant"() <{value = -8 : i32}> : () -> i32
    %6 = "spirv.UMulExtended"(%3, %5) : (i32, i32) -> !spirv.struct<(i32, i32)>
    %7 = "spirv.UMulExtended"(%4, %5) : (i32, i32) -> !spirv.struct<(i32, i32)>
    "func.return"(%6, %7) : (!spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>, sym_name = "const_fold_vector_umulextended"}> ({
    %0 = "spirv.Constant"() <{value = dense<[2147483647, -5, -1]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.Constant"() <{value = dense<[5, -8, 1]> : vector<3xi32>}> : () -> vector<3xi32>
    %2 = "spirv.UMulExtended"(%0, %1) : (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    "func.return"(%2) : (!spirv.struct<(vector<3xi32>, vector<3xi32>)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify umulextended_reject_verify_2 {
            input: r#"func.func @umul_extended(%arg: i32) -> !spirv.struct<(i32)> {
  %0 = "spirv.UMulExtended"(%arg, %arg): (i32, i32) -> !spirv.struct<(i32)>
  return %0 : !spirv.struct<(i32)>
}
"#,
            error: r#"'spirv.UMulExtended' op expected result struct type containing two members"#,
        }
        reject_verify umulextended_reject_verify_3 {
            input: r#"func.func @umul_extended(%arg: i32) -> !spirv.struct<(i32, i64)> {
  %0 = "spirv.UMulExtended"(%arg, %arg): (i32, i32) -> !spirv.struct<(i32, i64)>
  return %0 : !spirv.struct<(i32, i64)>
}
"#,
            error: r#"'spirv.UMulExtended' op expected all operand types and struct member types are the same"#,
        }
    }
}
