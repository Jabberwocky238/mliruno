#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SpecConstantOperation`: Declare a new specialization constant that results from doing an operation.
///
/// This op declares a SPIR-V specialization constant that results from
/// doing an operation on other constants (specialization or otherwise).
///
/// In the `spv` dialect, this op is modelled as follows:
///
/// ```text
/// spv-spec-constant-operation-op ::= `spirv.SpecConstantOperation` `wraps`
///                                      generic-spirv-op `:` function-type
/// ```
///
/// In particular, an `spirv.SpecConstantOperation` contains exactly one
/// region. In turn, that region, contains exactly 2 instructions:
/// - One of SPIR-V's instructions that are allowed within an
/// OpSpecConstantOp.
/// - An `spirv.mlir.yield` instruction as the terminator.
///
/// The following SPIR-V instructions are valid:
/// - OpSConvert,
/// - OpUConvert,
/// - OpFConvert,
/// - OpSNegate,
/// - OpNot,
/// - OpIAdd,
/// - OpISub,
/// - OpIMul,
/// - OpUDiv,
/// - OpSDiv,
/// - OpUMod,
/// - OpSRem,
/// - OpSMod
/// - OpShiftRightLogical,
/// - OpShiftRightArithmetic,
/// - OpShiftLeftLogical
/// - OpBitwiseOr,
/// - OpBitwiseXor,
/// - OpBitwiseAnd
/// - OpVectorShuffle,
/// - OpCompositeExtract,
/// - OpCompositeInsert
/// - OpLogicalOr,
/// - OpLogicalAnd,
/// - OpLogicalNot,
/// - OpLogicalEqual,
/// - OpLogicalNotEqual
/// - OpSelect
/// - OpIEqual,
/// - OpINotEqual
/// - OpULessThan,
/// - OpSLessThan
/// - OpUGreaterThan,
/// - OpSGreaterThan
/// - OpULessThanEqual,
/// - OpSLessThanEqual
/// - OpUGreaterThanEqual,
/// - OpSGreaterThanEqual
///
/// TODO Add capability-specific ops when supported.
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Constant 1: i32
/// %1 = spirv.Constant 1: i32
///
/// %2 = spirv.SpecConstantOperation wraps "spirv.IAdd"(%0, %1) : (i32, i32) -> i32
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "spirv.SpecConstantOperation",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp
    ),
    effects(),
    types("result" = Tp::Not(&Tp::Token))
)]
pub struct SpecConstantOperationOp<'a> {
    pub body: RegionId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept specconstantoperation_accept_0 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @foo() -> i32 "None" {
    %0 = spirv.Constant 1: i32
    %1 = spirv.Constant 1: i32

    %2 = spirv.SpecConstantOperation wraps "spirv.IAdd"(%0, %1) : (i32, i32) -> i32

    spirv.ReturnValue %2 : i32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @foo() -> i32 "None" {
      %cst1_i32 = spirv.Constant 1 : i32
      %cst1_i32_0 = spirv.Constant 1 : i32
      %0 = spirv.SpecConstantOperation wraps "spirv.IAdd"(%cst1_i32, %cst1_i32_0) : (i32, i32) -> i32
      spirv.ReturnValue %0 : i32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i32, sym_name = "foo"}> ({
      %0 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      %1 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      %2 = "spirv.SpecConstantOperation"() ({
        %3 = "spirv.IAdd"(%0, %1) : (i32, i32) -> i32
        "spirv.mlir.yield"(%3) : (i32) -> ()
      }) : () -> i32
      "spirv.ReturnValue"(%2) : (i32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept specconstantoperation_accept_1 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.SpecConstant @sc = 42 : i32

  spirv.func @foo() -> i32 "None" {
    %0 = spirv.mlir.referenceof @sc : i32
    %1 = spirv.SpecConstantOperation wraps "spirv.ISub"(%0, %0) : (i32, i32) -> i32
    spirv.ReturnValue %1 : i32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.SpecConstant @sc = 42 : i32
    spirv.func @foo() -> i32 "None" {
      %0 = spirv.mlir.referenceof @sc : i32
      %1 = spirv.SpecConstantOperation wraps "spirv.ISub"(%0, %0) : (i32, i32) -> i32
      spirv.ReturnValue %1 : i32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.SpecConstant"() <{default_value = 42 : i32, sym_name = "sc"}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i32, sym_name = "foo"}> ({
      %0 = "spirv.mlir.referenceof"() <{spec_const = @sc}> : () -> i32
      %1 = "spirv.SpecConstantOperation"() ({
        %2 = "spirv.ISub"(%0, %0) : (i32, i32) -> i32
        "spirv.mlir.yield"(%2) : (i32) -> ()
      }) : () -> i32
      "spirv.ReturnValue"(%1) : (i32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept specconstantoperation_accept_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {

  spirv.SpecConstant @sc_i32_1 = 1 : i32

  spirv.func @use_composite() -> (i32) "None" {




    %0 = spirv.mlir.referenceof @sc_i32_1 : i32
    %1 = spirv.Constant 0 : i32
    %2 = spirv.SpecConstantOperation wraps "spirv.ISub"(%0, %1) : (i32, i32) -> i32

    %3 = spirv.SpecConstantOperation wraps "spirv.IMul"(%2, %2) : (i32, i32) -> i32

    spirv.ReturnValue %3 : i32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.SpecConstant @sc_i32_1 = 1 : i32
    spirv.func @use_composite() -> i32 "None" {
      %0 = spirv.mlir.referenceof @sc_i32_1 : i32
      %cst0_i32 = spirv.Constant 0 : i32
      %1 = spirv.SpecConstantOperation wraps "spirv.ISub"(%0, %cst0_i32) : (i32, i32) -> i32
      %2 = spirv.SpecConstantOperation wraps "spirv.IMul"(%1, %1) : (i32, i32) -> i32
      spirv.ReturnValue %2 : i32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.SpecConstant"() <{default_value = 1 : i32, sym_name = "sc_i32_1"}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i32, sym_name = "use_composite"}> ({
      %0 = "spirv.mlir.referenceof"() <{spec_const = @sc_i32_1}> : () -> i32
      %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %2 = "spirv.SpecConstantOperation"() ({
        %5 = "spirv.ISub"(%0, %1) : (i32, i32) -> i32
        "spirv.mlir.yield"(%5) : (i32) -> ()
      }) : () -> i32
      %3 = "spirv.SpecConstantOperation"() ({
        %4 = "spirv.IMul"(%2, %2) : (i32, i32) -> i32
        "spirv.mlir.yield"(%4) : (i32) -> ()
      }) : () -> i32
      "spirv.ReturnValue"(%3) : (i32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify specconstantoperation_reject_verify_3 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @foo(%arg0: i32) -> () "None" {
    %0 = spirv.SpecConstantOperation wraps "spirv.IAdd"(%arg0, %arg0) : (i32, i32) -> i32

    spirv.Return
  }
}
"#,
            error: r#"'spirv.SpecConstantOperation' op invalid operand, must be defined by a constant operation"#,
        }
        reject_verify specconstantoperation_reject_verify_4 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @foo() -> () "None" {
    %0 = spirv.Variable : !spirv.ptr<i32, Function>
    %1 = spirv.Load "Function" %0 : i32

    %2 = spirv.SpecConstantOperation wraps "spirv.IAdd"(%1, %1) : (i32, i32) -> i32

    spirv.Return
  }
}
"#,
            error: r#"'spirv.SpecConstantOperation' op invalid operand, must be defined by a constant operation"#,
        }
    }
}
