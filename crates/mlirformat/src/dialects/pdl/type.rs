#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.type`: Define a type handle within a pattern
///
/// `pdl.type` operations capture result type constraints of `Attributes`,
/// `Values`, and `Operations`. Instances of this operation define, and
/// partially constrain, results types of a given entity. A `pdl.type` may
/// partially constrain the result by specifying a constant `Type`.
///
/// Example:
///
/// ```mlir
/// // Define a type:
/// %type = pdl.type
///
/// // Define a type with a constant value:
/// %type = pdl.type : i32
/// ```
#[mlir::op(
    "pdl.type",
    format = "attr-dict (`:` $constantType^)?",
    results(result),
    ods("constantType" = C::Type(None)),
    types("result" = Tp::Dialect("pdl.type"))
)]
pub struct TypeOp<'a> {
    #[attr(name = "constantType")]
    pub constant_type: Option<Attribute<'a>>,
    #[dtype(is = "!pdl.type")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept type_accept_0 {
            input: r#"pdl.pattern : benefit(1) {
    %attr = attribute = 10
    %type = pdl.apply_native_constraint "return_type_constr"(%attr: !pdl.attribute) : !pdl.type
    %root = operation -> (%type : !pdl.type)
    rewrite %root with "rewriter"
}
"#,
            custom: r#"module {
  pdl.pattern : benefit(1) {
    %0 = attribute = 10 : i64
    %1 = apply_native_constraint "return_type_constr"(%0 : !pdl.attribute) : !pdl.type
    %2 = operation  -> (%1 : !pdl.type)
    rewrite %2 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.attribute"() <{value = 10 : i64}> : () -> !pdl.attribute
    %1 = "pdl.apply_native_constraint"(%0) <{isNegated = false, name = "return_type_constr"}> : (!pdl.attribute) -> !pdl.type
    %2 = "pdl.operation"(%1) <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    "pdl.rewrite"(%2) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept type_accept_1 {
            input: r#"module @apply_native_rewrite {
  pdl.pattern : benefit(1) {
    %type = type
    %root = operation "foo.op" -> (%type : !pdl.type)
    rewrite %root {
      %newType = apply_native_rewrite "functor"(%root : !pdl.operation) : !pdl.type
      %newOp = operation "foo.op" -> (%newType : !pdl.type)
    }
  }
}
"#,
            custom: r#"module @apply_native_rewrite {
  pdl.pattern : benefit(1) {
    %0 = type
    %1 = operation "foo.op"  -> (%0 : !pdl.type)
    rewrite %1 {
      %2 = apply_native_rewrite "functor"(%1 : !pdl.operation) : !pdl.type
      %3 = operation "foo.op"  -> (%2 : !pdl.type)
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "apply_native_rewrite"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.type"() : () -> !pdl.type
    %1 = "pdl.operation"(%0) <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    "pdl.rewrite"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %2 = "pdl.apply_native_rewrite"(%1) <{name = "functor"}> : (!pdl.operation) -> !pdl.type
      %3 = "pdl.operation"(%2) <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept type_accept_2 {
            input: r#"func.func @extract(%attrs : !pdl.range<attribute>, %ops : !pdl.range<operation>, %types : !pdl.range<type>, %vals: !pdl.range<value>) {
  %attr = pdl_interp.extract 0 of %attrs : !pdl.attribute

  %op = pdl_interp.extract 1 of %ops : !pdl.operation

  %type = pdl_interp.extract 2 of %types : !pdl.type

  %val = pdl_interp.extract 3 of %vals : !pdl.value

  pdl_interp.finalize
}
"#,
            custom: r#"module {
  func.func @extract(%arg0: !pdl.range<attribute>, %arg1: !pdl.range<operation>, %arg2: !pdl.range<type>, %arg3: !pdl.range<value>) {
    %0 = pdl_interp.extract 0 of %arg0 : !pdl.attribute
    %1 = pdl_interp.extract 1 of %arg1 : !pdl.operation
    %2 = pdl_interp.extract 2 of %arg2 : !pdl.type
    %3 = pdl_interp.extract 3 of %arg3 : !pdl.value
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.range<attribute>, !pdl.range<operation>, !pdl.range<type>, !pdl.range<value>) -> (), sym_name = "extract"}> ({
  ^bb0(%arg0: !pdl.range<attribute>, %arg1: !pdl.range<operation>, %arg2: !pdl.range<type>, %arg3: !pdl.range<value>):
    %0 = "pdl_interp.extract"(%arg0) <{index = 0 : i32}> : (!pdl.range<attribute>) -> !pdl.attribute
    %1 = "pdl_interp.extract"(%arg1) <{index = 1 : i32}> : (!pdl.range<operation>) -> !pdl.operation
    %2 = "pdl_interp.extract"(%arg2) <{index = 2 : i32}> : (!pdl.range<type>) -> !pdl.type
    %3 = "pdl_interp.extract"(%arg3) <{index = 3 : i32}> : (!pdl.range<value>) -> !pdl.value
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept type_cover_0 {
            input: r#"module @replace_with_op {
  pdl.pattern : benefit(1) {
    %type = type : i32
    %root = operation "foo.op" -> (%type : !pdl.type)
    rewrite %root {
      %newOp = operation "foo.op" -> (%type : !pdl.type)
      replace %root with %newOp
    }
  }
}
"#,
            custom: r#"module @replace_with_op {
  pdl.pattern : benefit(1) {
    %0 = type : i32
    %1 = operation "foo.op"  -> (%0 : !pdl.type)
    rewrite %1 {
      %2 = operation "foo.op"  -> (%0 : !pdl.type)
      replace %1 with %2
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "replace_with_op"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.type"() <{constantType = i32}> : () -> !pdl.type
    %1 = "pdl.operation"(%0) <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    "pdl.rewrite"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %2 = "pdl.operation"(%0) <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
      "pdl.replace"(%1, %2) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!pdl.operation, !pdl.operation) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
