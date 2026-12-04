#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.range`: Construct a range of pdl entities
///
/// `pdl.range` operations construct a range from a given set of PDL entities,
/// which all share the same underlying element type. For example, a
/// `!pdl.range<value>` may be constructed from a list of `!pdl.value`
/// or `!pdl.range<value>` entities.
///
/// Example:
///
/// ```mlir
/// // Construct a range of values.
/// %valueRange = pdl.range %inputValue, %inputRange : !pdl.value, !pdl.range<value>
///
/// // Construct a range of types.
/// %typeRange = pdl.range %inputType, %inputRange : !pdl.type, !pdl.range<type>
///
/// // Construct an empty range of types.
/// %valueRange = pdl.range : !pdl.range<type>
/// ```
///
/// TODO: Range construction is currently limited to rewrites, but it could
/// be extended to constraints under certain circustances; i.e., if we can
/// determine how to extract the underlying elements. If we can't, e.g. if
/// there are multiple sub ranges used for construction, we won't be able
/// to determine their sizes during constraint time.
#[mlir::op(
    "pdl.range",
    format = "($arguments^ `:` type($arguments))? custom<RangeType>(ref(type($arguments)), type($result)) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [RewriteOp]
    ),
    effects(),
    types("result" = Tp::Dialect("pdl.range"))
)]
pub struct RangeOp<'a> {
    #[slot(arguments_ty)]
    pub arguments: Vec<ValueId>,
    pub arguments_ty: Vec<Type<'a>>,
    #[dtype(strip = "pdl.range")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept range_accept_0 {
            input: r#"module @single_result_range {


  pdl.pattern : benefit(1) {
    %types = types : [i64]
    %root = operation -> (%types : !pdl.range<type>)
    rewrite %root with "rewriter"
  }
}
"#,
            custom: r#"module @single_result_range {
  pdl.pattern : benefit(1) {
    %0 = types : [i64]
    %1 = operation  -> (%0 : !pdl.range<type>)
    rewrite %1 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "single_result_range"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.types"() <{constantTypes = [i64]}> : () -> !pdl.range<type>
    %1 = "pdl.operation"(%0) <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.range<type>) -> !pdl.operation
    "pdl.rewrite"(%1) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept range_accept_1 {
            input: r#"func.func @users(%value: !pdl.value, %values: !pdl.range<value>) {
  %ops1 = pdl_interp.get_users of %value : !pdl.value

  %ops2 = pdl_interp.get_users of %values : !pdl.range<value>

  pdl_interp.finalize
}
"#,
            custom: r#"module {
  func.func @users(%arg0: !pdl.value, %arg1: !pdl.range<value>) {
    %0 = pdl_interp.get_users of %arg0 : !pdl.value
    %1 = pdl_interp.get_users of %arg1 : !pdl.range<value>
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.value, !pdl.range<value>) -> (), sym_name = "users"}> ({
  ^bb0(%arg0: !pdl.value, %arg1: !pdl.range<value>):
    %0 = "pdl_interp.get_users"(%arg0) : (!pdl.value) -> !pdl.range<operation>
    %1 = "pdl_interp.get_users"(%arg1) : (!pdl.range<value>) -> !pdl.range<operation>
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept range_accept_2 {
            input: r#"func.func @foreach(%ops: !pdl.range<operation>) {
  pdl_interp.foreach %op : !pdl.operation in %ops {
    %val = pdl_interp.get_result 0 of %op
    pdl_interp.continue
  } -> ^end

  ^end:
    pdl_interp.finalize
}
"#,
            custom: r#"module {
  func.func @foreach(%arg0: !pdl.range<operation>) {
    pdl_interp.foreach %arg1 : !pdl.operation in %arg0 {
      %0 = pdl_interp.get_result 0 of %arg1
      pdl_interp.continue
    } -> ^bb1
  ^bb1:  // pred: ^bb0
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.range<operation>) -> (), sym_name = "foreach"}> ({
  ^bb0(%arg0: !pdl.range<operation>):
    "pdl_interp.foreach"(%arg0)[^bb1] ({
    ^bb0(%arg1: !pdl.operation):
      %0 = "pdl_interp.get_result"(%arg1) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl_interp.continue"() : () -> ()
    }) : (!pdl.range<operation>) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept range_cover_0 {
            input: r#"module @range_op {
  pdl.pattern : benefit(1) {
    %operand = pdl.operand
    %root = operation "foo.op"(%operand : !pdl.value)
    rewrite %root {
      %emptyRange = pdl.range : !pdl.range<value>
      %range = pdl.range %operand, %emptyRange : !pdl.value, !pdl.range<value>
    }
  }
}
"#,
            custom: r#"module @range_op {
  pdl.pattern : benefit(1) {
    %0 = operand
    %1 = operation "foo.op"(%0 : !pdl.value) 
    rewrite %1 {
      %2 = range : !pdl.range<value>
      %3 = range %0, %2 : !pdl.value, !pdl.range<value> 
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "range_op"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.operand"() : () -> !pdl.value
    %1 = "pdl.operation"(%0) <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 1, 0, 0>}> : (!pdl.value) -> !pdl.operation
    "pdl.rewrite"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %2 = "pdl.range"() : () -> !pdl.range<value>
      %3 = "pdl.range"(%0, %2) : (!pdl.value, !pdl.range<value>) -> !pdl.range<value>
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
