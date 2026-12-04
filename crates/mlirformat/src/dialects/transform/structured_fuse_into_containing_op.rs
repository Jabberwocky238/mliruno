#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.structured.fuse_into_containing_op`: Fuse a producer into a containing operation.
///
/// Fuses the `producer_op` into the `containing_op`.
/// Returns a handle to the fused ops and the `new_containing_op`.
///
/// The producer is typically a slice of a tileable op (i.e., implements
/// TilingInterface). In that case, this transform computes the accessed
/// producer slice inside of the containing op ("tile and fuse") and if required,
/// creates a new containing op with outputs from the fused producer. Otherwise,
/// the entire producer is cloned inside the containing op ("clone and fuse").
///
/// The containing op handle must be associated with exactly one payload op. The
/// producer op handle may be associated with multiple payload ops. This
/// transform fuses producers one-by-one, always picking an unspecified producer
/// that has at least one use inside the containing op among the
/// producers. A producer can be listed multiple times in the handle.
///
/// Note: If a producer has multiple uses inside the containing op, it is
/// currently tiled and/or cloned multiple times into the containing op.
/// TODO: Reuse already fused OpResults instead of tiling/cloning a second time
/// when possible. Fuse producers according to a topological sorting to achieve
/// the largest amount of reuse.
///
/// #### Return modes
///
/// If at least one producer could not be fused, this operation produces a
/// silenceable failure.  This is the case when tiling fails or when no
/// producer op could be found among the remaining producers that has at least
/// one use within the containing op. I.e., "producers" that are not consumed
/// within the containing op are rejected by this operation.
///
/// This operation consumes the producer handle.
/// This operation only reads the containing op handle.
///
/// The optional `inner_tile_alignments` attribute forwards a per-dimension
/// `InnerTileAlignment` hint to the tiling driver for pack/unpack tiling.
/// These are only used to hint alignment or equality between the pack/unpack
/// operations inner tile sizes, and the loop tile sizes. No other operation
/// needs them.
#[mlir::op(
    "transform.structured.fuse_into_containing_op",
    format = "$producer_op `into` $containing_op (`inner_tile_alignments` `=` custom<InnerTileAlignmentArray>($inner_tile_alignments)^)? attr-dict `:` functional-type($producer_op $containing_op, $fused_op $new_containing_op)",
    results(
        fused_op,
        new_containing_op
    )
)]
pub struct FuseIntoContainingOp<'a> {
    #[slot(producer_op_ty)]
    pub producer_op: ValueId,
    #[slot(containing_op_ty)]
    pub containing_op: ValueId,
    #[attr(dense = "i64", default = "{}", optional)]
    pub inner_tile_alignments: Option<Attribute<'a>>,
    pub producer_op_ty: Type<'a>,
    pub containing_op_ty: Type<'a>,
    pub fused_op: Type<'a>,
    pub new_containing_op: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_fuse_into_containing_op_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.softmax"]} in %arg1 : (!transform.any_op) -> !transform.any_op

    // Tile the root.
    %tiled_op, %forall_op = transform.structured.tile_using_forall %0 num_threads [8, 16]
         : (!transform.any_op) -> (!transform.any_op, !transform.any_op)

    // Fuse all producers.
    %1 = transform.structured.match ops{["linalg.generic"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    transform.structured.fuse_into_containing_op %1 into %forall_op
      : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
      transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.softmax"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %tiled_op, %forall_op = transform.structured.tile_using_forall %0 num_threads [8, 16] : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %1 = transform.structured.match ops{["linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %fused_op, %new_containing_op = transform.structured.fuse_into_containing_op %1 into %forall_op : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.softmax"]}> : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.structured.tile_using_forall"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 0>, static_num_threads = array<i64: 8, 16>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %2 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %3:2 = "transform.structured.fuse_into_containing_op"(%2, %1#1) : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
