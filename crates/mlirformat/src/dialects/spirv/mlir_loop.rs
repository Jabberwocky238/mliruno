#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `spirv.mlir.loop control(Unroll) -> i32 { .. }`
#[mlir::op(
    "spirv.mlir.loop",
    custom,
    results(results),
    ods("loop_control" = C::Dialect("spirv.loop_control")),
    types("results" = Tp::Not(&Tp::Token))
)]
pub struct LoopOp<'a> {
    #[attr(dialect = "spirv.loop_control")]
    pub loop_control: Attribute<'a>,
    pub body: crate::RegionId,
    pub results: Vec<crate::Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for LoopOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let Some(control) = case_in(&self.loop_control, "spirv.loop_control") else { return self.print_generic(p) };
        if !self.attrs.is_empty() || control.contains('|') || p.entry_args(self.body).is_some_and(|a| !a.is_empty()) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write_structured(p, Some(control), &self.results, self.body)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for LoopOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for LoopOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let (loop_control, results, body) = structured(p, "spirv.loop_control")?;
        let (__loop_control, __body, __results, __attrs, __loc,) = (loop_control, body, results, Vec::new(), p.opt_loc()?,);
        let op = LoopOp { loop_control: __loop_control, ..Default::default() };
        let state = LoopOp::state(p, LoopOpParts { body: __body, results: __results }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_loop_accept_0 {
            input: r#"func.func @empty_region() -> () {
  spirv.mlir.loop {
  }
  return
}
"#,
            custom: r#"module {
  func.func @empty_region() {
    spirv.mlir.loop {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "empty_region"}> ({
    "spirv.mlir.loop"() <{loop_control = #spirv.loop_control<None>}> ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_loop_accept_1 {
            input: r#"func.func @loop_with_control() -> () {
  spirv.mlir.loop control(Unroll) {
  }
  return
}
"#,
            custom: r#"module {
  func.func @loop_with_control() {
    spirv.mlir.loop control(Unroll) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "loop_with_control"}> ({
    "spirv.mlir.loop"() <{loop_control = #spirv.loop_control<Unroll>}> ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_loop_accept_2 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @empty_loop() "None" {
    spirv.mlir.loop {
    }
    spirv.Return
  }

  spirv.func @infinite_loop(%count : i32) -> () "None" {
    spirv.mlir.loop {
      spirv.Branch ^header
    ^header:
      %cond = spirv.Constant true
      spirv.BranchConditional %cond, ^body, ^merge
    ^body:
      spirv.Branch ^continue
    ^continue:
      spirv.Branch ^header
    ^merge:
      spirv.mlir.merge
    }
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @empty_loop() "None" {
      spirv.mlir.loop {
      }
      spirv.Return
    }
    spirv.func @infinite_loop(%arg0: i32) "None" {
      spirv.mlir.loop {
        spirv.Branch ^bb1
      ^bb1:  // 2 preds: ^bb0, ^bb3
        %true = spirv.Constant true
        spirv.BranchConditional %true, ^bb2, ^bb4
      ^bb2:  // pred: ^bb1
        spirv.Branch ^bb3
      ^bb3:  // pred: ^bb2
        spirv.Branch ^bb1
      ^bb4:  // pred: ^bb1
        spirv.mlir.merge
      }
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "empty_loop"}> ({
      "spirv.mlir.loop"() <{loop_control = #spirv.loop_control<None>}> ({
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "infinite_loop"}> ({
    ^bb0(%arg0: i32):
      "spirv.mlir.loop"() <{loop_control = #spirv.loop_control<None>}> ({
        "spirv.Branch"()[^bb1] : () -> ()
      ^bb1:  // 2 preds: ^bb0, ^bb3
        %0 = "spirv.Constant"() <{value = true}> : () -> i1
        "spirv.BranchConditional"(%0)[^bb2, ^bb4] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb2:  // pred: ^bb1
        "spirv.Branch"()[^bb3] : () -> ()
      ^bb3:  // pred: ^bb2
        "spirv.Branch"()[^bb1] : () -> ()
      ^bb4:  // pred: ^bb1
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify mlir_loop_reject_verify_3 {
            input: r#"func.func @wrong_merge_block() -> () {
  spirv.mlir.loop {
    spirv.Return
  }
  return
}
"#,
            error: r#"'spirv.mlir.loop' op last block must be the merge block with only one 'spirv.mlir.merge' op"#,
        }
        reject_verify mlir_loop_reject_verify_4 {
            input: r#"func.func @missing_entry_block() -> () {
  spirv.mlir.loop {
    spirv.mlir.merge
  }
  return
}
"#,
            error: r#"'spirv.mlir.loop' op must have an entry block branching to the loop header block"#,
        }
        accept mlir_loop_cover_0 {
            input: r#"func.func @loop_yield(%count : i32) -> () {
  %zero = spirv.Constant 0: i32
  %one = spirv.Constant 1: i32
  %var = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>

  %final_i = spirv.mlir.loop -> i32 {
    spirv.Branch ^header(%zero: i32)

  ^header(%i : i32):
    %cmp = spirv.SLessThan %i, %count : i32
    spirv.BranchConditional %cmp, ^body, ^merge

  ^body:
    spirv.Branch ^continue

  ^continue:
    %new_i = spirv.IAdd %i, %one : i32
    spirv.Branch ^header(%new_i: i32)

  ^merge:
    spirv.mlir.merge %i : i32
  }

  spirv.Store "Function" %var, %final_i : i32

  return
}
"#,
            custom: r#"module {
  func.func @loop_yield(%arg0: i32) {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst1_i32 = spirv.Constant 1 : i32
    %0 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
    %1 = spirv.mlir.loop -> i32 {
      spirv.Branch ^bb1(%cst0_i32 : i32)
    ^bb1(%2: i32):  // 2 preds: ^bb0, ^bb3
      %3 = spirv.SLessThan %2, %arg0 : i32
      spirv.BranchConditional %3, ^bb2, ^bb4
    ^bb2:  // pred: ^bb1
      spirv.Branch ^bb3
    ^bb3:  // pred: ^bb2
      %4 = spirv.IAdd %2, %cst1_i32 : i32
      spirv.Branch ^bb1(%4 : i32)
    ^bb4:  // pred: ^bb1
      spirv.mlir.merge %2 : i32
    }
    spirv.Store "Function" %0, %1 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "loop_yield"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %1 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %2 = "spirv.Variable"(%0) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
    %3 = "spirv.mlir.loop"() <{loop_control = #spirv.loop_control<None>}> ({
      "spirv.Branch"(%0)[^bb1] : (i32) -> ()
    ^bb1(%4: i32):  // 2 preds: ^bb0, ^bb3
      %5 = "spirv.SLessThan"(%4, %arg0) : (i32, i32) -> i1
      "spirv.BranchConditional"(%5)[^bb2, ^bb4] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      "spirv.Branch"()[^bb3] : () -> ()
    ^bb3:  // pred: ^bb2
      %6 = "spirv.IAdd"(%4, %1) : (i32, i32) -> i32
      "spirv.Branch"(%6)[^bb1] : (i32) -> ()
    ^bb4:  // pred: ^bb1
      "spirv.mlir.merge"(%4) : (i32) -> ()
    }) : () -> i32
    "spirv.Store"(%2, %3) : (!spirv.ptr<i32, Function>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
