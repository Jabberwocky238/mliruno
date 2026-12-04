#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.mlir.merge`: A special terminator for merging a structured selection/loop.
///
/// We use `spirv.mlir.selection`/`spirv.mlir.loop` for modelling structured selection/loop.
/// This op is a terminator used inside their regions to mean jumping to the
/// merge point, which is the next op following the `spirv.mlir.selection` or
/// `spirv.mlir.loop` op. This op does not have a corresponding instruction in the
/// SPIR-V binary format; it's solely for structural purpose.
///
/// The instruction is also used to yield values from inside the selection/loop region
/// to the outside, as values that were sunk into the region cannot otherwise escape it.
#[mlir::op(
    "spirv.mlir.merge",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [
            crate::dialects::spirv::SelectionOp,
            crate::dialects::spirv::LoopOp
        ],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("operands" = Tp::Not(&Tp::Token))
)]
pub struct MergeOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_merge_accept_0 {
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
        accept mlir_merge_accept_1 {
            input: r#"func.func @selection(%cond: i1) -> () {
  %zero = spirv.Constant 0: i32
  %one = spirv.Constant 1: i32
  %var = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>

  spirv.mlir.selection {
    spirv.BranchConditional %cond, ^then, ^merge

  ^then:
    spirv.Store "Function" %var, %one : i32
    spirv.Branch ^merge

  ^merge:
    spirv.mlir.merge
  }

  spirv.Return
}
"#,
            custom: r#"module {
  func.func @selection(%arg0: i1) {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst1_i32 = spirv.Constant 1 : i32
    %0 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
    spirv.mlir.selection {
      spirv.BranchConditional %arg0, ^bb1, ^bb2
    ^bb1:  // pred: ^bb0
      spirv.Store "Function" %0, %cst1_i32 : i32
      spirv.Branch ^bb2
    ^bb2:  // 2 preds: ^bb0, ^bb1
      spirv.mlir.merge
    }
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "selection"}> ({
  ^bb0(%arg0: i1):
    %0 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %1 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %2 = "spirv.Variable"(%0) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
    "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
      "spirv.BranchConditional"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb1:  // pred: ^bb0
      "spirv.Store"(%2, %1) : (!spirv.ptr<i32, Function>, i32) -> ()
      "spirv.Branch"()[^bb2] : () -> ()
    ^bb2:  // 2 preds: ^bb0, ^bb1
      "spirv.mlir.merge"() : () -> ()
    }) : () -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_merge_accept_2 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @callee(%cond : i1) -> () "None" {
    spirv.mlir.selection {
      spirv.BranchConditional %cond, ^then, ^merge
    ^then:
      spirv.Return
    ^merge:
      spirv.mlir.merge
    }
    spirv.Return
  }

  spirv.func @calling_selection_ret_func() "None" {
    %0 = spirv.Constant true
    spirv.FunctionCall @callee(%0) : (i1) -> ()
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @callee(%arg0: i1) "None" {
      spirv.mlir.selection {
        spirv.BranchConditional %arg0, ^bb1, ^bb2
      ^bb1:  // pred: ^bb0
        spirv.Return
      ^bb2:  // pred: ^bb0
        spirv.mlir.merge
      }
      spirv.Return
    }
    spirv.func @calling_selection_ret_func() "None" {
      %true = spirv.Constant true
      spirv.FunctionCall @callee(%true) : (i1) -> ()
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> (), sym_name = "callee"}> ({
    ^bb0(%arg0: i1):
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.BranchConditional"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb1:  // pred: ^bb0
        "spirv.Return"() : () -> ()
      ^bb2:  // pred: ^bb0
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "calling_selection_ret_func"}> ({
      %0 = "spirv.Constant"() <{value = true}> : () -> i1
      "spirv.FunctionCall"(%0) <{callee = @callee}> : (i1) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify mlir_merge_reject_verify_3 {
            input: r#"func.func @merge() -> () {
  spirv.mlir.merge
}
"#,
            error: r#"'spirv.mlir.merge' op expects parent op to be one of 'spirv.mlir.selection, spirv.mlir.loop'"#,
        }
        accept mlir_merge_cover_0 {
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
