#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.operation`: Define an operation within a pattern
///
/// `pdl.operation` operations define operation nodes within a pattern. Within
/// a match sequence, i.e. when directly nested within a `pdl.pattern`, these
/// operations correspond to input operations, or those that already existing
/// within the MLIR module. Inside of a `pdl.rewrite`, these operations
/// correspond to operations that should be created as part of the replacement
/// sequence.
///
/// `pdl.operation`s are composed of a name, and a set of attribute, operand,
/// and result type values, that map to what those that would be on a
/// constructed instance of that operation. The results of a `pdl.operation` are
/// a handle to the operation itself. Handles to the results of the operation
/// can be extracted via `pdl.result`.
///
/// Example:
///
/// ```mlir
/// // Define an instance of a `foo.op` operation.
/// %op = pdl.operation "foo.op"(%arg0, %arg1 : !pdl.value, !pdl.value)
///   {"attrA" = %attr0} -> (%type, %type : !pdl.type, !pdl.type)
/// ```
///
/// When used within a matching context, the name of the operation may be
/// omitted.
///
/// When used within a rewriting context, i.e. when defined within a
/// `pdl.rewrite`, all of the result types must be "inferable". This means that
/// the type must be attributable to either a constant type value or the result
/// type of another entity, such as an attribute, the result of a
/// `apply_native_rewrite`, or the result type of another operation. If the
/// result type value does not meet any of these criteria, the operation must
/// override the `InferTypeOpInterface` to ensure that the result types can be
/// inferred.
///
/// The operands of the operation are interpreted in the following ways:
///
/// 1) A single !pdl.range<value>:
///
/// In this case, the single range is treated as all of the operands of the
/// operation.
///
/// ```mlir
/// // Define an instance with single range of operands.
/// %op = pdl.operation "func.return"(%allArgs : !pdl.range<value>)
/// ```
///
/// 2) A variadic number of either !pdl.value or !pdl.range<value>:
///
/// In this case, the inputs are expected to correspond with the operand groups
/// defined on the operation in ODS.
///
/// ```tablgen
/// // Given the following operation definition in ODS:
/// def MyIndirectCallOp {
///   let results = (outs FunctionType:$call, Variadic<AnyType>:$args);
/// }
/// ```
///
/// ```mlir
/// // We can match the operands as so:
/// %op = pdl.operation "my.indirect_call"(%call, %args : !pdl.value, !pdl.range<value>)
/// ```
///
/// The results of the operation are interpreted in the following ways:
///
/// 1) A single !pdl.range<type>:
///
/// In this case, the single range is treated as all of the result types of the
/// operation.
///
/// ```mlir
/// // Define an instance with single range of types.
/// %allResultTypes = pdl.types
/// %op = pdl.operation "builtin.unrealized_conversion_cast" -> (%allResultTypes : !pdl.types)
/// ```
///
/// 2) A variadic number of either !pdl.type or !pdl.range<type>:
///
/// In this case, the inputs are expected to correspond with the result groups
/// defined on the operation in ODS.
///
/// ```tablgen
/// // Given the following operation definition in ODS:
/// def MyOp {
///   let results = (outs SomeType:$result, Variadic<SomeType>:$otherResults);
/// }
/// ```
///
/// ```mlir
/// // We can match the results as so:
/// %result = pdl.type
/// %otherResults = pdl.types
/// %op = pdl.operation "foo.op" -> (%result, %otherResults : !pdl.type, !pdl.range<type>)
/// ```
#[mlir::op(
    "pdl.operation",
    format = "($opName^)? (`(` $operandValues^ `:` type($operandValues) `)`)? custom<OperationOpAttributes>($attributeValues, $attributeValueNames) (`->` `(` $typeValues^ `:` type($typeValues) `)`)? attr-dict",
    results(op),
    traits(AttrSizedOperandSegments),
    ods("opName" = C::Str),
    types(
        "operandValues" = Tp::Or(&[
            Tp::Dialect("pdl.value"),
            Tp::Dialect("pdl.range")
        ]),
        "attributeValues" = Tp::Dialect("pdl.attribute"),
        "typeValues" = Tp::Or(&[
            Tp::Dialect("pdl.type"),
            Tp::Dialect("pdl.range")
        ]),
        "op" = Tp::Dialect("pdl.operation")
    )
)]
pub struct OperationOp<'a> {
    #[slot(operand_values_ty, name = "operandValues")]
    pub operand_values: Vec<ValueId>,
    #[slot(attribute_values_ty, name = "attributeValues")]
    pub attribute_values: Vec<ValueId>,
    #[slot(type_values_ty, name = "typeValues")]
    pub type_values: Vec<ValueId>,
    #[attr(name = "opName")]
    pub op_name: Option<Attribute<'a>>,
    #[attr(name = "attributeValueNames")]
    pub attribute_value_names: Attribute<'a>,
    pub operand_values_ty: Vec<Type<'a>>,
    #[dtype(is = "!pdl.attribute")]
    pub attribute_values_ty: Type<'a>,
    pub type_values_ty: Vec<Type<'a>>,
    #[dtype(is = "!pdl.operation")]
    pub op: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept operation_accept_0 {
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
        accept operation_accept_1 {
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
        accept operation_accept_2 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%root: !transform.any_op) {
    transform.with_pdl_patterns %root : !transform.any_op {
    ^bb0(%arg0: !transform.any_op):
      pdl.pattern @func_return : benefit(1) {
        %0 = pdl.operation "func.return"
        pdl.rewrite %0 with "transform.dialect"
      }

      sequence %arg0 : !transform.any_op failures(propagate) {
      ^bb1(%arg1: !transform.any_op):
        %0 = pdl_match @func_return in %arg1 : (!transform.any_op) -> !transform.op<"func.return">
        transform.debug.emit_remark_at %0, "matched" : !transform.op<"func.return">
      }
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.with_pdl_patterns %arg0 : !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      pdl.pattern @func_return : benefit(1) {
        %0 = operation "func.return" 
        rewrite %0 with "transform.dialect"
      }
      sequence %arg1 : !transform.any_op failures(propagate) {
      ^bb0(%arg2: !transform.any_op):
        %0 = pdl_match @func_return in %arg2 : (!transform.any_op) -> !transform.op<"func.return">
        transform.debug.emit_remark_at %0, "matched" : !transform.op<"func.return">
      }
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.with_pdl_patterns"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "pdl.pattern"() <{benefit = 1 : i16, sym_name = "func_return"}> ({
        %1 = "pdl.operation"() <{attributeValueNames = [], opName = "func.return", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
        "pdl.rewrite"(%1) <{name = "transform.dialect", operandSegmentSizes = array<i32: 1, 0>}> ({
        }) : (!pdl.operation) -> ()
      }) : () -> ()
      "transform.sequence"(%arg1) <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 1, 0>}> ({
      ^bb0(%arg2: !transform.any_op):
        %0 = "transform.pdl_match"(%arg2) <{pattern_name = @func_return}> : (!transform.any_op) -> !transform.op<"func.return">
        "transform.debug.emit_remark_at"(%0) <{message = "matched"}> : (!transform.op<"func.return">) -> ()
        "transform.yield"() : () -> ()
      }) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept operation_cover_0 {
            input: r#"// We can match the results as so:
%result = pdl.type
%otherResults = pdl.types
%op = pdl.operation "foo.op" -> (%result, %otherResults : !pdl.type, !pdl.range<type>)
"#,
            custom: r#"module {
  %0 = pdl.type
  %1 = pdl.types
  %2 = pdl.operation "foo.op"  -> (%0, %1 : !pdl.type, !pdl.range<type>)
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "pdl.type"() : () -> !pdl.type
  %1 = "pdl.types"() : () -> !pdl.range<type>
  %2 = "pdl.operation"(%0, %1) <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 2>}> : (!pdl.type, !pdl.range<type>) -> !pdl.operation
}) : () -> ()

