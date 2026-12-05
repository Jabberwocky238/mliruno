#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ISubBorrow`: Result is the unsigned integer subtraction of Operand 2 from Operand 1,     and what it needed to borrow.
///
/// Result Type must be from OpTypeStruct.  The struct must have two
/// members, and the two members must be the same type.  The member type
/// must be a scalar or vector of integer type, whose Signedness operand is
/// 0.
///
/// Operand 1 and Operand 2 must have the same type as the members of Result
/// Type. These are consumed as unsigned integers.
///
///  Results are computed per component.
///
/// Member 0 of the result gets the low-order bits (full component width) of
/// the subtraction. That is, if Operand 1 is larger than Operand 2, member
/// 0 gets the full value of the subtraction;  if Operand 2 is larger than
/// Operand 1, member 0 gets 2w + Operand 1 - Operand 2, where w is the
/// component width.
///
/// Member 1 of the result gets 0 if Operand 1 ≥ Operand 2, and gets 1
/// otherwise.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.ISubBorrow %0, %1 : !spirv.struct<(i32, i32)>
/// %2 = spirv.ISubBorrow %0, %1 : !spirv.struct<(vector<2xi32>, vector<2xi32>)>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "spirv.ISubBorrow",
    verifier,
    custom,
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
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
pub struct ISubBorrowOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    pub operand2_ty: Type<'a>,
    pub result: Type<'a>,
}

