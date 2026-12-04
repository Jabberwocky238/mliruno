#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Read;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

// ---- from smt_ops.rs ----

/// `smt.eq %a, %b : t` (SMTOps.cpp `parseSameOperandTypeVariadicToBoolOp`): the operands' one
/// type once
#[mlir::op(
    "smt.eq",
    verifier,
    custom,
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameTypeOperands
    ),
    effects(),
    types("result" = Tp::Dialect("smt.bool"))
)]
pub struct EqOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for EqOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.values(&self.inputs, ", ")?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.inputs_ty.first().ok_or(fmt::Error)?)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for EqOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for EqOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let inputs = p.values()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.ty()?;
        let inputs_ty = alloc::vec![ty; inputs.len()];
        let (__inputs, __inputs_ty, __result, __attrs, __loc,) = (inputs, inputs_ty, Type::from_text("!smt.bool").or_else(|e| p.err(e.msg))?, attrs, p.opt_loc()?,);
        let op = EqOp { ..Default::default() };
        let state = EqOp::state(p, EqOpParts { inputs: __inputs, inputs_ty: __inputs_ty, result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for EqOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if ssa.operands(op).len() < 2 {
                return Err(alloc::format!("'inputs' must have at least size 2, but got {}", ssa.operands(op).len()));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept eq_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_param_as_a_bool(%arg0: !transform.any_op {transform.readonly}) {
    %param_as_param = transform.param.constant true -> !transform.param<i1>

    transform.smt.constrain_params(%param_as_param) : (!transform.param<i1>) -> () {
      ^bb0(%param_as_smt_var: !smt.bool):
      %c0 = smt.int.constant 0
      %c1 = smt.int.constant 1
      %falsehood = smt.eq %c0, %c1 : !smt.int
      %true_iff_param_is = smt.or %param_as_smt_var, %falsehood
      smt.assert %true_iff_param_is
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_param_as_a_bool(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.param.constant true -> !transform.param<i1>
    transform.smt.constrain_params(%0) : (!transform.param<i1>) -> () {
    ^bb0(%arg1: !smt.bool):
      %c0 = smt.int.constant 0
      %c1 = smt.int.constant 1
      %1 = smt.eq %c0, %c1 : !smt.int
      %2 = smt.or %arg1, %1
      smt.assert %2
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "schedule_with_param_as_a_bool"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = true}> : () -> !transform.param<i1>
    "transform.smt.constrain_params"(%0) ({
    ^bb0(%arg1: !smt.bool):
      %1 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
      %2 = "smt.int.constant"() <{value = 1 : ui4}> : () -> !smt.int
      %3 = "smt.eq"(%1, %2) : (!smt.int, !smt.int) -> !smt.bool
      %4 = "smt.or"(%arg1, %3) : (!smt.bool, !smt.bool) -> !smt.bool
      "smt.assert"(%4) : (!smt.bool) -> ()
      "smt.yield"() : () -> ()
    }) : (!transform.param<i1>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept eq_accept_1 {
            input: r#"smt.solver () : () -> () {
  %0 = smt.int.constant 5
  %1 = smt.int.constant 10


  %2 = smt.int.add %0, %0, %0
  %a2 = smt.eq %2, %1 : !smt.int
  smt.assert %a2


  %3 = smt.int.mul %0, %0, %0
  %a3 = smt.eq %3, %1 : !smt.int
  smt.assert %a3


  %4 = smt.int.sub %0, %0
  %a4 = smt.eq %4, %1 : !smt.int
  smt.assert %a4


  %5 = smt.int.div %0, %0
  %a5 = smt.eq %5, %1 : !smt.int
  smt.assert %a5


  %6 = smt.int.mod %0, %0
  %a6 = smt.eq %6, %1 : !smt.int
  smt.assert %a6


  %9 = smt.int.cmp le %0, %0
  smt.assert %9


  %10 = smt.int.cmp lt %0, %0
  smt.assert %10


  %11 = smt.int.cmp ge %0, %0
  smt.assert %11


  %12 = smt.int.cmp gt %0, %0
  smt.assert %12

}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %c5 = smt.int.constant 5
    %c10 = smt.int.constant 10
    %0 = smt.int.add %c5, %c5, %c5
    %1 = smt.eq %0, %c10 : !smt.int
    smt.assert %1
    %2 = smt.int.mul %c5, %c5, %c5
    %3 = smt.eq %2, %c10 : !smt.int
    smt.assert %3
    %4 = smt.int.sub %c5, %c5
    %5 = smt.eq %4, %c10 : !smt.int
    smt.assert %5
    %6 = smt.int.div %c5, %c5
    %7 = smt.eq %6, %c10 : !smt.int
    smt.assert %7
    %8 = smt.int.mod %c5, %c5
    %9 = smt.eq %8, %c10 : !smt.int
    smt.assert %9
    %10 = smt.int.cmp le %c5, %c5
    smt.assert %10
    %11 = smt.int.cmp lt %c5, %c5
    smt.assert %11
    %12 = smt.int.cmp ge %c5, %c5
    smt.assert %12
    %13 = smt.int.cmp gt %c5, %c5
    smt.assert %13
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.int.constant"() <{value = 5 : ui4}> : () -> !smt.int
    %1 = "smt.int.constant"() <{value = 10 : ui8}> : () -> !smt.int
    %2 = "smt.int.add"(%0, %0, %0) : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %3 = "smt.eq"(%2, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%3) : (!smt.bool) -> ()
    %4 = "smt.int.mul"(%0, %0, %0) : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %5 = "smt.eq"(%4, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%5) : (!smt.bool) -> ()
    %6 = "smt.int.sub"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %7 = "smt.eq"(%6, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%7) : (!smt.bool) -> ()
    %8 = "smt.int.div"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %9 = "smt.eq"(%8, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%9) : (!smt.bool) -> ()
    %10 = "smt.int.mod"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %11 = "smt.eq"(%10, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%11) : (!smt.bool) -> ()
    %12 = "smt.int.cmp"(%0, %0) <{pred = 1 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%12) : (!smt.bool) -> ()
    %13 = "smt.int.cmp"(%0, %0) <{pred = 0 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%13) : (!smt.bool) -> ()
    %14 = "smt.int.cmp"(%0, %0) <{pred = 3 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%14) : (!smt.bool) -> ()
    %15 = "smt.int.cmp"(%0, %0) <{pred = 2 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%15) : (!smt.bool) -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept eq_accept_2 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_constraint_on_multiple_params_returning_computed_value(%arg0: !transform.any_op {transform.readonly}) {
    %param_a = transform.param.constant 4 -> !transform.param<i64>
    %param_b = transform.param.constant 32 -> !transform.param<i64>

    %divisor = transform.smt.constrain_params(%param_a, %param_b) : (!transform.param<i64>, !transform.param<i64>) -> (!transform.param<i64>) {
      ^bb0(%var_a: !smt.int, %var_b: !smt.int):
      %divisor = smt.int.div %var_b, %var_a
      %c0 = smt.int.constant 0
      %remainder = smt.int.mod %var_b, %var_a
      %eq = smt.eq %remainder, %c0 : !smt.int
      smt.assert %eq
      smt.yield %divisor : !smt.int
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_constraint_on_multiple_params_returning_computed_value(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.param.constant 4 : i64 -> !transform.param<i64>
    %1 = transform.param.constant 32 : i64 -> !transform.param<i64>
    %2 = transform.smt.constrain_params(%0, %1) : (!transform.param<i64>, !transform.param<i64>) -> !transform.param<i64> {
    ^bb0(%arg1: !smt.int, %arg2: !smt.int):
      %3 = smt.int.div %arg2, %arg1
      %c0 = smt.int.constant 0
      %4 = smt.int.mod %arg2, %arg1
      %5 = smt.eq %4, %c0 : !smt.int
      smt.assert %5
      smt.yield %3 : !smt.int
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "schedule_with_constraint_on_multiple_params_returning_computed_value"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = 4 : i64}> : () -> !transform.param<i64>
    %1 = "transform.param.constant"() <{value = 32 : i64}> : () -> !transform.param<i64>
    %2 = "transform.smt.constrain_params"(%0, %1) ({
    ^bb0(%arg1: !smt.int, %arg2: !smt.int):
      %3 = "smt.int.div"(%arg2, %arg1) : (!smt.int, !smt.int) -> !smt.int
      %4 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
      %5 = "smt.int.mod"(%arg2, %arg1) : (!smt.int, !smt.int) -> !smt.int
      %6 = "smt.eq"(%5, %4) : (!smt.int, !smt.int) -> !smt.bool
      "smt.assert"(%6) : (!smt.bool) -> ()
      "smt.yield"(%3) : (!smt.int) -> ()
    }) : (!transform.param<i64>, !transform.param<i64>) -> !transform.param<i64>
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        reject_verify eq_cover_0 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "schedule_with_param_as_a_bool"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = true}> : () -> !transform.param<i1>
    "transform.smt.constrain_params"(%0) ({
    ^bb0(%arg1: !smt.bool):
      %1 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
      %2 = "smt.int.constant"() <{value = 1 : ui4}> : () -> !smt.int
      %3 = "smt.eq"() : () -> !smt.bool
      %4 = "smt.or"(%arg1, %3) : (!smt.bool, !smt.bool) -> !smt.bool
      "smt.assert"(%4) : (!smt.bool) -> ()
      "smt.yield"() : () -> ()
    }) : (!transform.param<i1>) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            error: r#"'smt.eq' op 'inputs' must have at least size 2, but got 0"#,
        }
    }
}
