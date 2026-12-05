#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.func`: PDL Interpreter Function Operation
///
/// `pdl_interp.func` operations act as interpreter functions. These are
/// callable SSA-region operations that contain other interpreter operations.
/// Interpreter functions are used for both the matching and the rewriting
/// portion of the interpreter.
///
/// Example:
///
/// ```mlir
/// pdl_interp.func @rewriter(%root: !pdl.operation) {
///   %op = pdl_interp.create_operation "foo.new_operation"
///   pdl_interp.erase %root
///   pdl_interp.finalize
/// }
/// ```
///
/// Its custom form a function's (`function_interface_impl`).
#[mlir::op(
    "pdl_interp.func",
    custom,
    traits(IsIsolatedFromAbove),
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
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_doc {
            input: r#"pdl_interp.func @rewriter(%root: !pdl.operation) {
  %op = pdl_interp.create_operation "foo.new_operation"
  pdl_interp.erase %root
  pdl_interp.finalize
}
"#,
            custom: r#"module {
  pdl_interp.func @rewriter(%arg0: !pdl.operation) {
    %0 = pdl_interp.create_operation "foo.new_operation" 
    pdl_interp.erase %arg0
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "rewriter"}> ({
  ^bb0(%arg0: !pdl.operation):
    %0 = "pdl_interp.create_operation"() <{inputAttributeNames = [], name = "foo.new_operation", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl_interp.erase"(%arg0) : (!pdl.operation) -> ()
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_0 {
            input: r#""builtin.module"() ({
  "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "rewriter", res_attrs = []}> ({
  ^bb0(%arg0: !pdl.operation):
    %0 = "pdl_interp.create_operation"() <{inputAttributeNames = [], name = "foo.new_operation", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl_interp.erase"(%arg0) : (!pdl.operation) -> ()
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  pdl_interp.func @rewriter(%arg0: !pdl.operation) {
    %0 = pdl_interp.create_operation "foo.new_operation" 
    pdl_interp.erase %arg0
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), res_attrs = [], sym_name = "rewriter"}> ({
  ^bb0(%arg0: !pdl.operation):
    %0 = "pdl_interp.create_operation"() <{inputAttributeNames = [], name = "foo.new_operation", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl_interp.erase"(%arg0) : (!pdl.operation) -> ()
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_variant_hand_cover_0 {
            input: r#"module @matcher {
  pdl_interp.func @matcher(%root: !pdl.operation {pd.x}) {
    pdl_interp.finalize
  }
}
"#,
            custom: r#"module @matcher {
  pdl_interp.func @matcher(%arg0: !pdl.operation {pd.x}) {
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "matcher"}> ({
  "pdl_interp.func"() <{arg_attrs = [{pd.x}], function_type = (!pdl.operation) -> (), sym_name = "matcher"}> ({
  ^bb0(%arg0: !pdl.operation):
    "pdl_interp.finalize"() : () -> ()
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
