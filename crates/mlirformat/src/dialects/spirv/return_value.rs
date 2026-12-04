#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ReturnValue`: Return a value from a function.
///
/// Value is the value returned, by copy, and must match the Return Type
/// operand of the OpTypeFunction type of the OpFunction body this return
/// instruction is in.
///
/// This instruction must be the last instruction in a block.
///
/// #### Example:
///
/// ```mlir
/// spirv.ReturnValue %0 : f32
/// ```
#[mlir::op("spirv.ReturnValue", format = "$value attr-dict `:` type($value)", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, ReturnLike), effects())]
pub struct ReturnValueOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept returnvalue_accept_0 {
            input: r#"func.func @not(%arg: i32) -> i32 {
  %0 = spirv.Not %arg : i32
  spirv.ReturnValue %0 : i32
}
"#,
            custom: r#"module {
  func.func @not(%arg0: i32) -> i32 {
    %0 = spirv.Not %arg0 : i32
    spirv.ReturnValue %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "not"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.Not"(%arg0) : (i32) -> i32
    "spirv.ReturnValue"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept returnvalue_accept_1 {
            input: r#"func.func @bitcount(%arg: i32) -> i32 {
  %0 = spirv.BitCount %arg : i32
  spirv.ReturnValue %0 : i32
}
"#,
            custom: r#"module {
  func.func @bitcount(%arg0: i32) -> i32 {
    %0 = spirv.BitCount %arg0 : i32
    spirv.ReturnValue %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "bitcount"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.BitCount"(%arg0) : (i32) -> i32
    "spirv.ReturnValue"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept returnvalue_accept_2 {
            input: r#"func.func @bitreverse(%arg: i32) -> i32 {
  %0 = spirv.BitReverse %arg : i32
  spirv.ReturnValue %0 : i32
}
"#,
            custom: r#"module {
  func.func @bitreverse(%arg0: i32) -> i32 {
    %0 = spirv.BitReverse %arg0 : i32
    spirv.ReturnValue %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "bitreverse"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.BitReverse"(%arg0) : (i32) -> i32
    "spirv.ReturnValue"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify returnvalue_reject_verify_3 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @value_count_mismatch() -> () "None" {
    %0 = spirv.Constant 42 : i32
    spirv.ReturnValue %0 : i32
  }
}
"#,
            error: r#"'spirv.ReturnValue' op returns 1 value but enclosing function requires 0 results"#,
        }
        reject_verify returnvalue_reject_verify_4 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @value_type_mismatch() -> (f32) "None" {
    %0 = spirv.Constant 42 : i32
    spirv.ReturnValue %0 : i32
  }
}
"#,
            error: r#"'spirv.ReturnValue' op  return value's type ('i32') mismatch with function's result type ('f32')"#,
        }
    }
}
