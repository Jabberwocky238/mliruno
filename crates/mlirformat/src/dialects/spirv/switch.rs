#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Switch`: Multi-way branch to one of the operand label `<id>`.
///
/// Selector must have a type of OpTypeInt. Selector is compared for equality to
/// the Target literals.
///
/// Default must be the `<id>` of a label. If Selector does not equal any of the
/// Target literals, control flow branches to the Default label `<id>`.
///
/// Target must be alternating scalar integer literals and the `<id>` of a label.
/// If Selector equals a literal, control flow branches to the following label
/// `<id>`. It is invalid for any two literal to be equal to each other. If Selector
/// does not equal any literal, control flow branches to the Default label `<id>`.
/// Each literal is interpreted with the type of Selector: The bit width of
/// Selector’s type is the width of each literal’s type. If this width is not a
/// multiple of 32-bits and the OpTypeInt Signedness is set to 1, the literal values
/// are interpreted as being sign extended.
///
/// If Selector is an OpUndef, behavior is undefined.
///
/// This instruction must be the last instruction in a block.
///
/// #### Example:
///
/// ```mlir
/// spirv.Switch %selector : si32, [
///   default: ^bb1(%a : i32),
///   0: ^bb1(%b : i32),
///   1: ^bb3(%c : i32)
/// ]
/// ```
#[mlir::op(
    "spirv.Switch",
    format = "$selector `:` type($selector) `,` `[` `\\n` custom<SwitchOpCases>(ref(type($selector)),$defaultTarget, $defaultOperands, type($defaultOperands), $literals, $targets, $targetOperands, type($targetOperands)) `]` attr-dict",
    segments = "operands",
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    ods("case_operand_segments" = C::DenseArray {
        elem: Elem::Int(32),
        order: None,
        min: None
    }),
    types(
        "selector" = Tp::Or(&[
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
        ]),
        "defaultOperands" = Tp::Not(&Tp::Token),
        "targetOperands" = Tp::Not(&Tp::Token)
    )
)]
pub struct SwitchOp<'a> {
    #[slot(selector_ty)]
    pub selector: ValueId,
    #[slot(default_operands_ty, name = "defaultOperands")]
    pub default_operands: Vec<ValueId>,
    #[slot(target_operands_ty, name = "targetOperands", groups = "case_operand_segments")]
    pub target_operands: Vec<ValueId>,
    pub literals: Option<Attribute<'a>>,
    #[attr(dense = "i32")]
    pub case_operand_segments: Attribute<'a>,
    #[successor(name = "defaultTarget")]
    pub default_target: BlockId,
    #[successor]
    pub targets: Vec<BlockId>,
    pub selector_ty: Type<'a>,
    pub default_operands_ty: Vec<Type<'a>>,
    pub target_operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept switch_accept_0 {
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
        accept switch_accept_1 {
            input: r#"func.func @selection_switch(%selector: i32) -> () {
  %zero = spirv.Constant 0: i32
  %one = spirv.Constant 1: i32
  %two = spirv.Constant 2: i32
  %three = spirv.Constant 3: i32
  %var = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>

  spirv.mlir.selection {
    spirv.Switch %selector : i32, [
      default: ^default,
      0: ^case0,
      1: ^case1
    ]
  ^default:
    spirv.Store "Function" %var, %one : i32
    spirv.Branch ^merge

  ^case0:
    spirv.Store "Function" %var, %two : i32
    spirv.Branch ^merge

  ^case1:
    spirv.Store "Function" %var, %three : i32
    spirv.Branch ^merge

  ^merge:
    spirv.mlir.merge
  }

  spirv.Return
}
"#,
            custom: r#"module {
  func.func @selection_switch(%arg0: i32) {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst1_i32 = spirv.Constant 1 : i32
    %cst2_i32 = spirv.Constant 2 : i32
    %cst3_i32 = spirv.Constant 3 : i32
    %0 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
    spirv.mlir.selection {
      spirv.Switch %arg0 : i32, [
        default: ^bb1,
        0: ^bb2,
        1: ^bb3
      ]
    ^bb1:  // pred: ^bb0
      spirv.Store "Function" %0, %cst1_i32 : i32
      spirv.Branch ^bb4
    ^bb2:  // pred: ^bb0
      spirv.Store "Function" %0, %cst2_i32 : i32
      spirv.Branch ^bb4
    ^bb3:  // pred: ^bb0
      spirv.Store "Function" %0, %cst3_i32 : i32
      spirv.Branch ^bb4
    ^bb4:  // 3 preds: ^bb1, ^bb2, ^bb3
      spirv.mlir.merge
    }
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "selection_switch"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %1 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %2 = "spirv.Constant"() <{value = 2 : i32}> : () -> i32
    %3 = "spirv.Constant"() <{value = 3 : i32}> : () -> i32
    %4 = "spirv.Variable"(%0) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
    "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
      "spirv.Switch"(%arg0)[^bb1, ^bb2, ^bb3] <{case_operand_segments = array<i32: 0, 0>, literals = dense<[0, 1]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
    ^bb1:  // pred: ^bb0
      "spirv.Store"(%4, %1) : (!spirv.ptr<i32, Function>, i32) -> ()
      "spirv.Branch"()[^bb4] : () -> ()
    ^bb2:  // pred: ^bb0
      "spirv.Store"(%4, %2) : (!spirv.ptr<i32, Function>, i32) -> ()
      "spirv.Branch"()[^bb4] : () -> ()
    ^bb3:  // pred: ^bb0
      "spirv.Store"(%4, %3) : (!spirv.ptr<i32, Function>, i32) -> ()
      "spirv.Branch"()[^bb4] : () -> ()
    ^bb4:  // 3 preds: ^bb1, ^bb2, ^bb3
      "spirv.mlir.merge"() : () -> ()
    }) : () -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept switch_accept_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader], []> {
  spirv.func @selection_switch(%selector: i32) -> () "None" {
    %zero = spirv.Constant 0: i32
    %one = spirv.Constant 1: i32
    %two = spirv.Constant 2: i32
    %three = spirv.Constant 3: i32
    %four = spirv.Constant 4: i32
    %var = spirv.Variable init(%zero) : !spirv.ptr<i32, Function>
    spirv.mlir.selection {
      spirv.Switch %selector : i32, [
        default: ^default,
        0: ^case0,
        1: ^case1,
        2: ^case2
      ]
    ^default:
      spirv.Store "Function" %var, %one : i32
      spirv.Branch ^merge
    ^case0:
      spirv.Store "Function" %var, %two : i32
      spirv.Branch ^merge
    ^case1:
      spirv.Store "Function" %var, %three : i32
      spirv.Branch ^merge
    ^case2:
      spirv.Store "Function" %var, %four : i32
      spirv.Branch ^merge
    ^merge:
      spirv.mlir.merge
    }
    spirv.Return
  }

  spirv.func @main() -> () "None" {
    spirv.Return
  }
  spirv.EntryPoint "GLCompute" @main
  spirv.ExecutionMode @main "LocalSize", 1, 1, 1
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader], []> {
    spirv.func @selection_switch(%arg0: i32) "None" {
      %cst0_i32 = spirv.Constant 0 : i32
      %cst1_i32 = spirv.Constant 1 : i32
      %cst2_i32 = spirv.Constant 2 : i32
      %cst3_i32 = spirv.Constant 3 : i32
      %cst4_i32 = spirv.Constant 4 : i32
      %0 = spirv.Variable init(%cst0_i32) : !spirv.ptr<i32, Function>
      spirv.mlir.selection {
        spirv.Switch %arg0 : i32, [
          default: ^bb1,
          0: ^bb2,
          1: ^bb3,
          2: ^bb4
        ]
      ^bb1:  // pred: ^bb0
        spirv.Store "Function" %0, %cst1_i32 : i32
        spirv.Branch ^bb5
      ^bb2:  // pred: ^bb0
        spirv.Store "Function" %0, %cst2_i32 : i32
        spirv.Branch ^bb5
      ^bb3:  // pred: ^bb0
        spirv.Store "Function" %0, %cst3_i32 : i32
        spirv.Branch ^bb5
      ^bb4:  // pred: ^bb0
        spirv.Store "Function" %0, %cst4_i32 : i32
        spirv.Branch ^bb5
      ^bb5:  // 4 preds: ^bb1, ^bb2, ^bb3, ^bb4
        spirv.mlir.merge
      }
      spirv.Return
    }
    spirv.func @main() "None" {
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @main
    spirv.ExecutionMode @main "LocalSize", 1, 1, 1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "selection_switch"}> ({
    ^bb0(%arg0: i32):
      %0 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %1 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      %2 = "spirv.Constant"() <{value = 2 : i32}> : () -> i32
      %3 = "spirv.Constant"() <{value = 3 : i32}> : () -> i32
      %4 = "spirv.Constant"() <{value = 4 : i32}> : () -> i32
      %5 = "spirv.Variable"(%0) <{storage_class = #spirv.storage_class<Function>}> : (i32) -> !spirv.ptr<i32, Function>
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.Switch"(%arg0)[^bb1, ^bb2, ^bb3, ^bb4] <{case_operand_segments = array<i32: 0, 0, 0>, literals = dense<[0, 1, 2]> : vector<3xi32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
      ^bb1:  // pred: ^bb0
        "spirv.Store"(%5, %1) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.Branch"()[^bb5] : () -> ()
      ^bb2:  // pred: ^bb0
        "spirv.Store"(%5, %2) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.Branch"()[^bb5] : () -> ()
      ^bb3:  // pred: ^bb0
        "spirv.Store"(%5, %3) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.Branch"()[^bb5] : () -> ()
      ^bb4:  // pred: ^bb0
        "spirv.Store"(%5, %4) : (!spirv.ptr<i32, Function>, i32) -> ()
        "spirv.Branch"()[^bb5] : () -> ()
      ^bb5:  // 4 preds: ^bb1, ^bb2, ^bb3, ^bb4
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "main"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @main, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSize>, fn = @main, values = [1 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept switch_cover_0 {
            input: r#"//===----------------------------------------------------------------------===//
// spirv.Switch
//===----------------------------------------------------------------------===//

func.func @switch(%selector: i32) -> () {
  spirv.Switch %selector : i32, [
    default: ^default,
    0: ^case0,
    1: ^case1,
    2: ^case2
  ]
^default:
  spirv.Branch ^merge

^case0:
  spirv.Branch ^merge

^case1:
  spirv.Branch ^merge

^case2:
  spirv.Branch ^merge

^merge:
  spirv.Return
}

func.func @switch_only_default(%selector: i32) -> () {
  spirv.Switch %selector : i32, [
    default: ^default
  ]
^default:
  spirv.Branch ^merge

^merge:
  spirv.Return
}

func.func @switch_operands(%selector : i32, %operand : i32) {
  spirv.Switch %selector : i32, [
    default: ^default(%operand : i32),
    0: ^case0(%operand : i32),
    1: ^case1(%operand : i32)
  ]
^default(%argd : i32):
  spirv.Branch ^merge

^case0(%arg0 : i32):
  spirv.Branch ^merge

^case1(%arg1 : i32):
  spirv.Branch ^merge

^merge:
  spirv.Return
}

func.func @switch_targets_no_literals(%selector: i32) -> () {
  "spirv.Switch"(%selector)[^default, ^target]
    {case_operand_segments = array<i32: 0>,
     operandSegmentSizes = array<i32: 1, 0, 0>} : (i32) -> ()
^default:
  spirv.Branch ^merge

^target:
  spirv.Branch ^merge

^merge:
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @switch(%arg0: i32) {
    spirv.Switch %arg0 : i32, [
      default: ^bb1,
      0: ^bb2,
      1: ^bb3,
      2: ^bb4
    ]
  ^bb1:  // pred: ^bb0
    spirv.Branch ^bb5
  ^bb2:  // pred: ^bb0
    spirv.Branch ^bb5
  ^bb3:  // pred: ^bb0
    spirv.Branch ^bb5
  ^bb4:  // pred: ^bb0
    spirv.Branch ^bb5
  ^bb5:  // 4 preds: ^bb1, ^bb2, ^bb3, ^bb4
    spirv.Return
  }
  func.func @switch_only_default(%arg0: i32) {
    spirv.Switch %arg0 : i32, [
      default: ^bb1]
  ^bb1:  // pred: ^bb0
    spirv.Branch ^bb2
  ^bb2:  // pred: ^bb1
    spirv.Return
  }
  func.func @switch_operands(%arg0: i32, %arg1: i32) {
    spirv.Switch %arg0 : i32, [
      default: ^bb1(%arg1 : i32),
      0: ^bb2(%arg1 : i32),
      1: ^bb3(%arg1 : i32)
    ]
  ^bb1(%0: i32):  // pred: ^bb0
    spirv.Branch ^bb4
  ^bb2(%1: i32):  // pred: ^bb0
    spirv.Branch ^bb4
  ^bb3(%2: i32):  // pred: ^bb0
    spirv.Branch ^bb4
  ^bb4:  // 3 preds: ^bb1, ^bb2, ^bb3
    spirv.Return
  }
  func.func @switch_targets_no_literals(%arg0: i32) {
    spirv.Switch %arg0 : i32, [
      default: ^bb1]
  ^bb1:  // pred: ^bb0
    spirv.Branch ^bb3
  ^bb2:  // pred: ^bb0
    spirv.Branch ^bb3
  ^bb3:  // 2 preds: ^bb1, ^bb2
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "switch"}> ({
  ^bb0(%arg4: i32):
    "spirv.Switch"(%arg4)[^bb1, ^bb2, ^bb3, ^bb4] <{case_operand_segments = array<i32: 0, 0, 0>, literals = dense<[0, 1, 2]> : vector<3xi32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
  ^bb1:  // pred: ^bb0
    "spirv.Branch"()[^bb5] : () -> ()
  ^bb2:  // pred: ^bb0
    "spirv.Branch"()[^bb5] : () -> ()
  ^bb3:  // pred: ^bb0
    "spirv.Branch"()[^bb5] : () -> ()
  ^bb4:  // pred: ^bb0
    "spirv.Branch"()[^bb5] : () -> ()
  ^bb5:  // 4 preds: ^bb1, ^bb2, ^bb3, ^bb4
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "switch_only_default"}> ({
  ^bb0(%arg3: i32):
    "spirv.Switch"(%arg3)[^bb1] <{case_operand_segments = array<i32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
  ^bb1:  // pred: ^bb0
    "spirv.Branch"()[^bb2] : () -> ()
  ^bb2:  // pred: ^bb1
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "switch_operands"}> ({
  ^bb0(%arg1: i32, %arg2: i32):
    "spirv.Switch"(%arg1, %arg2, %arg2, %arg2)[^bb1, ^bb2, ^bb3] <{case_operand_segments = array<i32: 1, 1>, literals = dense<[0, 1]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 1, 2>}> : (i32, i32, i32, i32) -> ()
  ^bb1(%0: i32):  // pred: ^bb0
    "spirv.Branch"()[^bb4] : () -> ()
  ^bb2(%1: i32):  // pred: ^bb0
    "spirv.Branch"()[^bb4] : () -> ()
  ^bb3(%2: i32):  // pred: ^bb0
    "spirv.Branch"()[^bb4] : () -> ()
  ^bb4:  // 3 preds: ^bb1, ^bb2, ^bb3
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "switch_targets_no_literals"}> ({
  ^bb0(%arg0: i32):
    "spirv.Switch"(%arg0)[^bb1, ^bb2] <{case_operand_segments = array<i32: 0>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
  ^bb1:  // pred: ^bb0
    "spirv.Branch"()[^bb3] : () -> ()
  ^bb2:  // pred: ^bb0
    "spirv.Branch"()[^bb3] : () -> ()
  ^bb3:  // 2 preds: ^bb1, ^bb2
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
