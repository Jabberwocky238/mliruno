#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.replace`: Mark an input operation as `replaced`
///
/// `pdl.replace` operations are used within `pdl.rewrite` regions to specify
/// that an input operation should be marked as replaced. The semantics of this
/// operation correspond with the `replaceOp` method on a `PatternRewriter`. The
/// set of replacement values can be either:
/// * a single `Operation` (`replOperation` should be populated)
///   - The operation will be replaced with the results of this operation.
/// * a set of `Value`s (`replValues` should be populated)
///   - The operation will be replaced with these values.
///
/// Example:
///
/// ```mlir
/// // Replace root node with 2 values:
/// pdl.replace %root with (%val0, %val1 : !pdl.value, !pdl.value)
///
/// // Replace root node with a range of values:
/// pdl.replace %root with (%vals : !pdl.range<value>)
///
/// // Replace root with another operation:
/// pdl.replace %root with %otherOp
/// ```
#[mlir::op(
    "pdl.replace",
    format = "$opValue `with` (`(` $replValues^ `:` type($replValues) `)`)? ($replOperation^)? attr-dict",
    traits(
        AttrSizedOperandSegments,
        HasParent = [RewriteOp]
    ),
    types(
        "opValue" = Tp::Dialect("pdl.operation"),
        "replOperation" = Tp::Dialect("pdl.operation"),
        "replValues" = Tp::Or(&[
            Tp::Dialect("pdl.value"),
            Tp::Dialect("pdl.range")
        ])
    )
)]
pub struct ReplaceOp<'a> {
    #[slot(op_value_ty, name = "opValue")]
    pub op_value: ValueId,
    #[slot(repl_operation_ty, name = "replOperation")]
    pub repl_operation: Vec<ValueId>,
    #[slot(repl_values_ty, name = "replValues")]
    pub repl_values: Vec<ValueId>,
    #[dtype(is = "!pdl.operation")]
    pub op_value_ty: Type<'a>,
    #[dtype(is = "!pdl.operation")]
    pub repl_operation_ty: Type<'a>,
    pub repl_values_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept replace_upstream {
            input: r#"module @patterns {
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
    }
  }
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
      pdl.erase %op0  // tf.MatMul
    }
  }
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
      pdl.replace %op2 with (%val6_0 : !pdl.value)  // tf.Mean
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
    %14 = operation "tf.PreventGradient"(%10 : !pdl.value)  -> (%0 : !pdl.type)
    %15 = result 0 of %14
    %16 = operation "tf.Const"  -> (%5 : !pdl.type)
    %17 = result 0 of %16
    %18 = operation "tf.Mul"(%15, %17 : !pdl.value, !pdl.value)  -> (%0 : !pdl.type)
    rewrite {
      %19 = operation "kernel.SoftmaxCrossEntropy"(%6, %7 : !pdl.value, !pdl.value)  -> (%3, %0 : !pdl.type, !pdl.type)
      %20 = result 0 of %19
      %21 = result 1 of %19
      replace %18 with(%21 : !pdl.value)
      replace %13 with(%20 : !pdl.value)
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "patterns"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %38 = "pdl.type"() : () -> !pdl.type
    %39 = "pdl.type"() : () -> !pdl.type
    %40 = "pdl.type"() : () -> !pdl.type
    %41 = "pdl.operand"(%38) : (!pdl.type) -> !pdl.value
    %42 = "pdl.operand"(%40) : (!pdl.type) -> !pdl.value
    %43 = "pdl.attribute"() <{value = false}> : () -> !pdl.attribute
    %44 = "pdl.operation"(%41, %42, %43, %43, %39) <{attributeValueNames = ["transpose_a", "transpose_b"], opName = "tf.MatMul", operandSegmentSizes = array<i32: 2, 2, 1>}> : (!pdl.value, !pdl.value, !pdl.attribute, !pdl.attribute, !pdl.type) -> !pdl.operation
    "pdl.rewrite"(%44) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %45 = "pdl.operation"(%41, %42, %39) <{attributeValueNames = [], opName = "kernel.FcFwd", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    }) : (!pdl.operation) -> ()
  }) : () -> ()
  "pdl.pattern"() <{benefit = 4 : i16}> ({
    %22 = "pdl.type"() : () -> !pdl.type
    %23 = "pdl.type"() : () -> !pdl.type
    %24 = "pdl.type"() : () -> !pdl.type
    %25 = "pdl.type"() : () -> !pdl.type
    %26 = "pdl.operand"(%22) : (!pdl.type) -> !pdl.value
    %27 = "pdl.operand"(%23) : (!pdl.type) -> !pdl.value
    %28 = "pdl.operand"(%24) : (!pdl.type) -> !pdl.value
    %29 = "pdl.attribute"() <{value = true}> : () -> !pdl.attribute
    %30 = "pdl.attribute"() <{value = false}> : () -> !pdl.attribute
    %31 = "pdl.operation"(%26, %27, %29, %30, %24) <{attributeValueNames = ["transpose_a", "transpose_b"], opName = "tf.MatMul", operandSegmentSizes = array<i32: 2, 2, 1>}> : (!pdl.value, !pdl.value, !pdl.attribute, !pdl.attribute, !pdl.type) -> !pdl.operation
    %32 = "pdl.result"(%31) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %33 = "pdl.operation"(%25) <{attributeValueNames = [], opName = "tf.Const", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    %34 = "pdl.result"(%33) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %35 = "pdl.operation"(%32, %34, %24) <{attributeValueNames = [], opName = "tf.Mul", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    %36 = "pdl.result"(%35) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %37 = "pdl.operation"(%28, %36, %24) <{attributeValueNames = [], opName = "tf.Sub", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    "pdl.rewrite"(%37) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "pdl.erase"(%31) : (!pdl.operation) -> ()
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
    %14 = "pdl.operation"(%10, %0) <{attributeValueNames = [], opName = "tf.PreventGradient", operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.value, !pdl.type) -> !pdl.operation
    %15 = "pdl.result"(%14) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %16 = "pdl.operation"(%5) <{attributeValueNames = [], opName = "tf.Const", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    %17 = "pdl.result"(%16) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %18 = "pdl.operation"(%15, %17, %0) <{attributeValueNames = [], opName = "tf.Mul", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    "pdl.rewrite"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %19 = "pdl.operation"(%6, %7, %3, %0) <{attributeValueNames = [], opName = "kernel.SoftmaxCrossEntropy", operandSegmentSizes = array<i32: 2, 0, 2>}> : (!pdl.value, !pdl.value, !pdl.type, !pdl.type) -> !pdl.operation
      %20 = "pdl.result"(%19) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      %21 = "pdl.result"(%19) <{index = 1 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl.replace"(%18, %21) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.operation, !pdl.value) -> ()
      "pdl.replace"(%13, %20) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.operation, !pdl.value) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept replace_cover_0 {
            input: r#""builtin.module"() <{sym_name = "patterns"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %38 = "pdl.type"() : () -> !pdl.type
    %39 = "pdl.type"() : () -> !pdl.type
    %40 = "pdl.type"() : () -> !pdl.type
    %41 = "pdl.operand"(%38) : (!pdl.type) -> !pdl.value
    %42 = "pdl.operand"(%40) : (!pdl.type) -> !pdl.value
    %43 = "pdl.attribute"() <{value = false}> : () -> !pdl.attribute
    %44 = "pdl.operation"(%41, %42, %43, %43, %39) <{attributeValueNames = ["transpose_a", "transpose_b"], opName = "tf.MatMul", operandSegmentSizes = array<i32: 2, 2, 1>}> : (!pdl.value, !pdl.value, !pdl.attribute, !pdl.attribute, !pdl.type) -> !pdl.operation
    "pdl.rewrite"(%44) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %45 = "pdl.operation"(%41, %42, %39) <{attributeValueNames = [], opName = "kernel.FcFwd", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    }) : (!pdl.operation) -> ()
  }) : () -> ()
  "pdl.pattern"() <{benefit = 4 : i16}> ({
    %22 = "pdl.type"() : () -> !pdl.type
    %23 = "pdl.type"() : () -> !pdl.type
    %24 = "pdl.type"() : () -> !pdl.type
    %25 = "pdl.type"() : () -> !pdl.type
    %26 = "pdl.operand"(%22) : (!pdl.type) -> !pdl.value
    %27 = "pdl.operand"(%23) : (!pdl.type) -> !pdl.value
    %28 = "pdl.operand"(%24) : (!pdl.type) -> !pdl.value
    %29 = "pdl.attribute"() <{value = true}> : () -> !pdl.attribute
    %30 = "pdl.attribute"() <{value = false}> : () -> !pdl.attribute
    %31 = "pdl.operation"(%26, %27, %29, %30, %24) <{attributeValueNames = ["transpose_a", "transpose_b"], opName = "tf.MatMul", operandSegmentSizes = array<i32: 2, 2, 1>}> : (!pdl.value, !pdl.value, !pdl.attribute, !pdl.attribute, !pdl.type) -> !pdl.operation
    %32 = "pdl.result"(%31) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %33 = "pdl.operation"(%25) <{attributeValueNames = [], opName = "tf.Const", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    %34 = "pdl.result"(%33) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %35 = "pdl.operation"(%32, %34, %24) <{attributeValueNames = [], opName = "tf.Mul", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    %36 = "pdl.result"(%35) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %37 = "pdl.operation"(%28, %36, %24) <{attributeValueNames = [], opName = "tf.Sub", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    "pdl.rewrite"(%37) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "pdl.erase"(%31) : (!pdl.operation) -> ()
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
    %14 = "pdl.operation"(%10, %0) <{attributeValueNames = [], opName = "tf.PreventGradient", operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.value, !pdl.type) -> !pdl.operation
    %15 = "pdl.result"(%14) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %16 = "pdl.operation"(%5) <{attributeValueNames = [], opName = "tf.Const", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    %17 = "pdl.result"(%16) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %18 = "pdl.operation"(%15, %17, %0) <{attributeValueNames = [], opName = "tf.Mul", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    "pdl.rewrite"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %19 = "pdl.operation"(%6, %7, %3, %0) <{attributeValueNames = [], opName = "kernel.SoftmaxCrossEntropy", operandSegmentSizes = array<i32: 2, 0, 2>}> : (!pdl.value, !pdl.value, !pdl.type, !pdl.type) -> !pdl.operation
      %20 = "pdl.result"(%19) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      %21 = "pdl.result"(%19) <{index = 1 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl.replace"(%18) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!pdl.operation) -> ()
      "pdl.replace"(%13, %20) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.operation, !pdl.value) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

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
    %14 = operation "tf.PreventGradient"(%10 : !pdl.value)  -> (%0 : !pdl.type)
    %15 = result 0 of %14
    %16 = operation "tf.Const"  -> (%5 : !pdl.type)
    %17 = result 0 of %16
    %18 = operation "tf.Mul"(%15, %17 : !pdl.value, !pdl.value)  -> (%0 : !pdl.type)
    rewrite {
      %19 = operation "kernel.SoftmaxCrossEntropy"(%6, %7 : !pdl.value, !pdl.value)  -> (%3, %0 : !pdl.type, !pdl.type)
      %20 = result 0 of %19
      %21 = result 1 of %19
      replace %18 with
      replace %13 with(%20 : !pdl.value)
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "patterns"}> ({
  "pdl.pattern"() <{benefit = 1 : i16}> ({
    %38 = "pdl.type"() : () -> !pdl.type
    %39 = "pdl.type"() : () -> !pdl.type
    %40 = "pdl.type"() : () -> !pdl.type
    %41 = "pdl.operand"(%38) : (!pdl.type) -> !pdl.value
    %42 = "pdl.operand"(%40) : (!pdl.type) -> !pdl.value
    %43 = "pdl.attribute"() <{value = false}> : () -> !pdl.attribute
    %44 = "pdl.operation"(%41, %42, %43, %43, %39) <{attributeValueNames = ["transpose_a", "transpose_b"], opName = "tf.MatMul", operandSegmentSizes = array<i32: 2, 2, 1>}> : (!pdl.value, !pdl.value, !pdl.attribute, !pdl.attribute, !pdl.type) -> !pdl.operation
    "pdl.rewrite"(%44) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      %45 = "pdl.operation"(%41, %42, %39) <{attributeValueNames = [], opName = "kernel.FcFwd", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    }) : (!pdl.operation) -> ()
  }) : () -> ()
  "pdl.pattern"() <{benefit = 4 : i16}> ({
    %22 = "pdl.type"() : () -> !pdl.type
    %23 = "pdl.type"() : () -> !pdl.type
    %24 = "pdl.type"() : () -> !pdl.type
    %25 = "pdl.type"() : () -> !pdl.type
    %26 = "pdl.operand"(%22) : (!pdl.type) -> !pdl.value
    %27 = "pdl.operand"(%23) : (!pdl.type) -> !pdl.value
    %28 = "pdl.operand"(%24) : (!pdl.type) -> !pdl.value
    %29 = "pdl.attribute"() <{value = true}> : () -> !pdl.attribute
    %30 = "pdl.attribute"() <{value = false}> : () -> !pdl.attribute
    %31 = "pdl.operation"(%26, %27, %29, %30, %24) <{attributeValueNames = ["transpose_a", "transpose_b"], opName = "tf.MatMul", operandSegmentSizes = array<i32: 2, 2, 1>}> : (!pdl.value, !pdl.value, !pdl.attribute, !pdl.attribute, !pdl.type) -> !pdl.operation
    %32 = "pdl.result"(%31) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %33 = "pdl.operation"(%25) <{attributeValueNames = [], opName = "tf.Const", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    %34 = "pdl.result"(%33) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %35 = "pdl.operation"(%32, %34, %24) <{attributeValueNames = [], opName = "tf.Mul", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    %36 = "pdl.result"(%35) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %37 = "pdl.operation"(%28, %36, %24) <{attributeValueNames = [], opName = "tf.Sub", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    "pdl.rewrite"(%37) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "pdl.erase"(%31) : (!pdl.operation) -> ()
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
    %14 = "pdl.operation"(%10, %0) <{attributeValueNames = [], opName = "tf.PreventGradient", operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.value, !pdl.type) -> !pdl.operation
    %15 = "pdl.result"(%14) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %16 = "pdl.operation"(%5) <{attributeValueNames = [], opName = "tf.Const", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
    %17 = "pdl.result"(%16) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %18 = "pdl.operation"(%15, %17, %0) <{attributeValueNames = [], opName = "tf.Mul", operandSegmentSizes = array<i32: 2, 0, 1>}> : (!pdl.value, !pdl.value, !pdl.type) -> !pdl.operation
    "pdl.rewrite"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %19 = "pdl.operation"(%6, %7, %3, %0) <{attributeValueNames = [], opName = "kernel.SoftmaxCrossEntropy", operandSegmentSizes = array<i32: 2, 0, 2>}> : (!pdl.value, !pdl.value, !pdl.type, !pdl.type) -> !pdl.operation
      %20 = "pdl.result"(%19) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      %21 = "pdl.result"(%19) <{index = 1 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl.replace"(%18) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!pdl.operation) -> ()
      "pdl.replace"(%13, %20) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.operation, !pdl.value) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept replace_variant_hand_cover_0 {
            input: r#"pdl.pattern @p : benefit(1) {
  %root = pdl.operation "foo.op"
  %v = pdl.result 0 of %root
  %a = pdl.operation "foo.a"(%v : !pdl.value)
  pdl.rewrite %root {
    pdl.replace %root with %a
  }
}
"#,
            custom: r#"module {
  pdl.pattern @p : benefit(1) {
    %0 = operation "foo.op" 
    %1 = result 0 of %0
    %2 = operation "foo.a"(%1 : !pdl.value) 
    rewrite %0 {
      replace %0 with %2
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl.pattern"() <{benefit = 1 : i16, sym_name = "p"}> ({
    %0 = "pdl.operation"() <{attributeValueNames = [], opName = "foo.op", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    %1 = "pdl.result"(%0) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    %2 = "pdl.operation"(%1) <{attributeValueNames = [], opName = "foo.a", operandSegmentSizes = array<i32: 1, 0, 0>}> : (!pdl.value) -> !pdl.operation
    "pdl.rewrite"(%0) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "pdl.replace"(%0, %2) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!pdl.operation, !pdl.operation) -> ()
    }) : (!pdl.operation) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
