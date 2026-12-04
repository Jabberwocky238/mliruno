#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.fuse_sibling`: Fuse a loop into another loop, assuming the fusion is legal.
///
/// Fuses the `target` loop into the `source` loop assuming they are
/// independent of each other. In the fused loop, the arguments, body and
/// results of `target` are placed _before_ those of `source`.
///
/// For fusion of two `scf.for` loops, the bounds and step size must match. For
/// fusion of two `scf.forall` loops, the bounds and the mapping must match.
/// Otherwise a silencable failure is produced.
///
/// The `target` and `source` handles must refer to exactly one operation,
/// otherwise a definite failure is produced. It is the responsibility of the
/// user to ensure that the `target` and `source` loops are independent of each
/// other -- this op will only perform rudimentary legality checks.
///
/// #### Return modes
///
/// This operation consumes the `target` and `source` handles and produces the
/// `fused_loop` handle, which points to the fused loop.
#[mlir::op(
    "transform.loop.fuse_sibling",
    format = "$target `into` $source attr-dict `:` functional-type($target $source, $fused_loop)",
    results(fused_loop)
)]
pub struct LoopFuseSiblingOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(source_ty)]
    pub source: ValueId,
    pub target_ty: Type<'a>,
    pub source_ty: Type<'a>,
    pub fused_loop: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept loop_fuse_sibling_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.for"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %for:2 = transform.split_handle %0 :  (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %fused = transform.loop.fuse_sibling %for#0 into %for#1 : (!transform.any_op,!transform.any_op) ->  !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["scf.for"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1:2 = transform.split_handle %0 : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %2 = transform.loop.fuse_sibling %1#0 into %1#1 : (!transform.any_op, !transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["scf.for"]}> : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.split_handle"(%0) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %2 = "transform.loop.fuse_sibling"(%1#0, %1#1) : (!transform.any_op, !transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
