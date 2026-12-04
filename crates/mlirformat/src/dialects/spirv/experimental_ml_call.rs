#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ExperimentalML.Call`: Call an Arm experimental ML operation.
///
/// Calls an operation encoded using the Arm.ExperimentalMLOperations extended
/// instruction set. The `opcode` attribute is serialized as the operation
/// opcode literal integer operand of CALL.
#[mlir::op(
    "spirv.ExperimentalML.Call",
    format = "`opcode` `=` $opcode `,` $parameters attr-dict `:` functional-type($parameters, $output)",
    results(output),
    ods("opcode" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    types(
        "parameters" = Tp::Not(&Tp::Token),
        "output" = Tp::Not(&Tp::Token)
    )
)]
pub struct ExperimentalMLCallOp<'a> {
    #[slot(parameters_ty)]
    pub parameters: Vec<ValueId>,
    #[attr(int = "i32")]
    pub opcode: Attribute<'a>,
    pub parameters_ty: Vec<Type<'a>>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept experimentalml_call_written {
            input: r#"func.func @f(%a0: i32) {
  %r = "spirv.ExperimentalML.Call"(%a0) <{opcode = 0 : i32}> : (i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = spirv.ExperimentalML.Call opcode = 0, %arg0 : (i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.ExperimentalML.Call"(%arg0) <{opcode = 0 : i32}> : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept experimentalml_call_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.ExperimentalML.Call"() <{opcode = 0 : i32}> : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = spirv.ExperimentalML.Call opcode = 0,  : () -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.ExperimentalML.Call"() <{opcode = 0 : i32}> : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
