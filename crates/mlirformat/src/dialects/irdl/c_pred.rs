#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.c_pred`: Constraints an attribute using a C++ predicate
///
/// `irdl.c_pred` defines a constraint that is written in C++.
///
/// Dialects using this operation cannot be registered at runtime, as it relies
/// on C++ code.
///
/// Special placeholders can be used to refer to entities in the context where
/// this predicate is used. They serve as "hooks" to the enclosing environment.
/// The following special placeholders are supported in constraints for an op:
///
/// * `$_builder` will be replaced by a mlir::Builder instance.
/// * `$_op` will be replaced by the current operation.
/// * `$_self` will be replaced with the entity this predicate is attached to.
///    Compared to ODS, `$_self` is always of type `mlir::Attribute`, and types
///    are manipulated as `TypeAttr` attributes.
///
/// Example:
/// ```mlir
/// irdl.type @op_with_attr {
///   %0 = irdl.c_pred "::llvm::isa<::mlir::IntegerAttr>($_self)"
///   irdl.parameters(%0)
/// }
/// ```
///
/// In this example, @op_with_attr is defined as a type with a single
/// parameter, which is an `IntegerAttr`, as constrained by the C++ predicate.
#[mlir::op(
    "irdl.c_pred",
    format = "$pred ` ` attr-dict",
    results(output),
    ods("pred" = C::Str),
    types("output" = Tp::Dialect("irdl.attribute"))
)]
pub struct CPredOp<'a> {
    pub pred: Attribute<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept c_pred_accept_0 {
            input: r#"module {
  irdl.dialect @dialect {
    irdl.type @type {
      %0 = irdl.c_pred "::llvm::isa<::mlir::IntegerAttr>($_self)"
      irdl.parameters(foo: %0)
    }
  }
}
"#,
            custom: r#"module {
  irdl.dialect @dialect {
    irdl.type @type {
      %0 = irdl.c_pred "::llvm::isa<::mlir::IntegerAttr>($_self)" 
      irdl.parameters(foo: %0)
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "irdl.dialect"() <{sym_name = "dialect"}> ({
    "irdl.type"() <{sym_name = "type"}> ({
      %0 = "irdl.c_pred"() <{pred = "::llvm::isa<::mlir::IntegerAttr>($_self)"}> : () -> !irdl.attribute
      "irdl.parameters"(%0) <{names = ["foo"]}> : (!irdl.attribute) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
