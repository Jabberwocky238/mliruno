#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `spirv.mlir.selection control(Flatten) -> i32 { .. }`
#[mlir::op(
    "spirv.mlir.selection",
    custom,
    results(results),
    ods("selection_control" = C::Dialect("spirv.selection_control")),
    types("results" = Tp::Not(&Tp::Token))
)]
pub struct SelectionOp<'a> {
    #[attr(dialect = "spirv.selection_control")]
    pub selection_control: Attribute<'a>,
    pub body: crate::RegionId,
    pub results: Vec<crate::Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for SelectionOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let Some(control) = case_in(&self.selection_control, "spirv.selection_control") else { return self.print_generic(p) };
        if !self.attrs.is_empty() || control.contains('|') || p.entry_args(self.body).is_some_and(|a| !a.is_empty()) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write_structured(p, Some(control), &self.results, self.body)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for SelectionOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for SelectionOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let (selection_control, results, body) = structured(p, "spirv.selection_control")?;
        let (__selection_control, __body, __results, __attrs, __loc,) = (selection_control, body, results, Vec::new(), p.opt_loc()?,);
        let op = SelectionOp { selection_control: __selection_control, ..Default::default() };
        let state = SelectionOp::state(p, SelectionOpParts { body: __body, results: __results }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_selection_accept_0 {
            input: r#"func.func @empty_region() -> () {
  spirv.mlir.selection {
  }
  return
}
"#,
            custom: r#"module {
  func.func @empty_region() {
    spirv.mlir.selection {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "empty_region"}> ({
    "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_selection_accept_1 {
            input: r#"func.func @selection_with_control() -> () {
  spirv.mlir.selection control(Flatten) {
  }
  return
}
"#,
            custom: r#"module {
  func.func @selection_with_control() {
    spirv.mlir.selection control(Flatten) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "selection_with_control"}> ({
    "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<Flatten>}> ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_selection_accept_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @switch_default_only(%cond: i32) -> () "None" {
    spirv.mlir.selection {
      spirv.Switch %cond : i32, [
        default: ^default
      ]

    ^default:
      spirv.Branch ^merge

    ^merge:
      spirv.mlir.merge
    }
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @switch_default_only(%arg0: i32) "None" {
      spirv.mlir.selection {
        spirv.Switch %arg0 : i32, [
          default: ^bb1]
      ^bb1:  // pred: ^bb0
        spirv.Branch ^bb2
      ^bb2:  // pred: ^bb1
        spirv.mlir.merge
      }
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "switch_default_only"}> ({
    ^bb0(%arg0: i32):
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.Switch"(%arg0)[^bb1] <{case_operand_segments = array<i32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
      ^bb1:  // pred: ^bb0
        "spirv.Branch"()[^bb2] : () -> ()
      ^bb2:  // pred: ^bb1
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify mlir_selection_reject_verify_3 {
            input: r#"func.func @wrong_merge_block() -> () {
  spirv.mlir.selection {
    spirv.Return
  }
  return
}
"#,
            error: r#"'spirv.mlir.selection' op last block must be the merge block with only one 'spirv.mlir.merge' op"#,
        }
        reject_verify mlir_selection_reject_verify_4 {
            input: r#"func.func @missing_entry_block() -> () {
  spirv.mlir.selection {
    spirv.mlir.merge
  }
  return
}
"#,
            error: r#"'spirv.mlir.selection' op must have a selection header block"#,
        }
        accept mlir_selection_cover_0 {
            input: r#"func.func @selection_yield(%cond: i1) -> () {
  %zero = spirv.Constant 0: i32
  %var1 = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>
  %var2 = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>

  %yield:2 = spirv.mlir.selection -> i32, i32 {
    spirv.BranchConditional %cond, ^then, ^else

  ^then:
    %one = spirv.Constant 1: i32
    %three = spirv.Constant 3: i32
    spirv.Branch ^merge(%one, %three : i32, i32)

  ^else:
    %two = spirv.Constant 2: i32
    %four = spirv.Constant 4 : i32
    spirv.Branch ^merge(%two, %four : i32, i32)

  ^merge(%merged_1_2: i32, %merged_3_4: i32):
    spirv.mlir.merge %merged_1_2, %merged_3_4 : i32, i32
  }

  spirv.Store "Function" %var1, %yield#0 : i32
  spirv.Store "Function" %var2, %yield#1 : i32

  spirv.Return
}
"#,
            custom: r#"module {
  func.func @selection_yield(%arg0: i1) {
    %cst0_i32 = spirv.Constant 0 : i32
    %0 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
    %1 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
    %2:2 = spirv.mlir.selection -> i32, i32 {
      spirv.BranchConditional %arg0, ^bb1, ^bb2
    ^bb1:  // pred: ^bb0
      %cst1_i32 = spirv.Constant 1 : i32
      %cst3_i32 = spirv.Constant 3 : i32
      spirv.Branch ^bb3(%cst1_i32, %cst3_i32 : i32, i32)
    ^bb2:  // pred: ^bb0
      %cst2_i32 = spirv.Constant 2 : i32
      %cst4_i32 = spirv.Constant 4 : i32
      spirv.Branch ^bb3(%cst2_i32, %cst4_i32 : i32, i32)
    ^bb3(%3: i32, %4: i32):  // 2 preds: ^bb1, ^bb2
      spirv.mlir.merge %3, %4 : i32, i32
    }
    spirv.Store "Function" %0, %2#0 : i32
    spirv.Store "Function" %1, %2#1 : i32
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "selection_yield"}> ({
  ^bb0(%arg0: i1):
    %0 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %1 = "spirv.Variable"(%0) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
    %2 = "spirv.Variable"(%0) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
    %3:2 = "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
      "spirv.BranchConditional"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb1:  // pred: ^bb0
      %4 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      %5 = "spirv.Constant"() <{value = 3 : i32}> : () -> i32
      "spirv.Branch"(%4, %5)[^bb3] : (i32, i32) -> ()
    ^bb2:  // pred: ^bb0
      %6 = "spirv.Constant"() <{value = 2 : i32}> : () -> i32
      %7 = "spirv.Constant"() <{value = 4 : i32}> : () -> i32
      "spirv.Branch"(%6, %7)[^bb3] : (i32, i32) -> ()
    ^bb3(%8: i32, %9: i32):  // 2 preds: ^bb1, ^bb2
      "spirv.mlir.merge"(%8, %9) : (i32, i32) -> ()
    }) : () -> (i32, i32)
    "spirv.Store"(%1, %3#0) : (!spirv.ptr<i32, Function>, i32) -> ()
    "spirv.Store"(%2, %3#1) : (!spirv.ptr<i32, Function>, i32) -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
