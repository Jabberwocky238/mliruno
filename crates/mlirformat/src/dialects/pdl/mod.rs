//! The `pdl` dialect, as upstream's `PDLOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod apply_native_constraint;
pub use apply_native_constraint::*;
mod apply_native_rewrite;
pub use apply_native_rewrite::*;
mod attribute;
pub use attribute::*;
mod erase;
pub use erase::*;
mod operand;
pub use operand::*;
mod operands;
pub use operands::*;
mod operation;
pub use operation::*;
mod pattern;
pub use pattern::*;
mod range;
pub use range::*;
mod replace;
pub use replace::*;
mod result;
pub use result::*;
mod results;
pub use results::*;
mod rewrite;
pub use rewrite::*;
mod r#type;
pub use r#type::*;
mod types;
pub use types::*;
mod _verify;

/// The `pdl` dialect.
#[mlir::dialect(
    "pdl",
    ops = [
        ApplyNativeConstraintOp<'a>,
        ApplyNativeRewriteOp<'a>,
        AttributeOp<'a>,
        EraseOp<'a>,
        OperandOp<'a>,
        OperandsOp<'a>,
        OperationOp<'a>,
        PatternOp<'a>,
        RangeOp<'a>,
        ReplaceOp<'a>,
        ResultOp<'a>,
        ResultsOp<'a>,
        RewriteOp<'a>,
        TypeOp<'a>,
        TypesOp<'a>
    ],
    interfaces = [
        SymbolOpInterface(
            PatternOp
        )
    ]
)]
pub enum PdlDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept pdl_combined_0 {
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
        accept pdl_combined_1 {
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
        accept pdl_combined_2 {
            input: r#"module @constraint_with_unused_result {
  pdl.pattern : benefit(1) {
    %root = operation
    %attr = pdl.apply_native_constraint "check_op_and_get_attr_constr"(%root : !pdl.operation) : !pdl.attribute
    rewrite %root with "rewriter"
  }
}
"#,
            custom: r#"module @constraint_with_unused_result {
  pdl.pattern : benefit(1) {
    %0 = operation 
    %1 = apply_native_constraint "check_op_and_get_attr_constr"(%0 : !pdl.operation) : !pdl.attribute
    rewrite %0 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "constraint_with_unused_result"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    %1 = "pdl.apply_native_constraint"(%0) <{isNegated = false, name = "check_op_and_get_attr_constr"}> : (!pdl.operation) -> !pdl.attribute
    "pdl.rewrite"(%0) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pdl_dialect_cover_0 {
            input: r#"func.func @foo(%arg0: index) {
  %0 = arith.addi %arg0, %arg0 : index
  return
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%root: !transform.any_op) {
    transform.with_pdl_patterns %root : !transform.any_op {
    ^bb0(%arg0: !transform.any_op):
      pdl.pattern @addi : benefit(1) {
        %0 = pdl.operands
        %1 = pdl.types
        %2 = pdl.operation "arith.addi"(%0 : !pdl.range<value>) -> (%1 : !pdl.range<type>)
        pdl.rewrite %2 with "transform.dialect"
      }

      transform.sequence %arg0 : !transform.any_op failures(propagate) {
      ^bb0(%arg1: !transform.any_op):
        %0 = pdl_match @addi in %arg1 : (!transform.any_op) -> !transform.any_op
        %1 = pdl_match @addi in %arg1 : (!transform.any_op) -> !transform.any_op
        %2 = merge_handles deduplicate %0, %1 : !transform.any_op
        %3 = num_associations %2 : (!transform.any_op) -> !transform.param<i64>
        transform.debug.emit_param_as_remark  %3 : !transform.param<i64>
      }
    }
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @foo(%arg0: index) {
    %0 = arith.addi %arg0, %arg0 : index
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      transform.with_pdl_patterns %arg0 : !transform.any_op {
      ^bb0(%arg1: !transform.any_op):
        pdl.pattern @addi : benefit(1) {
          %0 = operands
          %1 = types
          %2 = operation "arith.addi"(%0 : !pdl.range<value>)  -> (%1 : !pdl.range<type>)
          rewrite %2 with "transform.dialect"
        }
        sequence %arg1 : !transform.any_op failures(propagate) {
        ^bb0(%arg2: !transform.any_op):
          %0 = pdl_match @addi in %arg2 : (!transform.any_op) -> !transform.any_op
          %1 = pdl_match @addi in %arg2 : (!transform.any_op) -> !transform.any_op
          %2 = merge_handles deduplicate %0, %1 : !transform.any_op
          %3 = num_associations %2 : (!transform.any_op) -> !transform.param<i64>
          transform.debug.emit_param_as_remark %3 : !transform.param<i64>
        }
      }
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "foo"}> ({
  ^bb0(%arg3: index):
    %7 = "arith.addi"(%arg3, %arg3) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      "transform.with_pdl_patterns"(%arg0) ({
      ^bb0(%arg1: !transform.any_op):
        "pdl.pattern"() <{benefit = 1 : i16, sym_name = "addi"}> ({
          %4 = "pdl.operands"() : () -> !pdl.range<value>
          %5 = "pdl.types"() : () -> !pdl.range<type>
          %6 = "pdl.operation"(%4, %5) <{attributeValueNames = [], opName = "arith.addi", operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.range<value>, !pdl.range<type>) -> !pdl.operation
          "pdl.rewrite"(%6) <{name = "transform.dialect", operandSegmentSizes = array<i32: 1, 0>}> ({
          }) : (!pdl.operation) -> ()
        }) : () -> ()
        "transform.sequence"(%arg1) <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 1, 0>}> ({
        ^bb0(%arg2: !transform.any_op):
          %0 = "transform.pdl_match"(%arg2) <{pattern_name = @addi}> : (!transform.any_op) -> !transform.any_op
          %1 = "transform.pdl_match"(%arg2) <{pattern_name = @addi}> : (!transform.any_op) -> !transform.any_op
          %2 = "transform.merge_handles"(%0, %1) <{deduplicate}> : (!transform.any_op, !transform.any_op) -> !transform.any_op
          %3 = "transform.num_associations"(%2) : (!transform.any_op) -> !transform.param<i64>
          "transform.debug.emit_param_as_remark"(%3) : (!transform.param<i64>) -> ()
          "transform.yield"() : () -> ()
        }) : (!transform.any_op) -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept pdl_dialect_cover_1 {
            input: r#"module @type_literal {

  // Check the correct lowering of a type that hasn't been bound.
  pdl.pattern : benefit(1) {
    %type = type : i32
    %types = types : [i32, i64]
    pdl.apply_native_constraint "constraint"(%type, %types: !pdl.type, !pdl.range<type>)

    %root = operation
    rewrite %root with "rewriter"
  }
}
"#,
            custom: r#"module @type_literal {
  pdl.pattern : benefit(1) {
    %0 = type : i32
    %1 = types : [i32, i64]
    apply_native_constraint "constraint"(%0, %1 : !pdl.type, !pdl.range<type>)
    %2 = operation 
    rewrite %2 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "type_literal"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.type"() <{constantType = i32}> : () -> !pdl.type
    %1 = "pdl.types"() <{constantTypes = [i32, i64]}> : () -> !pdl.range<type>
    "pdl.apply_native_constraint"(%0, %1) <{isNegated = false, name = "constraint"}> : (!pdl.type, !pdl.range<type>) -> ()
    %2 = "pdl.operation"() <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl.rewrite"(%2) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pdl_dialect_cover_2 {
            input: r#"module @variadic_results_at {
  // Check the correct lowering when using selected results of an operation
  // and passing it them as an operand to another operation.

  pdl.pattern @variadic_results_at : benefit(1) {
    %type = type
    %types = types
    %val = operand
    %op = operation -> (%types, %type : !pdl.range<type>, !pdl.type)
    %vals = results 0 of %op -> !pdl.range<value>
    %root1 = operation(%vals, %val : !pdl.range<value>, !pdl.value)
    %root2 = operation(%val, %vals : !pdl.value, !pdl.range<value>)
    rewrite with "rewriter"(%root1, %root2 : !pdl.operation, !pdl.operation)
  }
}
"#,
            custom: r#"module @variadic_results_at {
  pdl.pattern @variadic_results_at : benefit(1) {
    %0 = type
    %1 = types
    %2 = operand
    %3 = operation  -> (%1, %0 : !pdl.range<type>, !pdl.type)
    %4 = results 0 of %3  -> !pdl.range<value>
    %5 = operation(%4, %2 : !pdl.range<value>, !pdl.value) 
    %6 = operation(%2, %4 : !pdl.value, !pdl.range<value>) 
    rewrite with "rewriter"(%5, %6 : !pdl.operation, !pdl.operation)
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "variadic_results_at"}> ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "variadic_results_at"}> ({
    %0 = "pdl.type"() : () -> !pdl.type
    %1 = "pdl.types"() : () -> !pdl.range<type>
    %2 = "pdl.operand"() : () -> !pdl.value
    %3 = "pdl.operation"(%1, %0) <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 2>}> : (!pdl.range<type>, !pdl.type) -> !pdl.operation
    %4 = "pdl.results"(%3) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.range<value>
    %5 = "pdl.operation"(%4, %2) <{attributeValueNames = [], operandSegmentSizes = array<i32: 2, 0, 0>}> : (!pdl.range<value>, !pdl.value) -> !pdl.operation
    %6 = "pdl.operation"(%2, %4) <{attributeValueNames = [], operandSegmentSizes = array<i32: 2, 0, 0>}> : (!pdl.value, !pdl.range<value>) -> !pdl.operation
    "pdl.rewrite"(%5, %6) <{name = "rewriter", operandSegmentSizes = array<i32: 0, 2>}> ({
    }) : (!pdl.operation, !pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pdl_dialect_cover_3 {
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
        accept pdl_dialect_cover_4 {
            input: r#"pdl.pattern @operations : benefit(1) {
  // Operation with attributes and results.
  %attribute = attribute
  %type = type
  %op0 = operation {"attr" = %attribute} -> (%type : !pdl.type)
  %op0_result = pdl.result 0 of %op0

  // Operation with input.
  %input = operand
  %root = operation(%op0_result, %input : !pdl.value, !pdl.value)
  rewrite %root with "rewriter"
}
"#,
            custom: r#"module {
  pdl.pattern @operations : benefit(1) {
    %0 = attribute
    %1 = type
    %2 = operation  {"attr" = %0} -> (%1 : !pdl.type)
    %3 = result 0 of %2
    %4 = operand
    %5 = operation(%3, %4 : !pdl.value, !pdl.value) 
    rewrite %5 with "rewriter"
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "operations"}> ({
    %0 = "pdl.attribute"() : () -> !pdl.attribute
    %1 = "pdl.type"() : () -> !pdl.type
    %2 = "pdl.operation"(%0, %1) <{attributeValueNames = ["attr"], operandSegmentSizes = array<i32: 0, 1, 1>}> : (!pdl.attribute, !pdl.type) -> !pdl.operation
    %3 = "pdl.result"(%2) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %4 = "pdl.operand"() : () -> !pdl.value
    %5 = "pdl.operation"(%3, %4) <{attributeValueNames = [], operandSegmentSizes = array<i32: 2, 0, 0>}> : (!pdl.value, !pdl.value) -> !pdl.operation
    "pdl.rewrite"(%5) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pdl_dialect_cover_5 {
            input: r#"// Check that the result type of an operation within a rewrite can be inferred
// from a pdl.replace.
pdl.pattern @infer_type_from_operation_replace : benefit(1) {
  %type1 = type : i32
  %type2 = type
  %root = operation -> (%type1, %type2 : !pdl.type, !pdl.type)
  rewrite %root {
    %type3 = type
    %newOp = operation "foo.op" -> (%type1, %type3 : !pdl.type, !pdl.type)
    replace %root with %newOp
  }
}
"#,
            custom: r#"module {
  pdl.pattern @infer_type_from_operation_replace : benefit(1) {
    %0 = type : i32
    %1 = type
    %2 = operation  -> (%0, %1 : !pdl.type, !pdl.type)
    rewrite %2 {
      %3 = type
      %4 = operation "foo.op"  -> (%0, %3 : !pdl.type, !pdl.type)
      replace %2 with %4
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "infer_type_from_operation_replace"}> ({
    %0 = "pdl.type"() <{constantType = i32}> : () -> !pdl.type
    %1 = "pdl.type"() : () -> !pdl.type
    %2 = "pdl.operation"(%0, %1) <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 2>}> : (!pdl.type, !pdl.type) -> !pdl.operation
    "pdl.rewrite"(%2) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %3 = "pdl.type"() : () -> !pdl.type
      %4 = "pdl.operation"(%0, %3) <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 2>}> : (!pdl.type, !pdl.type) -> !pdl.operation
      "pdl.replace"(%2, %4) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!pdl.operation, !pdl.operation) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept pdl_dialect_cover_6 {
            input: r#"module @patterns {
  // fc_fwd
  pdl.pattern : benefit(1) {
    %in_type = pdl.type
    %out_type = pdl.type
    %weight_type = pdl.type
    %rxact = pdl.operand : %in_type
    %weight = pdl.operand : %weight_type

    %attr0 = pdl.attribute = false
    %op0 = pdl.operation "tf.MatMul" (%rxact, %weight : !pdl.value, !pdl.value) {"transpose_a" = %attr0, "transpose_b" = %attr0} -> (%out_type : !pdl.type)

    pdl.rewrite %op0 {
      %op1 = pdl.operation "kernel.FcFwd" (%rxact, %weight : !pdl.value, !pdl.value) -> (%out_type : !pdl.type)
      %val1 = pdl.result 0 of %op1  // txact
      pdl.replace %op0 with (%val1 : !pdl.value)  // tf.MatMul
    }
  }

  // fc_bwd
  pdl.pattern : benefit(4) {
    %in_type = pdl.type
    %out_type = pdl.type
    %weight_type = pdl.type
    %const_type = pdl.type
    %rxact = pdl.operand : %in_type
    %rxdelta = pdl.operand : %out_type
    %weight = pdl.operand : %weight_type

    %attr0 = pdl.attribute = true
    %attr1 = pdl.attribute = false
    %op0 = pdl.operation "tf.MatMul" (%rxact, %rxdelta : !pdl.value, !pdl.value) {"transpose_a" = %attr0, "transpose_b" = %attr1} -> (%weight_type : !pdl.type)
    %val0 = pdl.result 0 of %op0
    %op1 = pdl.operation "tf.Const" -> (%const_type : !pdl.type)
    %val1 = pdl.result 0 of %op1
    %op2 = pdl.operation "tf.Mul" (%val0, %val1 : !pdl.value, !pdl.value) -> (%weight_type : !pdl.type)
    %val2 = pdl.result 0 of %op2
    %op3 = pdl.operation "tf.Sub" (%weight, %val2 : !pdl.value, !pdl.value) -> (%weight_type : !pdl.type)

    pdl.rewrite %op3 {
      %op4 = pdl.operation "kernel.FcBwd" (%rxact, %rxdelta, %weight : !pdl.value, !pdl.value, !pdl.value) -> (%weight_type : !pdl.type)
      %val4 = pdl.result 0 of %op4  // weight_out
      pdl.replace %op3 with (%val4 : !pdl.value)  // tf.Sub
      pdl.erase %op2  // tf.Mul
      pdl.erase %op1  // tf.Const
      pdl.erase %op0  // tf.MatMul
    }
  }

  // softmax_cross_entropy
  pdl.pattern : benefit(6) {
    %in_type = pdl.type
    %label_type = pdl.type
    %loss_type = pdl.type
    %mean_loss_type = pdl.type
    %mean_const_type = pdl.type
    %mul_const_type = pdl.type
    %rxact = pdl.operand : %in_type
    %rxlabel = pdl.operand : %label_type

    %op0 = pdl.operation "tf.SparseSoftmaxCrossEntropyWithLogits" (%rxact, %rxlabel : !pdl.value, !pdl.value) -> (%loss_type, %in_type : !pdl.type, !pdl.type)
    %val0_0 = pdl.result 0 of %op0  // loss
    %val0_1 = pdl.result 1 of %op0  // gradient
    %op1 = pdl.operation "tf.Const" -> (%mean_const_type : !pdl.type)
    %val1 = pdl.result 0 of %op1
    %op2 = pdl.operation "tf.Mean" (%val0_0, %val1 : !pdl.value, !pdl.value) -> (%mean_loss_type : !pdl.type)
    %val2 = pdl.result 0 of %op2
    %op3 = pdl.operation "tf.PreventGradient" (%val0_1 : !pdl.value) -> (%in_type : !pdl.type)
    %val3 = pdl.result 0 of %op3
    %op4 = pdl.operation "tf.Const" -> (%mul_const_type : !pdl.type)
    %val4 = pdl.result 0 of %op4
    %op5 = pdl.operation "tf.Mul" (%val3, %val4 : !pdl.value, !pdl.value) -> (%in_type : !pdl.type)

    pdl.rewrite {  // roots: %op2, %op5
      %op6 = pdl.operation "kernel.SoftmaxCrossEntropy" (%rxact, %rxlabel : !pdl.value, !pdl.value) -> (%mean_loss_type, %in_type : !pdl.type, !pdl.type)
      %val6_0 = pdl.result 0 of %op6  // txloss
      %val6_1 = pdl.result 1 of %op6  // txdelta
      pdl.replace %op5 with (%val6_1 : !pdl.value)  // tf.Mul
      pdl.erase %op4  // tf.Const
      pdl.erase %op3  // tf.PreventGradient
      pdl.replace %op2 with (%val6_0 : !pdl.value)  // tf.Mean
      pdl.erase %op1  // tf.Const
      pdl.erase %op0  // tf.SparseSoftmaxCrossEntropyWithLogits
    }
  }
}
"#,
            custom: r#"module @patterns {
  pdl.pattern : benefit(1) {
    %0 = type
    %1 = type
    %2 = type
    %3 = operand : %0
    %4 = operand : %2
    %5 = attribute = false
    %6 = operation "tf.MatMul"(%3, %4 : !pdl.value, !pdl.value)  {"transpose_a" = %5, "transpose_b" = %5} -> (%1 : !pdl.type)
    rewrite %6 {
      %7 = operation "kernel.FcFwd"(%3, %4 : !pdl.value, !pdl.value)  -> (%1 : !pdl.type)
      %8 = result 0 of %7
      replace %6 with(%8 : !pdl.value)
    }
  }
  pdl.pattern : benefit(4) {
    %0 = type
    %1 = type
    %2 = type
    %3 = type
    %4 = operand : %0
    %5 = operand : %1
    %6 = operand : %2
    %7 = attribute = true
    %8 = attribute = false
    %9 = operation "tf.MatMul"(%4, %5 : !pdl.value, !pdl.value)  {"transpose_a" = %7, "transpose_b" = %8} -> (%2 : !pdl.type)
    %10 = result 0 of %9
    %11 = operation "tf.Const"  -> (%3 : !pdl.type)
    %12 = result 0 of %11
    %13 = operation "tf.Mul"(%10, %12 : !pdl.value, !pdl.value)  -> (%2 : !pdl.type)
    %14 = result 0 of %13
    %15 = operation "tf.Sub"(%6, %14 : !pdl.value, !pdl.value)  -> (%2 : !pdl.type)
    rewrite %15 {
      %16 = operation "kernel.FcBwd"(%4, %5, %6 : !pdl.value, !pdl.value, !pdl.value)  -> (%2 : !pdl.type)
      %17 = result 0 of %16
      replace %15 with(%17 : !pdl.value)
      erase %13
      erase %11
      erase %9
    }
  }
  pdl.pattern : benefit(6) {
    %0 = type
    %1 = type
    %2 = type
    %3 = type
    %4 = type
    %5 = type
    %6 = operand : %0
    %7 = operand : %1
    %8 = operation "tf.SparseSoftmaxCrossEntropyWithLogits"(%6, %7 : !pdl.value, !pdl.value)  -> (%2, %0 : !pdl.type, !pdl.type)
    %9 = result 0 of %8
    %10 = result 1 of %8
    %11 = operation "tf.Const"  -> (%4 : !pdl.type)
    %12 = result 0 of %11
    %13 = operation "tf.Mean"(%9, %12 : !pdl.value, !pdl.value)  -> (%3 : !pdl.type)
    %14 = result 0 of %13
    %15 = operation "tf.PreventGradient"(%10 : !pdl.value)  -> (%0 : !pdl.type)
    %16 = result 0 of %15
    %17 = operation "tf.Const"  -> (%5 : !pdl.type)
    %18 = result 0 of %17
    %19 = operation "tf.Mul"(%16, %18 : !pdl.value, !pdl.value)  -> (%0 : !pdl.type)
    rewrite {
      %20 = operation "kernel.SoftmaxCrossEntropy"(%6, %7 : !pdl.value, !pdl.value)  -> (%3, %0 : !pdl.type, !pdl.type)
      %21 = result 0 of %20
      %22 = result 1 of %20
      replace %19 with(%22 : !pdl.value)
      erase %17
      erase %15
      replace %13 with(%21 : !pdl.value)
      erase %11
      erase %8
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "patterns"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %41 = "pdl.type"() : () -> !pdl.type
    %42 = "pdl.type"() : () -> !pdl.type
    %43 = "pdl.type"() : () -> !pdl.type
    %44 = "pdl.operand"(%41) : (!pdl.type) -> !pdl.value
    %45 = "pdl.operand"(%43) : (!pdl.type) -> !pdl.value
    %46 = "pdl.attribute"() <{value = false}> : () -> !pdl.attribute
    %47 = "pdl.operation"(%44, %45, %46, %46, %42) <{attributeValueNames = ["transpose_a", "transpose_b"], opName = "tf.MatMul", operandSegmentSizes = array<i32: 2, 2, 1>}> : (!pdl.value, !pdl.value, !pdl.attribute, !pdl.attribute, !pdl.type) -> !pdl.operation
    "pdl.rewrite"(%47) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %48 = "pdl.operation"(%44, %45, %42) <{attributeValueNames = [], opName = "kernel.FcFwd", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
      %49 = "pdl.result"(%48) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl.replace"(%47, %49) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.operation, !pdl.value) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
  "pdl.pattern"() <{benefit = 4 : i16}> ({
    %23 = "pdl.type"() : () -> !pdl.type
    %24 = "pdl.type"() : () -> !pdl.type
    %25 = "pdl.type"() : () -> !pdl.type
    %26 = "pdl.type"() : () -> !pdl.type
    %27 = "pdl.operand"(%23) : (!pdl.type) -> !pdl.value
    %28 = "pdl.operand"(%24) : (!pdl.type) -> !pdl.value
    %29 = "pdl.operand"(%25) : (!pdl.type) -> !pdl.value
    %30 = "pdl.attribute"() <{value = true}> : () -> !pdl.attribute
    %31 = "pdl.attribute"() <{value = false}> : () -> !pdl.attribute
    %32 = "pdl.operation"(%27, %28, %30, %31, %25) <{attributeValueNames = ["transpose_a", "transpose_b"], opName = "tf.MatMul", operandSegmentSizes = array<i32: 2, 2, 1>}> : (!pdl.value, !pdl.value, !pdl.attribute, !pdl.attribute, !pdl.type) -> !pdl.operation
    %33 = "pdl.result"(%32) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %34 = "pdl.operation"(%26) <{attributeValueNames = [], opName = "tf.Const", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    %35 = "pdl.result"(%34) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %36 = "pdl.operation"(%33, %35, %25) <{attributeValueNames = [], opName = "tf.Mul", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    %37 = "pdl.result"(%36) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %38 = "pdl.operation"(%29, %37, %25) <{attributeValueNames = [], opName = "tf.Sub", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    "pdl.rewrite"(%38) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %39 = "pdl.operation"(%27, %28, %29, %25) <{attributeValueNames = [], opName = "kernel.FcBwd", operandSegmentSizes = array<i32: 3, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
      %40 = "pdl.result"(%39) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl.replace"(%38, %40) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.operation, !pdl.value) -> ()
      "pdl.erase"(%36) : (!pdl.operation) -> ()
      "pdl.erase"(%34) : (!pdl.operation) -> ()
      "pdl.erase"(%32) : (!pdl.operation) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
  "pdl.pattern"() <{benefit = 6 : i16}> ({
    %0 = "pdl.type"() : () -> !pdl.type
    %1 = "pdl.type"() : () -> !pdl.type
    %2 = "pdl.type"() : () -> !pdl.type
    %3 = "pdl.type"() : () -> !pdl.type
    %4 = "pdl.type"() : () -> !pdl.type
    %5 = "pdl.type"() : () -> !pdl.type
    %6 = "pdl.operand"(%0) : (!pdl.type) -> !pdl.value
    %7 = "pdl.operand"(%1) : (!pdl.type) -> !pdl.value
    %8 = "pdl.operation"(%6, %7, %2, %0) <{attributeValueNames = [], opName = "tf.SparseSoftmaxCrossEntropyWithLogits", operandSegmentSizes = array<i32: 2, 0, 2>}> : (!pdl.value, !pdl.value, !pdl.type, !pdl.type) -> !pdl.operation
    %9 = "pdl.result"(%8) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %10 = "pdl.result"(%8) <{index = 1 : i32}> : (!pdl.operation) -> !pdl.value
    %11 = "pdl.operation"(%4) <{attributeValueNames = [], opName = "tf.Const", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    %12 = "pdl.result"(%11) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %13 = "pdl.operation"(%9, %12, %3) <{attributeValueNames = [], opName = "tf.Mean", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    %14 = "pdl.result"(%13) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %15 = "pdl.operation"(%10, %0) <{attributeValueNames = [], opName = "tf.PreventGradient", operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.value, !pdl.type) -> !pdl.operation
    %16 = "pdl.result"(%15) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %17 = "pdl.operation"(%5) <{attributeValueNames = [], opName = "tf.Const", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    %18 = "pdl.result"(%17) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %19 = "pdl.operation"(%16, %18, %0) <{attributeValueNames = [], opName = "tf.Mul", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    "pdl.rewrite"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %20 = "pdl.operation"(%6, %7, %3, %0) <{attributeValueNames = [], opName = "kernel.SoftmaxCrossEntropy", operandSegmentSizes = array<i32: 2, 0, 2>}> : (!pdl.value, !pdl.value, !pdl.type, !pdl.type) -> !pdl.operation
      %21 = "pdl.result"(%20) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      %22 = "pdl.result"(%20) <{index = 1 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl.replace"(%19, %22) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.operation, !pdl.value) -> ()
      "pdl.erase"(%17) : (!pdl.operation) -> ()
      "pdl.erase"(%15) : (!pdl.operation) -> ()
      "pdl.replace"(%13, %21) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.operation, !pdl.value) -> ()
      "pdl.erase"(%11) : (!pdl.operation) -> ()
      "pdl.erase"(%8) : (!pdl.operation) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify pdl_rule_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "foo"}> ({
  ^bb0(%arg3: index):
    %7 = "arith.addi"(%arg3, %arg3) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      "transform.with_pdl_patterns"(%arg0) ({
      ^bb0(%arg1: !transform.any_op):
        %4 = "pdl.operands"() : () -> !pdl.range<value>
        "pdl.pattern"() <{benefit = 1 : i16, sym_name = "addi"}> ({
          %5 = "pdl.types"() : () -> !pdl.range<type>
          %6 = "pdl.operation"(%4, %5) <{attributeValueNames = [], opName = "arith.addi", operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.range<value>, !pdl.range<type>) -> !pdl.operation
          "pdl.rewrite"(%6) <{name = "transform.dialect", operandSegmentSizes = array<i32: 1, 0>}> ({
          }) : (!pdl.operation) -> ()
        }) : () -> ()
        "transform.sequence"(%arg1) <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 1, 0>}> ({
        ^bb0(%arg2: !transform.any_op):
          %0 = "transform.pdl_match"(%arg2) <{pattern_name = @addi}> : (!transform.any_op) -> !transform.any_op
          %1 = "transform.pdl_match"(%arg2) <{pattern_name = @addi}> : (!transform.any_op) -> !transform.any_op
          %2 = "transform.merge_handles"(%0, %1) <{deduplicate}> : (!transform.any_op, !transform.any_op) -> !transform.any_op
          %3 = "transform.num_associations"(%2) : (!transform.any_op) -> !transform.param<i64>
          "transform.debug.emit_param_as_remark"(%3) : (!transform.param<i64>) -> ()
          "transform.yield"() : () -> ()
        }) : (!transform.any_op) -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
            error: r#"'transform.with_pdl_patterns' op expects only pattern and top-level transform ops in its body"#,
        }
        reject_verify pdl_rule_cover_1 {
            input: r#""builtin.module"() <{sym_name = "variadic_results_at"}> ({
  %2 = "pdl.operand"() : () -> !pdl.value
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "variadic_results_at"}> ({
    %0 = "pdl.type"() : () -> !pdl.type
    %1 = "pdl.types"() : () -> !pdl.range<type>
    %3 = "pdl.operation"(%1, %0) <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 2>}> : (!pdl.range<type>, !pdl.type) -> !pdl.operation
    %4 = "pdl.results"(%3) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.range<value>
    %5 = "pdl.operation"(%4, %2) <{attributeValueNames = [], operandSegmentSizes = array<i32: 2, 0, 0>}> : (!pdl.range<value>, !pdl.value) -> !pdl.operation
    %6 = "pdl.operation"(%2, %4) <{attributeValueNames = [], operandSegmentSizes = array<i32: 2, 0, 0>}> : (!pdl.value, !pdl.range<value>) -> !pdl.operation
    "pdl.rewrite"(%5, %6) <{name = "rewriter", operandSegmentSizes = array<i32: 0, 2>}> ({
    }) : (!pdl.operation, !pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'pdl.operand' op expects parent op 'pdl.pattern'"#,
        }
        reject_verify pdl_rule_cover_2 {
            input: r#""builtin.module"() <{sym_name = "range_op"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %0 = "pdl.operand"() : () -> !pdl.value
    %1 = "pdl.operation"(%0) <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 1, 0, 0>}> : (!pdl.value) -> !pdl.operation
    %2 = "pdl.range"() : () -> !pdl.range<value>
    "pdl.rewrite"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %3 = "pdl.range"(%0, %2) : (!pdl.value, !pdl.range<value>) -> !pdl.range<value>
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'pdl.range' op expects parent op 'pdl.rewrite'"#,
        }
        reject_verify pdl_rule_cover_3 {
            input: r#""builtin.module"() <{sym_name = "patterns"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %41 = "pdl.type"() : () -> !pdl.type
    %42 = "pdl.type"() : () -> !pdl.type
    %43 = "pdl.type"() : () -> !pdl.type
    %44 = "pdl.operand"(%41) : (!pdl.type) -> !pdl.value
    %45 = "pdl.operand"(%43) : (!pdl.type) -> !pdl.value
    %46 = "pdl.attribute"() <{value = false}> : () -> !pdl.attribute
    %47 = "pdl.operation"(%44, %45, %46, %46, %42) <{attributeValueNames = ["transpose_a", "transpose_b"], opName = "tf.MatMul", operandSegmentSizes = array<i32: 2, 2, 1>}> : (!pdl.value, !pdl.value, !pdl.attribute, !pdl.attribute, !pdl.type) -> !pdl.operation
    "pdl.rewrite"(%47) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %48 = "pdl.operation"(%44, %45, %42) <{attributeValueNames = [], opName = "kernel.FcFwd", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
      %49 = "pdl.result"(%48) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl.replace"(%47, %49) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.operation, !pdl.value) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
  "pdl.pattern"() <{benefit = 4 : i16}> ({
    %23 = "pdl.type"() : () -> !pdl.type
    %24 = "pdl.type"() : () -> !pdl.type
    %25 = "pdl.type"() : () -> !pdl.type
    %26 = "pdl.type"() : () -> !pdl.type
    %27 = "pdl.operand"(%23) : (!pdl.type) -> !pdl.value
    %28 = "pdl.operand"(%24) : (!pdl.type) -> !pdl.value
    %29 = "pdl.operand"(%25) : (!pdl.type) -> !pdl.value
    %30 = "pdl.attribute"() <{value = true}> : () -> !pdl.attribute
    %31 = "pdl.attribute"() <{value = false}> : () -> !pdl.attribute
    %32 = "pdl.operation"(%27, %28, %30, %31, %25) <{attributeValueNames = ["transpose_a", "transpose_b"], opName = "tf.MatMul", operandSegmentSizes = array<i32: 2, 2, 1>}> : (!pdl.value, !pdl.value, !pdl.attribute, !pdl.attribute, !pdl.type) -> !pdl.operation
    %33 = "pdl.result"(%32) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %34 = "pdl.operation"(%26) <{attributeValueNames = [], opName = "tf.Const", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    %35 = "pdl.result"(%34) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %36 = "pdl.operation"(%33, %35, %25) <{attributeValueNames = [], opName = "tf.Mul", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    %37 = "pdl.result"(%36) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %38 = "pdl.operation"(%29, %37, %25) <{attributeValueNames = [], opName = "tf.Sub", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    "pdl.erase"(%36) : (!pdl.operation) -> ()
    "pdl.rewrite"(%38) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %39 = "pdl.operation"(%27, %28, %29, %25) <{attributeValueNames = [], opName = "kernel.FcBwd", operandSegmentSizes = array<i32: 3, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
      %40 = "pdl.result"(%39) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl.replace"(%38, %40) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.operation, !pdl.value) -> ()
      "pdl.erase"(%34) : (!pdl.operation) -> ()
      "pdl.erase"(%32) : (!pdl.operation) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
  "pdl.pattern"() <{benefit = 6 : i16}> ({
    %0 = "pdl.type"() : () -> !pdl.type
    %1 = "pdl.type"() : () -> !pdl.type
    %2 = "pdl.type"() : () -> !pdl.type
    %3 = "pdl.type"() : () -> !pdl.type
    %4 = "pdl.type"() : () -> !pdl.type
    %5 = "pdl.type"() : () -> !pdl.type
    %6 = "pdl.operand"(%0) : (!pdl.type) -> !pdl.value
    %7 = "pdl.operand"(%1) : (!pdl.type) -> !pdl.value
    %8 = "pdl.operation"(%6, %7, %2, %0) <{attributeValueNames = [], opName = "tf.SparseSoftmaxCrossEntropyWithLogits", operandSegmentSizes = array<i32: 2, 0, 2>}> : (!pdl.value, !pdl.value, !pdl.type, !pdl.type) -> !pdl.operation
    %9 = "pdl.result"(%8) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %10 = "pdl.result"(%8) <{index = 1 : i32}> : (!pdl.operation) -> !pdl.value
    %11 = "pdl.operation"(%4) <{attributeValueNames = [], opName = "tf.Const", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    %12 = "pdl.result"(%11) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %13 = "pdl.operation"(%9, %12, %3) <{attributeValueNames = [], opName = "tf.Mean", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    %14 = "pdl.result"(%13) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %15 = "pdl.operation"(%10, %0) <{attributeValueNames = [], opName = "tf.PreventGradient", operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.value, !pdl.type) -> !pdl.operation
    %16 = "pdl.result"(%15) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %17 = "pdl.operation"(%5) <{attributeValueNames = [], opName = "tf.Const", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    %18 = "pdl.result"(%17) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %19 = "pdl.operation"(%16, %18, %0) <{attributeValueNames = [], opName = "tf.Mul", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    "pdl.rewrite"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %20 = "pdl.operation"(%6, %7, %3, %0) <{attributeValueNames = [], opName = "kernel.SoftmaxCrossEntropy", operandSegmentSizes = array<i32: 2, 0, 2>}> : (!pdl.value, !pdl.value, !pdl.type, !pdl.type) -> !pdl.operation
      %21 = "pdl.result"(%20) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      %22 = "pdl.result"(%20) <{index = 1 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl.replace"(%19, %22) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.operation, !pdl.value) -> ()
      "pdl.erase"(%17) : (!pdl.operation) -> ()
      "pdl.erase"(%15) : (!pdl.operation) -> ()
      "pdl.replace"(%13, %21) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.operation, !pdl.value) -> ()
      "pdl.erase"(%11) : (!pdl.operation) -> ()
      "pdl.erase"(%8) : (!pdl.operation) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'pdl.erase' op expects parent op 'pdl.rewrite'"#,
        }
        reject_verify pdl_rule_cover_4 {
            input: r#""builtin.module"() ({
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %0 = "pdl.attribute"() <{value = 10 : i64}> : () -> !pdl.attribute
    %1 = "pdl.apply_native_constraint"(%0) <{isNegated = false, name = "return_type_constr"}> : (!pdl.attribute) -> !pdl.type
    %2 = "pdl.operation"(%1) <{attributeValueNames = [], operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    "pdl.rewrite"(%2) <{name = "rewriter", operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        accept pdl_dialect_cover_7 {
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
    }
}
