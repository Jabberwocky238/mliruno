#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This transform bufferizes the targeted operation and materializes the
/// result in a new allocation. It replaces all original uses of the target
/// result with the newly allocated buffer, wrapped in a
/// `bufferization.to_tensor` op. It returns a handle to the newly allocated
/// buffer. Furthermore, it returns a handle that is mapped to all newly created
/// ops.
///
/// Only bufferizable ops are that bufferize to a memory write or have an
/// aliasing OpOperand (and do not themselves bufferize to an allocation) are
/// supported. They are bufferized using their BufferizableOpInterface
/// implementation. E.g.:
///
/// ```text
/// %0 = tensor.insert %f into %dest[%pos] : tensor<10xf32>
/// ```
///
/// Is bufferized to:
///
/// ```text
/// %alloc = memref.alloc() : memref<10xf32>
/// bufferization.materialize_in_destination %dest in %alloc
/// memref.store %f, %alloc[%pos] : memref<10xf32>
/// %0 = bufferization.to_tensor %alloc restrict writable : memref<10xf32>
/// ```
///
/// Selected ops that bufferize to an allocation (or need special handling) are
/// also supported:
/// - `tensor.pad` is lowered to an allocation, followed by a `linalg.fill` and
///   and a buffer copy (all on memrefs).
/// - `vector.mask` is bufferized together with its region. The allocation is
///   placed in front of the `vector.mask` op.
///
/// An optional memory space attribute can be specified for the materialized
/// buffer allocation.
///
/// If a memory copy is needed, a "bufferization.materialize_in_destination" is
/// used when possible. This is an op with tensor semantics that will bufferize
/// to a memory copy later. Which concrete op will be used for the memory copy
/// is up to the bufferization framework. Alternatively, a custom memcpy op can
/// be specified via `memcpy_op`. Currently supported are "memref.copy" and
/// "linalg.copy". In that case, the source of each memcpy must not have a
/// custom memory space. Furthermore, because the future buffer layout unknown
/// for a given tensor, a fully dynamic layout is assumed for best
/// compatibility. Users should use "bufferization.materialize_in_destination"
/// when possible.
///
/// "memref.alloc" is used for new buffer allocations. The buffer is deallocated
/// at the end of the block if the "emit_dealloc" attribute is present. If this
/// attribute is not present, the allocated memory will be leaked. However,
/// running the `-buffer-deallocation-pipeline` after all bufferization is done
/// will properly insert the corresponding deallocation(s). Custom allocation
/// ops can be specified via `alloc_op`. Currently supported are "memref.alloc"
/// and "memref.alloca". In case of a "memref.alloca", the buffer is not
/// deallocated.
///
/// If `bufferize_destination_only` is set, only the destination operands of the
/// op are bufferized to a new memory allocation, but not the op itself.
///
/// #### Return modes
///
/// This operation consumes the `target` handle and produces the
/// `allocated_buffer` and `new_ops` handles. It always succeeds.
#[mlir::op(
    "transform.structured.bufferize_to_allocation",
    format = "$target attr-dict `:` type($target)",
    results(
        allocated_buffer,
        new_ops
    ),
    types(
        "allocated_buffer" = Tp::Dialect("transform.any_value"),
        "new_ops" = Tp::Dialect("transform.any_op")
    )
)]
pub struct BufferizeToAllocationOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub memory_space: Option<Attribute<'a>>,
    #[attr(default = "\"bufferization.materialize_in_destination\"")]
    pub memcpy_op: Option<Attribute<'a>>,
    #[attr(default = "\"memref.alloc\"")]
    pub alloc_op: Option<Attribute<'a>>,
    pub bufferize_destination_only: bool,
    pub emit_dealloc: bool,
    pub target_ty: Type<'a>,
    #[dtype(is = "!transform.any_value")]
    pub allocated_buffer: Type<'a>,
    #[dtype(is = "!transform.any_op")]
    pub new_ops: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_bufferize_to_allocation_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["vector.mask"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %2, %new = transform.structured.bufferize_to_allocation %0 {memory_space = 4, emit_dealloc} : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["vector.mask"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %allocated_buffer, %new_ops = transform.structured.bufferize_to_allocation %0 {emit_dealloc, memory_space = 4 : i64} : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["vector.mask"]}> : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.structured.bufferize_to_allocation"(%0) <{alloc_op = "memref.alloc", emit_dealloc, memcpy_op = "bufferization.materialize_in_destination", memory_space = 4 : i64}> : (!transform.any_op) -> (!transform.any_value, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept structured_bufferize_to_allocation_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["tensor.insert"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %2, %new = transform.structured.bufferize_to_allocation %0 {memory_space = 4, bufferize_destination_only} : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["tensor.insert"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %allocated_buffer, %new_ops = transform.structured.bufferize_to_allocation %0 {bufferize_destination_only, memory_space = 4 : i64} : !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["tensor.insert"]}> : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.structured.bufferize_to_allocation"(%0) <{alloc_op = "memref.alloc", bufferize_destination_only, memcpy_op = "bufferization.materialize_in_destination", memory_space = 4 : i64}> : (!transform.any_op) -> (!transform.any_value, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept structured_bufferize_to_allocation_cover_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.consumed}) {
    %0 = transform.structured.match ops{["tensor.pad"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %2, %new = transform.structured.bufferize_to_allocation %0 {emit_dealloc} : !transform.any_op
    // Make sure that One-Shot Bufferize can bufferize the rest.
    %4 = transform.bufferization.one_shot_bufferize %arg1 : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %0 = transform.structured.match ops{["tensor.pad"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %allocated_buffer, %new_ops = transform.structured.bufferize_to_allocation %0 {emit_dealloc} : !transform.any_op
    %1 = transform.bufferization.one_shot_bufferize %arg0 : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["tensor.pad"]}> : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.structured.bufferize_to_allocation"(%0) <{alloc_op = "memref.alloc", emit_dealloc, memcpy_op = "bufferization.materialize_in_destination"}> : (!transform.any_op) -> (!transform.any_value, !transform.any_op)
    %2 = "transform.bufferization.one_shot_bufferize"(%arg0) <{allow_return_allocs_from_loops = false, allow_unknown_ops = false, bufferize_function_boundaries = false, check_parallel_regions = true, dump_alias_sets = false, memcpy_op = "memref.copy", print_conflicts = false, test_analysis_only = false}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
