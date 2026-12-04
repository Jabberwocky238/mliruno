#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Read;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `smt.distinct %a, %b : t`, as `smt.eq`
#[mlir::op(
    "smt.distinct",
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
pub struct DistinctOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for DistinctOp<'_> {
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
impl<'a> crate::Print<'a> for DistinctOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for DistinctOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let inputs = p.values()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.ty()?;
        let inputs_ty = alloc::vec![ty; inputs.len()];
        let (__inputs, __inputs_ty, __result, __attrs, __loc,) = (inputs, inputs_ty, Type::from_text("!smt.bool").or_else(|e| p.err(e.msg))?, attrs, p.opt_loc()?,);
        let op = DistinctOp { ..Default::default() };
        let state = DistinctOp::state(p, DistinctOpParts { inputs: __inputs, inputs_ty: __inputs_ty, result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for DistinctOp<'a> {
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
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept distinct_upstream {
            input: r#"smt.solver () : () -> () {
  %c0_bv32 = smt.bv.constant #smt.bv<0> : !smt.bv<32>
  %true = smt.constant true
  %false = smt.constant false


  %21 = smt.declare_fun "b" : !smt.bv<32>
  %23 = smt.eq %c0_bv32, %21 : !smt.bv<32>
  smt.assert %23


  %24 = smt.distinct %c0_bv32, %c0_bv32 : !smt.bv<32>
  smt.assert %24


  %20 = smt.declare_fun "a" : !smt.bool
  %38 = smt.ite %20, %c0_bv32, %21 : !smt.bv<32>
  %4 = smt.eq %c0_bv32, %38 : !smt.bv<32>
  smt.assert %4


  %39 = smt.not %true
  %40 = smt.and %39, %true, %false
  %41 = smt.or %40, %39, %true
  %42 = smt.xor %39, %41
  %43 = smt.implies %42, %false
  smt.assert %43


  %44 = smt.declare_fun "func1" : !smt.func<(!smt.bool, !smt.bool) !smt.bool>
  %45 = smt.apply_func %44(%true, %false) : !smt.func<(!smt.bool, !smt.bool) !smt.bool>
  smt.assert %45


  %1 = smt.forall ["a", "b"] {
  ^bb0(%arg2: !smt.int, %arg3: !smt.int):
    %2 = smt.eq %arg2, %arg3 : !smt.int
    smt.yield %2 : !smt.bool
  }
  smt.assert %1


  %2 = smt.exists {
  ^bb0(%arg2: !smt.int, %arg3: !smt.int):
    %3 = smt.eq %arg2, %arg3 : !smt.int
    smt.yield %3 : !smt.bool
  }
  smt.assert %2

  // Test: make sure that open parens from outside quantifier bodies are not
  // propagated into the body.
  %3 = smt.exists {
  ^bb0(%arg2: !smt.int, %arg3: !smt.int):
    %5 = smt.eq %arg2, %arg3 : !smt.int
    smt.yield %5 : !smt.bool
  }
  %5 = smt.exists {
  ^bb0(%arg2: !smt.int, %arg3: !smt.int):
    %6 = smt.eq %arg2, %arg3 : !smt.int
    smt.yield %6 : !smt.bool
  }
  %6 = smt.and %3, %5
  smt.assert %6

  smt.check sat {} unknown {} unsat {}

  smt.reset

  smt.push 1

  smt.pop 1

  smt.set_logic "AUFLIA"

}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %c0_bv32 = smt.bv.constant #smt.bv<0> : !smt.bv<32>
    %true = smt.constant true
    %false = smt.constant false
    %b = smt.declare_fun "b" : !smt.bv<32>
    %0 = smt.eq %c0_bv32, %b : !smt.bv<32>
    smt.assert %0
    %1 = smt.distinct %c0_bv32, %c0_bv32 : !smt.bv<32>
    smt.assert %1
    %a = smt.declare_fun "a" : !smt.bool
    %2 = smt.ite %a, %c0_bv32, %b : !smt.bv<32>
    %3 = smt.eq %c0_bv32, %2 : !smt.bv<32>
    smt.assert %3
    %4 = smt.not %true
    %5 = smt.and %4, %true, %false
    %6 = smt.or %5, %4, %true
    %7 = smt.xor %4, %6
    %8 = smt.implies %7, %false
    smt.assert %8
    %func1 = smt.declare_fun "func1" : !smt.func<(!smt.bool, !smt.bool) !smt.bool>
    %9 = smt.apply_func %func1(%true, %false) : !smt.func<(!smt.bool, !smt.bool) !smt.bool>
    smt.assert %9
    %10 = smt.forall ["a", "b"] {
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %15 = smt.eq %arg0, %arg1 : !smt.int
      smt.yield %15 : !smt.bool
    }
    smt.assert %10
    %11 = smt.exists {
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %15 = smt.eq %arg0, %arg1 : !smt.int
      smt.yield %15 : !smt.bool
    }
    smt.assert %11
    %12 = smt.exists {
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %15 = smt.eq %arg0, %arg1 : !smt.int
      smt.yield %15 : !smt.bool
    }
    %13 = smt.exists {
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %15 = smt.eq %arg0, %arg1 : !smt.int
      smt.yield %15 : !smt.bool
    }
    %14 = smt.and %12, %13
    smt.assert %14
    smt.check sat {
    } unknown {
    } unsat {
    }
    smt.reset
    smt.push 1
    smt.pop 1
    smt.set_logic "AUFLIA"
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.bv.constant"() <{value = #smt.bv<0> : !smt.bv<32>}> : () -> !smt.bv<32>
    %1 = "smt.constant"() <{value = true}> : () -> !smt.bool
    %2 = "smt.constant"() <{value = false}> : () -> !smt.bool
    %3 = "smt.declare_fun"() <{namePrefix = "b"}> : () -> !smt.bv<32>
    %4 = "smt.eq"(%0, %3) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%4) : (!smt.bool) -> ()
    %5 = "smt.distinct"(%0, %0) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%5) : (!smt.bool) -> ()
    %6 = "smt.declare_fun"() <{namePrefix = "a"}> : () -> !smt.bool
    %7 = "smt.ite"(%6, %0, %3) : (!smt.bool, !smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %8 = "smt.eq"(%0, %7) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%8) : (!smt.bool) -> ()
    %9 = "smt.not"(%1) : (!smt.bool) -> !smt.bool
    %10 = "smt.and"(%9, %1, %2) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %11 = "smt.or"(%10, %9, %1) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %12 = "smt.xor"(%9, %11) : (!smt.bool, !smt.bool) -> !smt.bool
    %13 = "smt.implies"(%12, %2) : (!smt.bool, !smt.bool) -> !smt.bool
    "smt.assert"(%13) : (!smt.bool) -> ()
    %14 = "smt.declare_fun"() <{namePrefix = "func1"}> : () -> !smt.func<(!smt.bool, !smt.bool) !smt.bool>
    %15 = "smt.apply_func"(%14, %1, %2) : (!smt.func<(!smt.bool, !smt.bool) !smt.bool>, !smt.bool, !smt.bool) -> !smt.bool
    "smt.assert"(%15) : (!smt.bool) -> ()
    %16 = "smt.forall"() <{boundVarNames = ["a", "b"], weight = 0 : i32}> ({
    ^bb0(%arg6: !smt.int, %arg7: !smt.int):
      %24 = "smt.eq"(%arg6, %arg7) : (!smt.int, !smt.int) -> !smt.bool
      "smt.yield"(%24) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    "smt.assert"(%16) : (!smt.bool) -> ()
    %17 = "smt.exists"() <{weight = 0 : i32}> ({
    ^bb0(%arg4: !smt.int, %arg5: !smt.int):
      %23 = "smt.eq"(%arg4, %arg5) : (!smt.int, !smt.int) -> !smt.bool
      "smt.yield"(%23) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    "smt.assert"(%17) : (!smt.bool) -> ()
    %18 = "smt.exists"() <{weight = 0 : i32}> ({
    ^bb0(%arg2: !smt.int, %arg3: !smt.int):
      %22 = "smt.eq"(%arg2, %arg3) : (!smt.int, !smt.int) -> !smt.bool
      "smt.yield"(%22) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    %19 = "smt.exists"() <{weight = 0 : i32}> ({
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %21 = "smt.eq"(%arg0, %arg1) : (!smt.int, !smt.int) -> !smt.bool
      "smt.yield"(%21) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    %20 = "smt.and"(%18, %19) : (!smt.bool, !smt.bool) -> !smt.bool
    "smt.assert"(%20) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.reset"() : () -> ()
    "smt.push"() <{count = 1 : i32}> : () -> ()
    "smt.pop"() <{count = 1 : i32}> : () -> ()
    "smt.set_logic"() <{logic = "AUFLIA"}> : () -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify distinct_cover_0 {
            input: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.bv.constant"() <{value = #smt.bv<0> : !smt.bv<32>}> : () -> !smt.bv<32>
    %1 = "smt.constant"() <{value = true}> : () -> !smt.bool
    %2 = "smt.constant"() <{value = false}> : () -> !smt.bool
    %3 = "smt.declare_fun"() <{namePrefix = "b"}> : () -> !smt.bv<32>
    %4 = "smt.eq"(%0, %3) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%4) : (!smt.bool) -> ()
    %5 = "smt.distinct"() : () -> !smt.bool
    "smt.assert"(%5) : (!smt.bool) -> ()
    %6 = "smt.declare_fun"() <{namePrefix = "a"}> : () -> !smt.bool
    %7 = "smt.ite"(%6, %0, %3) : (!smt.bool, !smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %8 = "smt.eq"(%0, %7) : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%8) : (!smt.bool) -> ()
    %9 = "smt.not"(%1) : (!smt.bool) -> !smt.bool
    %10 = "smt.and"(%9, %1, %2) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %11 = "smt.or"(%10, %9, %1) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %12 = "smt.xor"(%9, %11) : (!smt.bool, !smt.bool) -> !smt.bool
    %13 = "smt.implies"(%12, %2) : (!smt.bool, !smt.bool) -> !smt.bool
    "smt.assert"(%13) : (!smt.bool) -> ()
    %14 = "smt.declare_fun"() <{namePrefix = "func1"}> : () -> !smt.func<(!smt.bool, !smt.bool) !smt.bool>
    %15 = "smt.apply_func"(%14, %1, %2) : (!smt.func<(!smt.bool, !smt.bool) !smt.bool>, !smt.bool, !smt.bool) -> !smt.bool
    "smt.assert"(%15) : (!smt.bool) -> ()
    %16 = "smt.forall"() <{boundVarNames = ["a", "b"], weight = 0 : i32}> ({
    ^bb0(%arg6: !smt.int, %arg7: !smt.int):
      %24 = "smt.eq"(%arg6, %arg7) : (!smt.int, !smt.int) -> !smt.bool
      "smt.yield"(%24) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    "smt.assert"(%16) : (!smt.bool) -> ()
    %17 = "smt.exists"() <{weight = 0 : i32}> ({
    ^bb0(%arg4: !smt.int, %arg5: !smt.int):
      %23 = "smt.eq"(%arg4, %arg5) : (!smt.int, !smt.int) -> !smt.bool
      "smt.yield"(%23) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    "smt.assert"(%17) : (!smt.bool) -> ()
    %18 = "smt.exists"() <{weight = 0 : i32}> ({
    ^bb0(%arg2: !smt.int, %arg3: !smt.int):
      %22 = "smt.eq"(%arg2, %arg3) : (!smt.int, !smt.int) -> !smt.bool
      "smt.yield"(%22) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    %19 = "smt.exists"() <{weight = 0 : i32}> ({
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %21 = "smt.eq"(%arg0, %arg1) : (!smt.int, !smt.int) -> !smt.bool
      "smt.yield"(%21) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    %20 = "smt.and"(%18, %19) : (!smt.bool, !smt.bool) -> !smt.bool
    "smt.assert"(%20) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.reset"() : () -> ()
    "smt.push"() <{count = 1 : i32}> : () -> ()
    "smt.pop"() <{count = 1 : i32}> : () -> ()
    "smt.set_logic"() <{logic = "AUFLIA"}> : () -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'smt.distinct' op 'inputs' must have at least size 2, but got 0"#,
        }
    }
}
