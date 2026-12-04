#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed, Operation};

/// `ml_program.global_load_const`: Direct load a constant value from a global
///
/// Loads a constant (immutable) value from a global directly by symbol.
///
/// This op is only legal for globals that are not mutable and exists because
/// such a load can be considered to have no side effects.
///
/// Example:
///
/// ```mlir
/// %0 = ml_program.global_load_const @foobar : tensor<?xi32>
/// ```
#[mlir::op(
    "ml_program.global_load_const",
    asm_names = names,
    format = "$global `:` type($result) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("global" = C::SymbolRef),
    types("result" = Tp::Not(&Tp::Token))
)]
pub struct GlobalLoadConstOp<'a> {
    pub global: Attribute<'a>,
    pub result: Type<'a>,
}

/// MLIR's `getAsmResultNames` of the global loads: the leaf of the global's name
fn names<'a, O: crate::Registry<'a>>(op: &GlobalLoadConstOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    vec![Some(crate::Op::prop(op, "global").as_ref().and_then(crate::asm_leaf).unwrap_or_default())]
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_load_const_accept_0 {
            input: r#"ml_program.global private @global(dense<4> : tensor<4xi32>) : tensor<4xi32>

func.func @inline_into() -> tensor<4xi32> {
  %0 = call @inline_from() : () -> tensor<4xi32>
  return %0 : tensor<4xi32>
}

func.func @inline_from() -> tensor<4xi32> {
  %0 = ml_program.global_load_const @global : tensor<4xi32>
  return %0 : tensor<4xi32>
}
"#,
            custom: r#"module {
  ml_program.global private @global(dense<4> : tensor<4xi32>) : tensor<4xi32>
  func.func @inline_into() -> tensor<4xi32> {
    %0 = call @inline_from() : () -> tensor<4xi32>
    return %0 : tensor<4xi32>
  }
  func.func @inline_from() -> tensor<4xi32> {
    %global = ml_program.global_load_const @global : tensor<4xi32>
    return %global : tensor<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{sym_name = "global", sym_visibility = "private", type = tensor<4xi32>, value = dense<4> : tensor<4xi32>}> : () -> ()
  "func.func"() <{function_type = () -> tensor<4xi32>, sym_name = "inline_into"}> ({
    %1 = "func.call"() <{callee = @inline_from}> : () -> tensor<4xi32>
    "func.return"(%1) : (tensor<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> tensor<4xi32>, sym_name = "inline_from"}> ({
    %0 = "ml_program.global_load_const"() <{global = @global}> : () -> tensor<4xi32>
    "func.return"(%0) : (tensor<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
