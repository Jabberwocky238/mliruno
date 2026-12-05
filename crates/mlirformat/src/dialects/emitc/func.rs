#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.func`: An operation with a name containing a single `SSACFG` region
///
/// Operations within the function cannot implicitly capture values defined
/// outside of the function, i.e. Functions are `IsolatedFromAbove`. All
/// external references must use function arguments or attributes that establish
/// a symbolic connection (e.g. symbols referenced by name via a string
/// attribute like SymbolRefAttr). While the MLIR textual form provides a nice
/// inline syntax for function arguments, they are internally represented as
/// “block arguments” to the first block in the region.
///
/// Only dialect attribute names may be specified in the attribute dictionaries
/// for function arguments, results, or the function itself.
///
/// Example:
///
/// ```mlir
/// // A function with no results:
/// emitc.func @foo(%arg0 : i32) {
///   emitc.call_opaque "bar" (%arg0) : (i32) -> ()
///   emitc.return
/// }
///
/// // A function with its argument as single result:
/// emitc.func @foo(%arg0 : i32) -> i32 {
///   emitc.return %arg0 : i32
/// }
///
/// // A function with specifiers attribute:
/// emitc.func @example_specifiers_fn_attr() -> i32
///             attributes {specifiers = ["static","inline"]} {
///   %0 = emitc.call_opaque "foo" (): () -> i32
///   emitc.return %0 : i32
/// }
///
/// // An external function definition:
/// emitc.func private @extern_func(i32)
///                     attributes {specifiers = ["extern"]}
/// ```
///
/// Its custom form a function's (`function_interface_impl`).
#[mlir::op(
    "emitc.func",
    custom,
    default_dialect = "emitc",
    traits(
        AutomaticAllocationScope,
        IsIsolatedFromAbove
    ),
    ods(
        "sym_name" = C::Str,
        "function_type" = C::Type(Some(TypeOf::Function))
    ),
    types("function_type" = Tp::Function)
)]
pub struct FuncOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub function_type: Attribute<'a>,
    pub specifiers: Option<Attribute<'a>>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub body: RegionId,
}

impl<'a> crate::Parse<'a> for FuncOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        crate::op::parse_func::<FuncOp<'a>, O>(p, None, &[], &mut crate::op::NoExtra)
    }
}

impl<'a> crate::Print<'a> for FuncOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        crate::op::print_func(self, op, p, None, &[], &[], |_| Ok(()))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_accept_0 {
            input: r#"emitc.func @foo(%arg0 : !emitc.array<1xf32>) {
  emitc.call_opaque "bar" (%arg0) : (!emitc.array<1xf32>) -> ()
  emitc.return
}
"#,
            custom: r#"module {
  emitc.func @foo(%arg0: !emitc.array<1xf32>) {
    call_opaque "bar"(%arg0)  : (!emitc.array<1xf32>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.func"() <{function_type = (!emitc.array<1xf32>) -> (), sym_name = "foo"}> ({
  ^bb0(%arg0: !emitc.array<1xf32>):
    "emitc.call_opaque"(%arg0) <{callee = "bar"}> : (!emitc.array<1xf32>) -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_1 {
            input: r#"emitc.file "file_one" {
  emitc.func @func_one(%arg: f32) {
    emitc.return
  }
}

emitc.file "file_two" {
  emitc.func @func_two(%arg: f32) {
    emitc.return
  }
}
"#,
            custom: r#"module {
  emitc.file "file_one" {
    func @func_one(%arg0: f32) {
      return
    }
  }
  emitc.file "file_two" {
    func @func_two(%arg0: f32) {
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.file"() <{id = "file_one"}> ({
    "emitc.func"() <{function_type = (f32) -> (), sym_name = "func_one"}> ({
    ^bb0(%arg1: f32):
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "emitc.file"() <{id = "file_two"}> ({
    "emitc.func"() <{function_type = (f32) -> (), sym_name = "func_two"}> ({
    ^bb0(%arg0: f32):
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_2 {
            input: r#"module attributes { } {
  emitc.global static const @global_arr : !emitc.array<1xi8> = dense<0>
  emitc.func @foo() {
    %0 = emitc.get_global @global_arr : !emitc.array<1xi8>
    emitc.return
  }
}
"#,
            custom: r#"module {
  emitc.global static const @global_arr : !emitc.array<1xi8> = dense<0>
  emitc.func @foo() {
    %0 = get_global @global_arr : !emitc.array<1xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.global"() <{const_specifier, initial_value = dense<0> : tensor<1xi8>, static_specifier, sym_name = "global_arr", type = !emitc.array<1xi8>}> : () -> ()
  "emitc.func"() <{function_type = () -> (), sym_name = "foo"}> ({
    %0 = "emitc.get_global"() <{name = @global_arr}> : () -> !emitc.array<1xi8>
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_0 {
            input: r#""builtin.module"() ({
  "emitc.func"() <{function_type = (!emitc.array<1xf32>) -> (), sym_name = "foo", res_attrs = []}> ({
  ^bb0(%arg0: !emitc.array<1xf32>):
    "emitc.call_opaque"(%arg0) <{callee = "bar"}> : (!emitc.array<1xf32>) -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  emitc.func @foo(%arg0: !emitc.array<1xf32>) {
    call_opaque "bar"(%arg0)  : (!emitc.array<1xf32>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.func"() <{function_type = (!emitc.array<1xf32>) -> (), res_attrs = [], sym_name = "foo"}> ({
  ^bb0(%arg0: !emitc.array<1xf32>):
    "emitc.call_opaque"(%arg0) <{callee = "bar"}> : (!emitc.array<1xf32>) -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_1 {
            input: r#""builtin.module"() ({
  "emitc.func"() <{function_type = (!emitc.array<1xf32>) -> (), sym_name = "foo", specifiers = []}> ({
  ^bb0(%arg0: !emitc.array<1xf32>):
    "emitc.call_opaque"(%arg0) <{callee = "bar"}> : (!emitc.array<1xf32>) -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  emitc.func @foo(%arg0: !emitc.array<1xf32>) attributes {specifiers = []} {
    call_opaque "bar"(%arg0)  : (!emitc.array<1xf32>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.func"() <{function_type = (!emitc.array<1xf32>) -> (), specifiers = [], sym_name = "foo"}> ({
  ^bb0(%arg0: !emitc.array<1xf32>):
    "emitc.call_opaque"(%arg0) <{callee = "bar"}> : (!emitc.array<1xf32>) -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_variant_hand_cover_0 {
            input: r#"emitc.func @f(%a: i32 {emitc.x}) {
  emitc.return
}
"#,
            custom: r#"module {
  emitc.func @f(%arg0: i32 {emitc.x}) {
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.func"() <{arg_attrs = [{emitc.x}], function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    "emitc.return"() : () -> ()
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
