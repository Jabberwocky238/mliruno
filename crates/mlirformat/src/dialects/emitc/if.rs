#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `emitc.if %c { .. } else { .. } {attrs}` (EmitC.cpp): the `emitc.yield`s left out, the else
/// region where it has a block
#[mlir::op(
    "emitc.if",
    default_dialect = "emitc",
    custom,
    traits(
        HasRecursiveMemoryEffects,
        NoRegionArguments,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::emitc::YieldOp
    ),
    kinds(operands = [K::Integer]),
    types("condition" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct IfOp<'a> {
    #[slot(condition_ty)]
    pub condition: crate::ValueId,
    #[region(name = "thenRegion")]
    pub then_region: crate::RegionId,
    #[region(name = "elseRegion")]
    pub else_region: crate::RegionId,
    #[dtype(is = i1)]
    pub condition_ty: crate::Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for IfOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.condition)?;
        p.write_char(' ')?;
        p.region_body(self.then_region, "emitc.yield")?;
        if !p.region_empty(self.else_region) {
            p.write_str(" else ")?;
            p.region_body(self.else_region, "emitc.yield")?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for IfOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for IfOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let condition = p.value()?;
        let then_region = p.region()?;
        p.close_region(then_region, "emitc.yield");
        let else_region = if p.eat_kw("else") {
            let r = p.region()?;
            p.close_region(r, "emitc.yield");
            r
        } else {
            p.empty_region()
        };
        let attrs = p.opt_dict()?;
        let (__condition, __then_region, __else_region, __condition_ty, __attrs, __loc,) = (condition, then_region, else_region, crate::Type::I1, attrs, p.opt_loc()?,);
        let op = IfOp { ..Default::default() };
        let state = IfOp::state(p, IfOpParts { condition: __condition, then_region: __then_region, else_region: __else_region, condition_ty: __condition_ty }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept if_accept_0 {
            input: r#"func.func @no_extra_semicolon(%arg0: i1) {
  emitc.if %arg0 {
    emitc.include "myheader.h"
    emitc.if %arg0 {
    }
    emitc.verbatim "return;"
  }
  return
}
"#,
            custom: r#"module {
  func.func @no_extra_semicolon(%arg0: i1) {
    emitc.if %arg0 {
      include "myheader.h"
      if %arg0 {
      }
      verbatim "return;"
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "no_extra_semicolon"}> ({
  ^bb0(%arg0: i1):
    "emitc.if"(%arg0) ({
      "emitc.include"() <{include = "myheader.h"}> : () -> ()
      "emitc.if"(%arg0) ({
        "emitc.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "emitc.verbatim"() <{value = "return;"}> : () -> ()
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept if_accept_1 {
            input: r#"func.func @test_if(%arg0: i1, %arg1: f32) {
  emitc.if %arg0 {
     %0 = emitc.call_opaque "func_const"(%arg1) : (f32) -> i32
  }
  return
}



func.func @test_if_else(%arg0: i1, %arg1: f32) {
  emitc.if %arg0 {
    %0 = emitc.call_opaque "func_true"(%arg1) : (f32) -> i32
  } else {
    %0 = emitc.call_opaque "func_false"(%arg1) : (f32) -> i32
  }
  return
}



func.func @test_if_yield(%arg0: i1, %arg1: f32) {
  %0 = "emitc.constant"() <{value = 0 : i8}> : () -> i8
  %x = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
  %y = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f64>
  emitc.if %arg0 {
    %1 = emitc.call_opaque "func_true_1"(%arg1) : (f32) -> i32
    %2 = emitc.call_opaque "func_true_2"(%arg1) : (f32) -> f64
    emitc.assign %1 : i32 to %x : !emitc.lvalue<i32>
    emitc.assign %2 : f64 to %y : !emitc.lvalue<f64>
  } else {
    %1 = emitc.call_opaque "func_false_1"(%arg1) : (f32) -> i32
    %2 = emitc.call_opaque "func_false_2"(%arg1) : (f32) -> f64
    emitc.assign %1 : i32 to %x : !emitc.lvalue<i32>
    emitc.assign %2 : f64 to %y : !emitc.lvalue<f64>
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_if(%arg0: i1, %arg1: f32) {
    emitc.if %arg0 {
      %0 = call_opaque "func_const"(%arg1)  : (f32) -> i32
    }
    return
  }
  func.func @test_if_else(%arg0: i1, %arg1: f32) {
    emitc.if %arg0 {
      %0 = call_opaque "func_true"(%arg1)  : (f32) -> i32
    } else {
      %0 = call_opaque "func_false"(%arg1)  : (f32) -> i32
    }
    return
  }
  func.func @test_if_yield(%arg0: i1, %arg1: f32) {
    %0 = "emitc.constant"() <{value = 0 : i8}> : () -> i8
    %1 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    %2 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f64>
    emitc.if %arg0 {
      %3 = call_opaque "func_true_1"(%arg1)  : (f32) -> i32
      %4 = call_opaque "func_true_2"(%arg1)  : (f32) -> f64
      assign %3 : i32 to %1 : <i32>
      assign %4 : f64 to %2 : <f64>
    } else {
      %3 = call_opaque "func_false_1"(%arg1)  : (f32) -> i32
      %4 = call_opaque "func_false_2"(%arg1)  : (f32) -> f64
      assign %3 : i32 to %1 : <i32>
      assign %4 : f64 to %2 : <f64>
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if"}> ({
  ^bb0(%arg4: i1, %arg5: f32):
    "emitc.if"(%arg4) ({
      %9 = "emitc.call_opaque"(%arg5) <{callee = "func_const"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_else"}> ({
  ^bb0(%arg2: i1, %arg3: f32):
    "emitc.if"(%arg2) ({
      %8 = "emitc.call_opaque"(%arg3) <{callee = "func_true"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }, {
      %7 = "emitc.call_opaque"(%arg3) <{callee = "func_false"}> : (f32) -> i32
      "emitc.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if_yield"}> ({
  ^bb0(%arg0: i1, %arg1: f32):
    %0 = "emitc.constant"() <{value = 0 : i8}> : () -> i8
    %1 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    %2 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<f64>
    "emitc.if"(%arg0) ({
      %5 = "emitc.call_opaque"(%arg1) <{callee = "func_true_1"}> : (f32) -> i32
      %6 = "emitc.call_opaque"(%arg1) <{callee = "func_true_2"}> : (f32) -> f64
      "emitc.assign"(%1, %5) : (!emitc.lvalue<i32>, i32) -> ()
      "emitc.assign"(%2, %6) : (!emitc.lvalue<f64>, f64) -> ()
      "emitc.yield"() : () -> ()
    }, {
      %3 = "emitc.call_opaque"(%arg1) <{callee = "func_false_1"}> : (f32) -> i32
      %4 = "emitc.call_opaque"(%arg1) <{callee = "func_false_2"}> : (f32) -> f64
      "emitc.assign"(%1, %3) : (!emitc.lvalue<i32>, i32) -> ()
      "emitc.assign"(%2, %4) : (!emitc.lvalue<f64>, f64) -> ()
      "emitc.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