"#,
        }
        accept operation_cover_1 {
            input: r#"pdl.pattern @apply_rewrite_with_no_results : benefit(1) {
  %root = operation
  rewrite %root {
    apply_native_rewrite "NativeRewrite"(%root : !pdl.operation)
  }
}
"#,
            custom: r#"module {
  pdl.pattern @apply_rewrite_with_no_results : benefit(1) {
    %0 = operation 
    rewrite %0 {
      apply_native_rewrite "NativeRewrite"(%0 : !pdl.operation)
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "apply_rewrite_with_no_results"}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl.rewrite"(%0) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "pdl.apply_native_rewrite"(%0) <{name = "NativeRewrite"}> : (!pdl.operation) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept operation_cover_2 {
            input: r#"module @external {
  pdl.pattern : benefit(1) {
    %input = operand
    %root = operation "foo.op"(%input : !pdl.value)
    rewrite %root with "rewriter"(%input : !pdl.value)
  }
}
"#,
            custom: r#"module @external {
  pdl.pattern : benefit(1) {
    %0 = operand
    %1 = operation "foo.op"(%0 : !pdl.value) 
    rewrite %1 with "rewriter"(%0 : !pdl.value)
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "external"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.operand"() : () -> !pdl.value
    %1 = "pdl.operation"(%0) <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 1, 0, 0>}> : (!pdl.value) -> !pdl.operation
    "pdl.rewrite"(%1, %0) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 1>}> ({
    }) : (!pdl.operation, !pdl.value) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept operation_cover_3 {
            input: r#"module @operation_attributes {
  pdl.pattern : benefit(1) {
    %attr = attribute
    %root = operation "foo.op" {"attr" = %attr}
    rewrite %root {
      %attr1 = attribute = true
      %newOp = operation "foo.op" {"attr" = %attr, "attr1" = %attr1}
      erase %root
    }
  }
}
"#,
            custom: r#"module @operation_attributes {
  pdl.pattern : benefit(1) {
    %0 = attribute
    %1 = operation "foo.op"  {"attr" = %0}
    rewrite %1 {
      %2 = attribute = true
      %3 = operation "foo.op"  {"attr" = %0, "attr1" = %2}
      erase %1
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "operation_attributes"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.attribute"() : () -> !pdl.attribute
    %1 = "pdl.operation"(%0) <{attributeValueNames = ["attr"], opName = "foo.op", operandSegmentSizes = array<i32: 0, 1, 0>}> : (!pdl.attribute) -> !pdl.operation
    "pdl.rewrite"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %2 = "pdl.attribute"() <{value = true}> : () -> !pdl.attribute
      %3 = "pdl.operation"(%0, %2) <{attributeValueNames = ["attr", "attr1"], opName = "foo.op", operandSegmentSizes = array<i32: 0, 2, 0>}> : (!pdl.attribute, !pdl.attribute) -> !pdl.operation
      "pdl.erase"(%1) : (!pdl.operation) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
