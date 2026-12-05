#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from ml_program.gen.rs ----

/// `ml_program.func`: Function containing a single `SSACFG` region
///
/// This simple function container represents callables in an ML program where
/// the body is an `SSACFG` region. It must be terminated by a `return` op which
/// yields values with the same arity and types as the `FunctionType` results
/// of the containing `func`.
///
/// This op is a `Symbol` but does not introduce a new `SymbolTable`. As such,
/// it cannot represent nested symbols.
///
/// Example:
///
/// ```mlir
/// ml_program.func private @some_extern(i32) -> i32
/// ml_program.func @compute(%arg0 : i32) -> i32 {
///   ml_program.return %arg0 : i32
/// }
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "ml_program.func",
    traits(IsIsolatedFromAbove),
    ods(
        "sym_name" = C::Str,
        "function_type" = C::Type(Some(TypeOf::Function)),
        "sym_visibility" = C::Str
    ),
    types("function_type" = Tp::Function)
)]
pub struct FuncOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub function_type: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub sym_visibility: Option<Attribute<'a>>,
    pub body: RegionId,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_doc {
            input: r#"ml_program.func private @some_extern(i32) -> i32
ml_program.func @compute(%arg0 : i32) -> i32 {
  ml_program.return %arg0 : i32
}
"#,
            custom: r#"module {
  ml_program.func private @some_extern(i32) -> i32
  ml_program.func @compute(%arg0: i32) -> i32 {
    ml_program.return %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.func"() <{function_type = (i32) -> i32, sym_name = "some_extern", sym_visibility = "private"}> ({
  }) : () -> ()
  "ml_program.func"() <{function_type = (i32) -> i32, sym_name = "compute"}> ({
  ^bb0(%arg0: i32):
    "ml_program.return"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_variant_hand_cover_0 {
            input: r#"ml_program.func @f(%a: i32 {ml.x}) -> (i32 {ml.y}) {
  ml_program.return %a : i32
}
"#,
            custom: r#"module {
  ml_program.func @f(%arg0: i32 {ml.x}) -> (i32 {ml.y}) {
    ml_program.return %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.func"() <{arg_attrs = [{ml.x}], function_type = (i32) -> i32, res_attrs = [{ml.y}], sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    "ml_program.return"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for FuncOp<'a> {
    /// A function without a body (FunctionOpInterface's `isDeclaration`, `isExternal`)
    fn is_declaration<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> bool {
        ssa.regions(op).first().is_none_or(|r| ssa.blocks(*r).is_empty())
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for FuncOp<'a> {}

impl<'a> crate::CallableOpInterface<'a> for FuncOp<'a> {}

impl<'a> crate::FunctionOpInterface<'a> for FuncOp<'a> {}
