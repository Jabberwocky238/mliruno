#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.target`: target construct
///
/// The target construct includes a region of code which is to be executed
/// on a device.
///
/// The optional `if_expr` parameter specifies a boolean result of a conditional
/// check. If this value is 1 or is not provided then the target region runs on
/// a device, if it is 0 then the target region is executed on the host device.
///
/// The `private_maps` attribute connects `private` operands to their corresponding
/// `map` operands. For `private` operands that require a map, the value of the
/// corresponding element in the attribute is the index of the `map` operand
/// (relative to other `map` operands not the whole operands of the operation). For
/// `private` opernads that do not require a map, this value is -1 (which is omitted
/// from the assembly foramt printing).
///
/// The `kernel_type` required attribute reflects how the target region must be
/// executed, according to the OpenMP construct that it represents. Most
/// commonly, `spmd` is used to represent `target teams distribute parallel
/// do/for` or semantically equivalent constructs and `generic` is used for
/// everything else. `spmd_no_loop` is an optimization of `spmd` mode use for
/// the same kinds of constructs, and `bare` is used to implement the
/// `ompx_bare` extension to `target teams` constructs.
///
/// The `allocator_vars` and `allocate_vars` parameters are a variadic list of
/// values that specify the memory allocator to be used to obtain storage for
/// private values.
///
/// The `depend_kinds` and `depend_vars` arguments are variadic lists of values
/// that specify the dependencies of this particular task in relation to other
/// tasks.
///
/// The `depend_iterated_kinds` and `depend_iterated` arguments are variadic
/// lists of iterator-produced handles (from `omp.iterator`) that specify
/// dependencies expanded at runtime via an iterator modifier.
///
/// The optional `device` parameter specifies the device number for the target
/// region.
///
/// The `dyn_groupprivate_access_group` attribute specifies the access group
/// modifier for the dynamically allocated group-private memory. The
/// `dyn_groupprivate_fallback` attribute specifies the fallback behavior when
/// allocation fails. The `dyn_groupprivate_size` operand specifies the size in
/// bytes to allocate.
///
/// The optional `has_device_addr_vars` indicates that list items already have
/// device addresses, so they may be directly accessed from the target device.
/// This includes array sections.
///
/// The optional `host_eval_vars` holds values defined outside of the region of
/// the `IsolatedFromAbove` operation for which a corresponding entry block
/// argument is defined. The only legal uses for these captured values are the
/// following:
///   - `num_teams` or `thread_limit` clause of an immediately nested
///   `omp.teams` operation.
///   - If the operation is the top-level `omp.target` of a target SPMD kernel:
///     - `num_threads` clause of the nested `omp.parallel` operation.
///     - Bounds and steps of the nested `omp.loop_nest` operation.
///
/// The optional `is_device_ptr_vars` indicates list items are device pointers.
///
/// The optional `map_vars` maps data from the current task's data environment
/// to the device data environment.
///
/// The optional `map_iterated` holds iterator-produced handles (from
/// `omp.iterator`) whose bodies create `omp.map.info` ops, specifying
/// map entries expanded at runtime via an iterator modifier.
///
/// The optional `nowait` attribute, when present, eliminates the implicit
/// barrier at the end of the construct, so the parent operation can make
/// progress even if the child operation has not completed yet.
///
/// The `thread_limit` clause specifies the limit on the number of threads.
///
/// Multi-dimensional format (dims modifier):
/// - Multiple values can be specified for multi-dimensional thread limits.
/// - The number of dimensions is derived from the number of values.
/// - Values can have different integer types.
/// - Format: `thread_limit(%v1, %v2, ... : type1, type2, ...)`
/// - Example: `thread_limit(%n, %m : i32, i64)`
///
/// Single value format:
/// - A single value specifies the thread limit.
/// - Format: `thread_limit(%value : type)`
/// - Example: `thread_limit(%n : i32)`
///
/// Generic form only (directive `custom<DynGroupprivateClause>`).
#[mlir::op("omp.target", traits(AttrSizedOperandSegments, IsIsolatedFromAbove), ods("dyn_groupprivate_access_group" = C::DialectCases("omp.access_group_modifier", Pick::OneOf(&["cgroup"])), "dyn_groupprivate_fallback" = C::DialectCases("omp.fallback_modifier", Pick::OneOf(&["abort", "null", "default_mem"])), "in_reduction_byref" = C::DenseArray { elem: Elem::Int(1), order: None, min: None }, "nowait" = C::Unit, "private_needs_barrier" = C::Unit, "private_maps" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "kernel_type" = C::DialectCases("omp.kernel_type", Pick::OneOf(&["bare", "generic", "spmd", "spmd_no_loop"]))))]
pub struct TargetOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(depend_vars_ty)]
    pub depend_vars: Vec<ValueId>,
    #[slot(depend_iterated_ty)]
    pub depend_iterated: Vec<ValueId>,
    #[slot(device_ty)]
    pub device: Vec<ValueId>,
    #[slot(dyn_groupprivate_size_ty)]
    pub dyn_groupprivate_size: Vec<ValueId>,
    #[slot(has_device_addr_vars_ty)]
    pub has_device_addr_vars: Vec<ValueId>,
    #[slot(host_eval_vars_ty)]
    pub host_eval_vars: Vec<ValueId>,
    #[slot(if_expr_ty)]
    pub if_expr: Vec<ValueId>,
    #[slot(in_reduction_vars_ty)]
    pub in_reduction_vars: Vec<ValueId>,
    #[slot(is_device_ptr_vars_ty)]
    pub is_device_ptr_vars: Vec<ValueId>,
    #[slot(map_vars_ty)]
    pub map_vars: Vec<ValueId>,
    #[slot(map_iterated_ty)]
    pub map_iterated: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    #[slot(thread_limit_vars_ty)]
    pub thread_limit_vars: Vec<ValueId>,
    pub depend_kinds: Option<Attribute<'a>>,
    pub depend_iterated_kinds: Option<Attribute<'a>>,
    #[attr(dialect = "omp<access_group_modifier")]
    pub dyn_groupprivate_access_group: Option<Attribute<'a>>,
    #[attr(dialect = "omp<fallback_modifier")]
    pub dyn_groupprivate_fallback: Option<Attribute<'a>>,
    #[attr(dense = "i1")]
    pub in_reduction_byref: Option<Attribute<'a>>,
    pub in_reduction_syms: Option<Attribute<'a>>,
    pub nowait: bool,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    #[attr(dense = "i64")]
    pub private_maps: Option<Attribute<'a>>,
    #[attr(dialect = "omp<kernel_type")]
    pub kernel_type: Attribute<'a>,
    pub region: RegionId,
    pub allocate_vars_ty: Vec<Type<'a>>,
    pub allocator_vars_ty: Vec<Type<'a>>,
    pub depend_vars_ty: Vec<Type<'a>>,
    pub depend_iterated_ty: Vec<Type<'a>>,
    pub device_ty: Vec<Type<'a>>,
    pub dyn_groupprivate_size_ty: Vec<Type<'a>>,
    pub has_device_addr_vars_ty: Vec<Type<'a>>,
    pub host_eval_vars_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_expr_ty: Type<'a>,
    pub in_reduction_vars_ty: Vec<Type<'a>>,
    pub is_device_ptr_vars_ty: Vec<Type<'a>>,
    pub map_vars_ty: Vec<Type<'a>>,
    pub map_iterated_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
    pub thread_limit_vars_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept target_accept_0 {
            input: r#"module attributes {llvm.target_triple = "x86_64-unknown-linux-gnu", omp.is_target_device = true} {
  llvm.func @omp_target_region_host_device() {
    omp.target kernel_type(generic) {
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {llvm.target_triple = "x86_64-unknown-linux-gnu", omp.is_target_device = true} {
  llvm.func @omp_target_region_host_device() {
    omp.target kernel_type(generic) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_target_region_host_device", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.target"() <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {llvm.target_triple = "x86_64-unknown-linux-gnu", omp.is_target_device = true} : () -> ()

"#,
        }
        accept target_accept_1 {
            input: r#"module attributes {omp.is_target_device = false} {
  llvm.func @omp_target_region() attributes {
    target_cpu = "x86-64",
    target_features = #llvm.target_features<["+mmx", "+sse"]>
  } {
    omp.target kernel_type(generic) {
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {omp.is_target_device = false} {
  llvm.func @omp_target_region() attributes {target_cpu = "x86-64", target_features = #llvm.target_features<["+mmx", "+sse"]>} {
    omp.target kernel_type(generic) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_target_region", target_cpu = "x86-64", target_features = #llvm.target_features<["+mmx", "+sse"]>, unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.target"() <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.is_target_device = false} : () -> ()

"#,
        }
        accept target_accept_2 {
            input: r#"module attributes {omp.is_target_device = true,  omp.is_gpu = true, omp.target_triples = ["spirv64-intel"], llvm.target_triple = "spirv64-intel"} {
  llvm.func @target_if_variable(%x : i1) {
    omp.target kernel_type(generic) if(%x) {
      omp.terminator
    }
    llvm.return
  }
 }
"#,
            custom: r#"module attributes {llvm.target_triple = "spirv64-intel", omp.is_gpu = true, omp.is_target_device = true, omp.target_triples = ["spirv64-intel"]} {
  llvm.func @target_if_variable(%arg0: i1) {
    omp.target kernel_type(generic) if(%arg0) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "target_if_variable", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1):
    "omp.target"(%arg0) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {llvm.target_triple = "spirv64-intel", omp.is_gpu = true, omp.is_target_device = true, omp.target_triples = ["spirv64-intel"]} : () -> ()

"#,
        }
    }
}
