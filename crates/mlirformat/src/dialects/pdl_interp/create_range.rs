#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.create_range`: Construct a range of PDL entities
///
/// `pdl_interp.create_range` operations construct a range from a given set of PDL
/// entities, which all share the same underlying element type. For example, a
/// `!pdl.range<value>` may be constructed from a list of `!pdl.value`
/// or `!pdl.range<value>` entities.
///
/// Example:
///
/// ```mlir
/// // Construct a range of values.
/// %valueRange = pdl_interp.create_range %inputValue, %inputRange : !pdl.value, !pdl.range<value>
///
/// // Construct a range of types.
/// %typeRange = pdl_interp.create_range %inputType, %inputRange : !pdl.type, !pdl.range<type>
///
/// // Construct an empty range of types.
/// %valueRange = pdl_interp.create_range : !pdl.range<type>
/// ```
#[mlir::op(
    "pdl_interp.create_range",
    format = "($arguments^ `:` type($arguments))? custom<RangeType>(ref(type($arguments)), type($result)) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("result" = Tp::Dialect("pdl.range"))
)]
pub struct CreateRangeOp<'a> {
    #[slot(arguments_ty)]
    pub arguments: Vec<ValueId>,
    pub arguments_ty: Vec<Type<'a>>,
    #[dtype(strip = "pdl.range")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept create_range_doc {
            input: r#"func.func @f(%inputValue: !pdl.value, %inputRange: !pdl.range<value>) {
  // Construct a range of values.
  %valueRange = pdl_interp.create_range %inputValue, %inputRange : !pdl.value, !pdl.range<value>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.value, %arg1: !pdl.range<value>) {
    %0 = pdl_interp.create_range %arg0, %arg1 : !pdl.value, !pdl.range<value> 
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.value, !pdl.range<value>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.value, %arg1: !pdl.range<value>):
    %0 = "pdl_interp.create_range"(%arg0, %arg1) : (!pdl.value, !pdl.range<value>) -> !pdl.range<value>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_range_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.value, !pdl.range<value>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.value, %arg1: !pdl.range<value>):
    %0 = "pdl_interp.create_range"() : () -> !pdl.range<value>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.value, %arg1: !pdl.range<value>) {
    %0 = pdl_interp.create_range : !pdl.range<value>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.value, !pdl.range<value>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.value, %arg1: !pdl.range<value>):
    %0 = "pdl_interp.create_range"() : () -> !pdl.range<value>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
