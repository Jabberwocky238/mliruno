#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed, Operation};

/// `spirv.mlir.addressof`: Get the address of a global variable.
///
/// Variables in module scope are defined using symbol names. This op generates
/// an SSA value that can be used to refer to the symbol within function scope
/// for use in ops that expect an SSA value. This operation has no corresponding
/// SPIR-V instruction; it's merely used for modelling purpose in the SPIR-V
/// dialect. Since variables in module scope in SPIR-V dialect are of pointer
/// type, this op returns a pointer type as well, and the type is the same as
/// the variable referenced.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.mlir.addressof @global_var : !spirv.ptr<f32, Input>
/// ```
#[mlir::op(
    "spirv.mlir.addressof",
    asm_names = names,
    format = "$variable attr-dict `:` type($pointer)",
    results(pointer),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("variable" = C::FlatSymbolRef),
    types("pointer" = Tp::Dialect("spirv.ptr"))
)]
pub struct AddressOfOp<'a> {
    pub variable: Attribute<'a>,
    pub pointer: Type<'a>,
}

/// MLIR's `spirv::AddressOfOp::getAsmResultNames`: `%<variable>_addr`
fn names<'a, O: crate::Registry<'a>>(op: &AddressOfOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    vec![Some(format!("{}_addr", crate::Op::prop(op, "variable").as_ref().and_then(crate::asm_leaf).unwrap_or_default()))]
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_addressof_accept_0 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.GlobalVariable @global_var : !spirv.ptr<f32, Input>

  spirv.func @addressof() -> () "None" {
    %0 = spirv.mlir.addressof @global_var : !spirv.ptr<f32, Input>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.GlobalVariable @global_var : !spirv.ptr<f32, Input>
    spirv.func @addressof() "None" {
      %global_var_addr = spirv.mlir.addressof @global_var : !spirv.ptr<f32, Input>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{sym_name = "global_var", type = !spirv.ptr<f32, Input>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "addressof"}> ({
      %0 = "spirv.mlir.addressof"() <{variable = @global_var}> : () -> !spirv.ptr<f32, Input>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_addressof_accept_1 {
            input: r#"spirv.GlobalVariable @var : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4xf32>)>, Input>
func.func @addressof() -> () {
  %1 = spirv.mlir.addressof @var : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4xf32>)>, Input>
  return
}
"#,
            custom: r#"module {
  spirv.GlobalVariable @var : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4 x f32>)>, Input>
  func.func @addressof() {
    %var_addr = spirv.mlir.addressof @var : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4 x f32>)>, Input>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.GlobalVariable"() <{sym_name = "var", type = !spirv.ptr<!spirv.struct<(f32, !spirv.array<4 x f32>)>, Input>}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "addressof"}> ({
    %0 = "spirv.mlir.addressof"() <{variable = @var}> : () -> !spirv.ptr<!spirv.struct<(f32, !spirv.array<4 x f32>)>, Input>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_addressof_accept_2 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.GlobalVariable @var0 : !spirv.ptr<f32, Input>
  spirv.func @simple_store(%arg0 : f32) -> () "None" {
    %0 = spirv.mlir.addressof @var0 : !spirv.ptr<f32, Input>
    spirv.Store  "Input" %0, %arg0 : f32
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.GlobalVariable @var0 : !spirv.ptr<f32, Input>
    spirv.func @simple_store(%arg0: f32) "None" {
      %var0_addr = spirv.mlir.addressof @var0 : !spirv.ptr<f32, Input>
      spirv.Store "Input" %var0_addr, %arg0 : f32
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{sym_name = "var0", type = !spirv.ptr<f32, Input>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "simple_store"}> ({
    ^bb0(%arg0: f32):
      %0 = "spirv.mlir.addressof"() <{variable = @var0}> : () -> !spirv.ptr<f32, Input>
      "spirv.Store"(%0, %arg0) : (!spirv.ptr<f32, Input>, f32) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify mlir_addressof_reject_verify_3 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.GlobalVariable @var1 : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4xf32>)>, Input>
  spirv.func @foo() -> () "None" {
    %0 = spirv.mlir.addressof @var1 : !spirv.ptr<f32, Input>
  }
}
"#,
            error: r#"'spirv.mlir.addressof' op result type mismatch with the referenced global variable's type"#,
        }
        reject_verify mlir_addressof_reject_verify_4 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.GlobalVariable @var1 : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4xf32>)>, Input>
  spirv.func @foo() -> () "None" {
    %0 = spirv.mlir.addressof @var2 : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4xf32>)>, Input>
  }
}
"#,
            error: r#"'spirv.mlir.addressof' op expected spirv.GlobalVariable symbol"#,
        }
    }
}
