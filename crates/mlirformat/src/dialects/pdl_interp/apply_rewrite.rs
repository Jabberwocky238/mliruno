#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.apply_rewrite`: Invoke and apply an externally registered rewrite method
///
/// `pdl_interp.apply_rewrite` operations invoke an external rewriter that has
/// been registered with the interpreter to perform the rewrite after a
/// successful match. The rewrite is passed a set of positional arguments. The
/// rewrite function may return any number of results.
///
/// Example:
///
/// ```mlir
/// // Rewriter operating solely on the root operation.
/// pdl_interp.apply_rewrite "rewriter"(%root : !pdl.operation)
///
/// // Rewriter operating solely on the root operation and return an attribute.
/// %attr = pdl_interp.apply_rewrite "rewriter"(%root : !pdl.operation) : !pdl.attribute
///
/// // Rewriter operating on the root operation along with additional arguments
/// // from the matcher.
/// pdl_interp.apply_rewrite "rewriter"(%root : !pdl.operation, %value : !pdl.value)
/// ```
#[mlir::op("pdl_interp.apply_rewrite", format = "$name (`(` $args^ `:` type($args) `)`)? (`:` type($results)^)? attr-dict", results(results), ods("name" = C::Str))]
pub struct ApplyRewriteOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub name: Attribute<'a>,
    pub args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_rewrite_doc {
            input: r#"func.func @f(%root: !pdl.operation) {
  // Rewriter operating solely on the root operation.
  pdl_interp.apply_rewrite "rewriter"(%root : !pdl.operation)
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.operation) {
    pdl_interp.apply_rewrite "rewriter"(%arg0 : !pdl.operation)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.operation) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.operation):
    "pdl_interp.apply_rewrite"(%arg0) <{name = "rewriter"}> : (!pdl.operation) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