/// `{..} %a, %b : !spirv.struct<(t, t)>`: the operands of the type of the struct's first member
impl<'a> crate::Parse<'a> for ISubBorrowOp<'a> {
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
        let mut op = ISubBorrowOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = ISubBorrowOpParts { operand1, operand2, operand1_ty: member.clone(), operand2_ty: member, result };
        Ok((op, ISubBorrowOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for ISubBorrowOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ISubBorrowOp::parts(p.ssa(), op);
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

impl<'a> crate::VerifyOp<'a> for ISubBorrowOp<'a> {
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
        accept isubborrow_accept_0 {
            input: r#"func.func @isub_borrow_scalar(%arg: i32) -> !spirv.struct<(i32, i32)> {
  %0 = spirv.ISubBorrow %arg, %arg : !spirv.struct<(i32, i32)>
  return %0 : !spirv.struct<(i32, i32)>
}

func.func @isub_borrow_vector(%arg: vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> {
  %0 = spirv.ISubBorrow %arg, %arg : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  return %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
}
"#,
            custom: r#"module {
  func.func @isub_borrow_scalar(%arg0: i32) -> !spirv.struct<(i32, i32)> {
    %0 = spirv.ISubBorrow %arg0, %arg0 : !spirv.struct<(i32, i32)>
    return %0 : !spirv.struct<(i32, i32)>
  }
  func.func @isub_borrow_vector(%arg0: vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> {
    %0 = spirv.ISubBorrow %arg0, %arg0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    return %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> !spirv.struct<(i32, i32)>, sym_name = "isub_borrow_scalar"}> ({
  ^bb0(%arg1: i32):
    %1 = "spirv.ISubBorrow"(%arg1, %arg1) : (i32, i32) -> !spirv.struct<(i32, i32)>
    "func.return"(%1) : (!spirv.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>, sym_name = "isub_borrow_vector"}> ({
  ^bb0(%arg0: vector<3xi32>):
    %0 = "spirv.ISubBorrow"(%arg0, %arg0) : (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    "func.return"(%0) : (!spirv.struct<(vector<3xi32>, vector<3xi32>)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept isubborrow_accept_1 {
            input: r#"func.func @isubborrow_x_0(%arg0 : i32) -> !spirv.struct<(i32, i32)> {
  %c0 = spirv.Constant 0 : i32
  %0 = spirv.ISubBorrow %arg0, %c0 : !spirv.struct<(i32, i32)>

  return %0 : !spirv.struct<(i32, i32)>
}

func.func @const_fold_scalar_isubborrow() -> (!spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>) {
  %c5 = spirv.Constant 5 : i32
  %c8 = spirv.Constant 8 : i32

  %0 = spirv.ISubBorrow %c5, %c8 : !spirv.struct<(i32, i32)>
  %1 = spirv.ISubBorrow %c8, %c5 : !spirv.struct<(i32, i32)>

  return %0, %1 : !spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>
}

func.func @const_fold_vector_isubborrow() -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> {
  %v0 = spirv.Constant dense<[5, 8, -1]> : vector<3xi32>
  %v1 = spirv.Constant dense<[8, 5, 1]> : vector<3xi32>

  %0 = spirv.ISubBorrow %v0, %v1 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>

  return %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
}
"#,
            custom: r#"module {
  func.func @isubborrow_x_0(%arg0: i32) -> !spirv.struct<(i32, i32)> {
    %cst0_i32 = spirv.Constant 0 : i32
    %0 = spirv.ISubBorrow %arg0, %cst0_i32 : !spirv.struct<(i32, i32)>
    return %0 : !spirv.struct<(i32, i32)>
  }
  func.func @const_fold_scalar_isubborrow() -> (!spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>) {
    %cst5_i32 = spirv.Constant 5 : i32
    %cst8_i32 = spirv.Constant 8 : i32
    %0 = spirv.ISubBorrow %cst5_i32, %cst8_i32 : !spirv.struct<(i32, i32)>
    %1 = spirv.ISubBorrow %cst8_i32, %cst5_i32 : !spirv.struct<(i32, i32)>
    return %0, %1 : !spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>
  }
  func.func @const_fold_vector_isubborrow() -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> {
    %cst_vec_3xi32 = spirv.Constant dense<[5, 8, -1]> : vector<3xi32>
    %cst_vec_3xi32_0 = spirv.Constant dense<[8, 5, 1]> : vector<3xi32>
    %0 = spirv.ISubBorrow %cst_vec_3xi32, %cst_vec_3xi32_0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    return %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> !spirv.struct<(i32, i32)>, sym_name = "isubborrow_x_0"}> ({
  ^bb0(%arg0: i32):
    %7 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %8 = "spirv.ISubBorrow"(%arg0, %7) : (i32, i32) -> !spirv.struct<(i32, i32)>
    "func.return"(%8) : (!spirv.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>), sym_name = "const_fold_scalar_isubborrow"}> ({
    %3 = "spirv.Constant"() <{value = 5 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = 8 : i32}> : () -> i32
    %5 = "spirv.ISubBorrow"(%3, %4) : (i32, i32) -> !spirv.struct<(i32, i32)>
    %6 = "spirv.ISubBorrow"(%4, %3) : (i32, i32) -> !spirv.struct<(i32, i32)>
    "func.return"(%5, %6) : (!spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>, sym_name = "const_fold_vector_isubborrow"}> ({
    %0 = "spirv.Constant"() <{value = dense<[5, 8, -1]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.Constant"() <{value = dense<[8, 5, 1]> : vector<3xi32>}> : () -> vector<3xi32>
    %2 = "spirv.ISubBorrow"(%0, %1) : (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    "func.return"(%2) : (!spirv.struct<(vector<3xi32>, vector<3xi32>)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify isubborrow_reject_verify_2 {
            input: r#"func.func @isub_borrow(%arg: i32) -> !spirv.struct<(i32)> {
  %0 = "spirv.ISubBorrow"(%arg, %arg): (i32, i32) -> !spirv.struct<(i32)>
  return %0 : !spirv.struct<(i32)>
}
"#,
            error: r#"'spirv.ISubBorrow' op expected result struct type containing two members"#,
        }
        reject_verify isubborrow_reject_verify_3 {
            input: r#"func.func @isub_borrow(%arg: i32) -> !spirv.struct<(i32, i64)> {
  %0 = "spirv.ISubBorrow"(%arg, %arg): (i32, i32) -> !spirv.struct<(i32, i64)>
  return %0 : !spirv.struct<(i32, i64)>
}
"#,
            error: r#"'spirv.ISubBorrow' op expected all operand types and struct member types are the same"#,
        }
    }
}
