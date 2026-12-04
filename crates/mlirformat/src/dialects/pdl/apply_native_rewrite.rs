#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.apply_native_rewrite`: Apply a native rewrite method inside of pdl.rewrite region
///
/// `pdl.apply_native_rewrite` operations apply a native C++ function, that has
/// been registered externally with the consumer of PDL, to perform a rewrite
/// and optionally return a number of values. The native function may accept any
/// number of arguments. This operation is used within a pdl.rewrite region to enable
/// the interleaving of native rewrite methods with other pdl constructs.
///
/// Example:
///
/// ```mlir
/// // Apply a native rewrite method that returns an attribute.
/// %ret = pdl.apply_native_rewrite "myNativeFunc"(%arg0, %attr1) : !pdl.attribute
/// ```
///
/// ```c++
/// // The native rewrite as defined in C++:
/// static Attribute myNativeFunc(PatternRewriter &rewriter, Value arg0, Attribute arg1) {
///   // Just return the second arg.
///   return arg1;
/// }
///
/// void registerNativeRewrite(PDLPatternModule &pdlModule) {
///   pdlModule.registerRewriteFunction("myNativeFunc", myNativeFunc);
/// }
/// ```
#[mlir::op(
    "pdl.apply_native_rewrite",
    format = "$name (`(` $args^ `:` type($args) `)`)? (`:` type($results)^)? attr-dict",
    results(results),
    traits(HasParent = [RewriteOp]),
    ods("name" = C::Str)
)]
pub struct ApplyNativeRewriteOp<'a> {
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
        accept apply_native_rewrite_hand {
            input: r#"pdl.pattern @p : benefit(1) {
  %root = operation "foo.op"
  rewrite %root {
    %r = apply_native_rewrite "NativeRewrite"(%root : !pdl.operation) : !pdl.operation
    replace %root with %r
  }
}
"#,
            custom: r#"module {
  pdl.pattern @p : benefit(1) {
    %0 = operation "foo.op" 
    rewrite %0 {
      %1 = apply_native_rewrite "NativeRewrite"(%0 : !pdl.operation) : !pdl.operation
      replace %0 with %1
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "p"}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl.rewrite"(%0) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %1 = "pdl.apply_native_rewrite"(%0) <{name = "NativeRewrite"}> : (!pdl.operation) -> !pdl.operation
      "pdl.replace"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!pdl.operation, !pdl.operation) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_native_rewrite_cover_0 {
            input: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "p"}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl.rewrite"(%0) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %1 = "pdl.apply_native_rewrite"() <{name = "NativeRewrite"}> : () -> !pdl.operation
      "pdl.replace"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!pdl.operation, !pdl.operation) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  pdl.pattern @p : benefit(1) {
    %0 = operation "foo.op" 
    rewrite %0 {
      %1 = apply_native_rewrite "NativeRewrite" : !pdl.operation
      replace %0 with %1
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "p"}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl.rewrite"(%0) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %1 = "pdl.apply_native_rewrite"() <{name = "NativeRewrite"}> : () -> !pdl.operation
      "pdl.replace"(%0, %1) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!pdl.operation, !pdl.operation) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_native_rewrite_variant3_hand_cover_0 {
            input: r#"pdl.pattern @p : benefit(1) {
  %root = pdl.operation "foo.op"
  pdl.rewrite %root {
    pdl.apply_native_rewrite "R"(%root : !pdl.operation)
  }
}
"#,
            custom: r#"module {
  pdl.pattern @p : benefit(1) {
    %0 = operation "foo.op" 
    rewrite %0 {
      apply_native_rewrite "R"(%0 : !pdl.operation)
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "p"}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl.rewrite"(%0) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "pdl.apply_native_rewrite"(%0) <{name = "R"}> : (!pdl.operation) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
