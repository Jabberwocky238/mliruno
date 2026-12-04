use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[mlir::op(
    "arith.select",
    custom,
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    types(
        "condition" = Tp::Or(&[
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ]),
        "true_value" = Tp::Not(&Tp::Token),
        "false_value" = Tp::Not(&Tp::Token),
        "result" = Tp::Not(&Tp::Token)
    ),
    matches("all of {true_value, false_value, result} have same type" = Same(
        What::Type,
        &[
            "true_value",
            "false_value",
            "result"
        ]
    ))
)]
pub struct Select<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(result, name = "trueValue")]
    pub true_value: ValueId,
    #[slot(result, name = "falseValue")]
    pub false_value: ValueId,
    pub condition_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::Print<'a> for Select<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = Select::parts(p.ssa(), op);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        let (c, t, f) = (p.value_text(parts.condition), p.value_text(parts.true_value), p.value_text(parts.false_value));
        write!(p, " {c}, {t}, {f}")?;
        p.attr_dict("", &p.attributes(op), &[])?;
        match parts.condition_ty {
            Type::I1 => write!(p, " : {}", parts.result)?,
            ref c => write!(p, " : {c}, {}", parts.result)?,
        }
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for Select<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let condition = p.value()?;
        p.expect(",")?;
        let true_value = p.value()?;
        p.expect(",")?;
        let false_value = p.value()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let first = p.ty()?;
        let (condition_ty, result) = if p.eat(",") { (first, p.ty()?) } else { (Type::I1, first) };
        let (__condition, __true_value, __false_value, __condition_ty, __result, __attrs, __loc,) = (condition, true_value, false_value, condition_ty, result, attrs, p.opt_loc()?,);
        let op = Select { ..Default::default() };
        let state = Select::state(SelectParts { condition: __condition, true_value: __true_value, false_value: __false_value, condition_ty: __condition_ty, result: __result }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept select_accept_0 {
            input: r#"func.func @no_promote_select(%c: i1, %x: bf16, %y: bf16) -> bf16 {
  %z = arith.select %c, %x, %y : bf16
  func.return %z : bf16
}
"#,
            custom: r#"module {
  func.func @no_promote_select(%arg0: i1, %arg1: bf16, %arg2: bf16) -> bf16 {
    %0 = arith.select %arg0, %arg1, %arg2 : bf16
    return %0 : bf16
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, bf16, bf16) -> bf16, sym_name = "no_promote_select"}> ({
  ^bb0(%arg0: i1, %arg1: bf16, %arg2: bf16):
    %0 = "arith.select"(%arg0, %arg1, %arg2) : (i1, bf16, bf16) -> bf16
    "func.return"(%0) : (bf16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept select_accept_1 {
            input: r#"func.func @arith_select(%arg0: i1, %arg1: i17, %arg2: i17) -> (i17) {
  %0 = arith.select %arg0, %arg1, %arg2 : i17
  return %0 : i17
}
"#,
            custom: r#"module {
  func.func @arith_select(%arg0: i1, %arg1: i17, %arg2: i17) -> i17 {
    %0 = arith.select %arg0, %arg1, %arg2 : i17
    return %0 : i17
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, i17, i17) -> i17, sym_name = "arith_select"}> ({
  ^bb0(%arg0: i1, %arg1: i17, %arg2: i17):
    %0 = "arith.select"(%arg0, %arg1, %arg2) : (i1, i17, i17) -> i17
    "func.return"(%0) : (i17) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept select_accept_2 {
            input: r#"func.func @arith_select(%arg0: i1, %arg1: tensor<8xi32>, %arg2: tensor<8xi32>) -> () {
  %0 = arith.select %arg0, %arg1, %arg2 : i1, tensor<8xi32>
  return
}
"#,
            custom: r#"module {
  func.func @arith_select(%arg0: i1, %arg1: tensor<8xi32>, %arg2: tensor<8xi32>) {
    %0 = arith.select %arg0, %arg1, %arg2 : tensor<8xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, tensor<8xi32>, tensor<8xi32>) -> (), sym_name = "arith_select"}> ({
  ^bb0(%arg0: i1, %arg1: tensor<8xi32>, %arg2: tensor<8xi32>):
    %0 = "arith.select"(%arg0, %arg1, %arg2) : (i1, tensor<8xi32>, tensor<8xi32>) -> tensor<8xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
