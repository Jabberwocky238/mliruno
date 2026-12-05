#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.global`: Module level declaration of a global variable
///
/// Declares a named global variable (or constant).
///
/// A global contains a value of a specified type which can be accessed at
/// runtime via appropriate load/store operations. It can be mutable or
/// constant, optionally taking an initial value or declared as
/// extern (in which case, the initial value is found in external storage
/// by symbol name).
///
/// Generally, the type of the global and the type of the initial value
/// will be the same. However, for type hierarchies which can have a more
/// generalized bounding type that can be assigned from a narrow type, this
/// is allowed (but not verified).
///
/// Examples:
///
/// ```mlir
/// // Constant global.
/// ml_program.global @foobar(dense<4> : tensor<4xi32>) : tensor<?xi32>
///
/// // Constant with external linkage.
/// ml_program.global mutable @foobar(#ml_program.extern<tensor<4xi32>>)
///   : tensor<?xi32>
///
/// // Mutable global with an undefined initial value.
/// ml_program.global mutable @foobar : tensor<?xi32>
/// ```
#[mlir::op(
    "ml_program.global",
    format = "custom<SymbolVisibility>($sym_visibility) (`mutable` $is_mutable^)? $sym_name `` custom<TypedInitialValue>($type, $value) attr-dict",
    ods(
        "sym_name" = C::Str,
        "type" = C::Type(None),
        "is_mutable" = C::Unit,
        "sym_visibility" = C::Str
    )
)]
pub struct GlobalOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub is_mutable: bool,
    pub value: Option<Attribute<'a>>,
    pub sym_visibility: Option<Attribute<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_accept_0 {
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
        accept global_accept_1 {
            input: r#"ml_program.global private mutable @global(dense<0> : tensor<i64>) : tensor<i64>

func.func @global_load_store() -> i64 {
  %c127 = arith.constant 127 : i64
  %0 = ml_program.global_load @global : tensor<i64>
  %extracted = tensor.extract %0[] : tensor<i64>
  %1 = arith.muli %extracted, %c127 : i64
  %inserted = tensor.insert %1 into %0[] : tensor<i64>
  ml_program.global_store @global = %inserted : tensor<i64>
  return %1 : i64
}
"#,
            custom: r#"module {
  ml_program.global private mutable @global(dense<0> : tensor<i64>) : tensor<i64>
  func.func @global_load_store() -> i64 {
    %c127_i64 = arith.constant 127 : i64
    %global = ml_program.global_load @global : tensor<i64>
    %extracted = tensor.extract %global[] : tensor<i64>
    %0 = arith.muli %extracted, %c127_i64 : i64
    %inserted = tensor.insert %0 into %global[] : tensor<i64>
    ml_program.global_store @global = %inserted : tensor<i64>
    return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global", sym_visibility = "private", type = tensor<i64>, value = dense<0> : tensor<i64>}> : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "global_load_store"}> ({
    %0 = "arith.constant"() <{value = 127 : i64}> : () -> i64
    %1 = "ml_program.global_load"() <{global = @global}> : () -> tensor<i64>
    %2 = "tensor.extract"(%1) : (tensor<i64>) -> i64
    %3 = "arith.muli"(%2, %0) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    %4 = "tensor.insert"(%3, %1) : (i64, tensor<i64>) -> tensor<i64>
    "ml_program.global_store"(%4) <{global = @global}> : (tensor<i64>) -> ()
    "func.return"(%3) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_accept_2 {
            input: r#"ml_program.global private mutable @global(dense<0> : tensor<i64>) : tensor<i64>

func.func @raw_hazard() -> i64 {
  %c127 = arith.constant 127 : i64
  %0 = ml_program.global_load @global : tensor<i64>
  %1 = ml_program.global_load @global : tensor<i64>
  %inserted = tensor.insert %c127 into %0[] : tensor<i64>
  %extracted = tensor.extract %1[] : tensor<i64>
  ml_program.global_store @global = %inserted : tensor<i64>
  return %extracted : i64
}
"#,
            custom: r#"module {
  ml_program.global private mutable @global(dense<0> : tensor<i64>) : tensor<i64>
  func.func @raw_hazard() -> i64 {
    %c127_i64 = arith.constant 127 : i64
    %global = ml_program.global_load @global : tensor<i64>
    %global_0 = ml_program.global_load @global : tensor<i64>
    %inserted = tensor.insert %c127_i64 into %global[] : tensor<i64>
    %extracted = tensor.extract %global_0[] : tensor<i64>
    ml_program.global_store @global = %inserted : tensor<i64>
    return %extracted : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global", sym_visibility = "private", type = tensor<i64>, value = dense<0> : tensor<i64>}> : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "raw_hazard"}> ({
    %0 = "arith.constant"() <{value = 127 : i64}> : () -> i64
    %1 = "ml_program.global_load"() <{global = @global}> : () -> tensor<i64>
    %2 = "ml_program.global_load"() <{global = @global}> : () -> tensor<i64>
    %3 = "tensor.insert"(%0, %1) : (i64, tensor<i64>) -> tensor<i64>
    %4 = "tensor.extract"(%2) : (tensor<i64>) -> i64
    "ml_program.global_store"(%3) <{global = @global}> : (tensor<i64>) -> ()
    "func.return"(%4) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_cover_0 {
            input: r#"ml_program.global private mutable @global_mutable_undef : tensor<?xi32>
"#,
            custom: r#"module {
  ml_program.global private mutable @global_mutable_undef : tensor<?xi32>
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global_mutable_undef", sym_visibility = "private", type = tensor<?xi32>}> : () -> ()
}) : () -> ()

"#,
        }
        accept global_cover_1 {
            input: r#""builtin.module"() ({
  "ml_program.global"() <{sym_name = "global", type = tensor<4xi32>, value = dense<4> : tensor<4xi32>}> : () -> ()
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
            custom: r#"module {
  ml_program.global public @global(dense<4> : tensor<4xi32>) : tensor<4xi32>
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
  "ml_program.global"() <{sym_name = "global", type = tensor<4xi32>, value = dense<4> : tensor<4xi32>}> : () -> ()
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

impl<'a> crate::SymbolOpInterface<'a> for GlobalOp<'a> {}
