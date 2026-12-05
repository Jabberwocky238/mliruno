#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.subgraph`: An function containing a single `Graph` region
///
/// This simple function container represents callables in an ML program where
/// the body is a `Graph` region containing a single block. It must be
/// terminated by an `output` op which yields values with the same arity and
/// types as the `FunctionType` results of the containing `subgraph`.
///
/// This op is a `Symbol` but does not introduce a new `SymbolTable`. As such,
/// it cannot represented nested symbols.
///
/// Example:
///
/// ```mlir
/// ml_program.subgraph private @some_extern(i32) -> i32
/// ml_program.subgraph @compute(%arg0 : i32) -> i32 {
///   ml_program.output %arg0 : i32
/// }
/// ```
///
/// Its custom form a function's (`function_interface_impl`).
#[mlir::op(
    "ml_program.subgraph",
    custom,
    traits(
        HasOnlyGraphRegion,
        IsIsolatedFromAbove,
        SingleBlock
    ),
    ods(
        "sym_name" = C::Str,
        "function_type" = C::Type(Some(TypeOf::Function)),
        "sym_visibility" = C::Str
    ),
    types("function_type" = Tp::Function)
)]
pub struct SubgraphOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub function_type: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub sym_visibility: Option<Attribute<'a>>,
    pub body: RegionId,
}

impl<'a> crate::Parse<'a> for SubgraphOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        crate::op::parse_func::<SubgraphOp<'a>, O>(p, None, &[], &mut crate::op::NoExtra)
    }
}

impl<'a> crate::Print<'a> for SubgraphOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        crate::op::print_func(self, op, p, None, &[], &[], |_| Ok(()))
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgraph_doc {
            input: r#"ml_program.subgraph private @some_extern(i32) -> i32
ml_program.subgraph @compute(%arg0 : i32) -> i32 {
  ml_program.output %arg0 : i32
}
"#,
            custom: r#"module {
  ml_program.subgraph private @some_extern(i32) -> i32
  ml_program.subgraph @compute(%arg0: i32) -> i32 {
    ml_program.output %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.subgraph"() <{function_type = (i32) -> i32, sym_name = "some_extern", sym_visibility = "private"}> ({
  }) : () -> ()
  "ml_program.subgraph"() <{function_type = (i32) -> i32, sym_name = "compute"}> ({
  ^bb0(%arg0: i32):
    "ml_program.output"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgraph_variant_hand_cover_0 {
            input: r#"ml_program.subgraph @f(%a: i32 {ml.x}) -> (i32 {ml.y}) {
  ml_program.output %a : i32
}
"#,
            custom: r#"module {
  ml_program.subgraph @f(%arg0: i32 {ml.x}) -> (i32 {ml.y}) {
    ml_program.output %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.subgraph"() <{arg_attrs = [{ml.x}], function_type = (i32) -> i32, res_attrs = [{ml.y}], sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    "ml_program.output"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for SubgraphOp<'a> {
    /// A function without a body (FunctionOpInterface's `isDeclaration`, `isExternal`)
    fn is_declaration<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> bool {
        ssa.regions(op).first().is_none_or(|r| ssa.blocks(*r).is_empty())
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for SubgraphOp<'a> {}

impl<'a> crate::CallableOpInterface<'a> for SubgraphOp<'a> {}

impl<'a> crate::FunctionOpInterface<'a> for SubgraphOp<'a> {}
