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
#[mlir::op(
    "omp.target",
    custom,
    verifier,
    traits(
        AttrSizedOperandSegments,
        IsIsolatedFromAbove
    ),
    ods(
        "dyn_groupprivate_access_group" = C::DialectCases(
            "omp.access_group_modifier",
            Pick::OneOf(&["cgroup"])
        ),
        "dyn_groupprivate_fallback" = C::DialectCases(
            "omp.fallback_modifier",
            Pick::OneOf(&[
                "abort",
                "null",
                "default_mem"
            ])
        ),
        "in_reduction_byref" = C::DenseArray {
            elem: Elem::Int(1),
            order: None,
            min: None
        },
        "nowait" = C::Unit,
        "private_needs_barrier" = C::Unit,
        "private_maps" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "kernel_type" = C::DialectCases(
            "omp.kernel_type",
            Pick::OneOf(&[
                "bare",
                "generic",
                "spmd",
                "spmd_no_loop"
            ])
        )
    ),
    types(
        "allocate_vars" = Tp::Not(&Tp::Token),
        "allocator_vars" = Tp::Not(&Tp::Token),
        "depend_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "depend_iterated" = Tp::Dialect("omp.iterated"),
        "device" = Tp::Int(
            None,
            None
        ),
        "dyn_groupprivate_size" = Tp::Int(
            None,
            None
        ),
        "has_device_addr_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "host_eval_vars" = Tp::Not(&Tp::Token),
        "if_expr" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "in_reduction_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "is_device_ptr_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "map_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "map_iterated" = Tp::Dialect("omp.iterated"),
        "private_vars" = Tp::Not(&Tp::Token),
        "thread_limit_vars" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ])
    )
)]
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

impl<'a> crate::VerifyOp<'a> for TargetOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::block_args(ssa, op, &["has_device_addr_vars", "host_eval_vars", "in_reduction_vars", "map_vars", "private_vars"])?;
            Ok(())
        })
    }
}

impl<'a> crate::Parse<'a> for TargetOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let (allocate_vars, allocate_vars_ty) = r.take("allocate_vars");
        let (allocator_vars, allocator_vars_ty) = r.take("allocator_vars");
        let (depend_vars, depend_vars_ty) = r.take("depend_vars");
        let (depend_iterated, depend_iterated_ty) = r.take("depend_iterated");
        let (device, device_ty) = r.take("device");
        let (dyn_groupprivate_size, dyn_groupprivate_size_ty) = r.take("dyn_groupprivate_size");
        let (has_device_addr_vars, has_device_addr_vars_ty) = r.take("has_device_addr_vars");
        let (host_eval_vars, host_eval_vars_ty) = r.take("host_eval_vars");
        let (if_expr, __if_expr_ty) = r.take("if_expr");
        let if_expr_ty = __if_expr_ty.into_iter().next().unwrap_or_default();
        let (in_reduction_vars, in_reduction_vars_ty) = r.take("in_reduction_vars");
        let (is_device_ptr_vars, is_device_ptr_vars_ty) = r.take("is_device_ptr_vars");
        let (map_vars, map_vars_ty) = r.take("map_vars");
        let (map_iterated, map_iterated_ty) = r.take("map_iterated");
        let (private_vars, private_vars_ty) = r.take("private_vars");
        let (thread_limit_vars, thread_limit_vars_ty) = r.take("thread_limit_vars");
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.target` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = TargetOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = TargetOpParts { allocate_vars, allocator_vars, depend_vars, depend_iterated, device, dyn_groupprivate_size, has_device_addr_vars, host_eval_vars, if_expr, in_reduction_vars, is_device_ptr_vars, map_vars, map_iterated, private_vars, thread_limit_vars, region, allocate_vars_ty, allocator_vars_ty, depend_vars_ty, depend_iterated_ty, device_ty, dyn_groupprivate_size_ty, has_device_addr_vars_ty, host_eval_vars_ty, if_expr_ty, in_reduction_vars_ty, is_device_ptr_vars_ty, map_vars_ty, map_iterated_ty, private_vars_ty, thread_limit_vars_ty };
        Ok((op, TargetOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for TargetOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = TargetOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("allocate_vars", &parts.allocate_vars[..]), ("allocator_vars", &parts.allocator_vars[..]), ("depend_vars", &parts.depend_vars[..]), ("depend_iterated", &parts.depend_iterated[..]), ("device", &parts.device[..]), ("dyn_groupprivate_size", &parts.dyn_groupprivate_size[..]), ("has_device_addr_vars", &parts.has_device_addr_vars[..]), ("host_eval_vars", &parts.host_eval_vars[..]), ("if_expr", &parts.if_expr[..]), ("in_reduction_vars", &parts.in_reduction_vars[..]), ("is_device_ptr_vars", &parts.is_device_ptr_vars[..]), ("map_vars", &parts.map_vars[..]), ("map_iterated", &parts.map_iterated[..]), ("private_vars", &parts.private_vars[..]), ("thread_limit_vars", &parts.thread_limit_vars[..])]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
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
        accept target_cover_0 {
            input: r#"func.func @omp_target_depend(%arg0: memref<i32>, %arg1: memref<i32>) {
  omp.target kernel_type(generic) depend(taskdependin -> %arg0 : memref<i32>, taskdependin -> %arg1 : memref<i32>, taskdependinout -> %arg0 : memref<i32>) {
    omp.terminator
  } {operandSegmentSizes = array<i32: 0,0,3,0,0,0,0,0,0,0,0,0,0,0>}
  return
}
"#,
            custom: r#"module {
  func.func @omp_target_depend(%arg0: memref<i32>, %arg1: memref<i32>) {
    omp.target kernel_type(generic) depend(taskdependin -> %arg0 : memref<i32>, taskdependin -> %arg1 : memref<i32>, taskdependinout -> %arg0 : memref<i32>) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>) -> (), sym_name = "omp_target_depend"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    "omp.target"(%arg0, %arg1, %arg0) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependin)>, #omp<clause_task_depend(taskdependin)>, #omp<clause_task_depend(taskdependinout)>], kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (memref<i32>, memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept target_cover_1 {
            input: r#"func.func @omp_target_pretty(%if_cond : i1, %device : si32,  %num_threads : i32) -> () {
    omp.target kernel_type(generic) if(%if_cond) device(%device : si32) {
      omp.terminator
    }

    omp.target kernel_type(generic) if(%if_cond) device(%device : si32) thread_limit(%num_threads : i32) nowait {
      omp.terminator
    }

    return
}
"#,
            custom: r#"module {
  func.func @omp_target_pretty(%arg0: i1, %arg1: si32, %arg2: i32) {
    omp.target kernel_type(generic) device(%arg1 : si32) if(%arg0) {
      omp.terminator
    }
    omp.target kernel_type(generic) device(%arg1 : si32) if(%arg0) nowait thread_limit(%arg2 : i32) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, si32, i32) -> (), sym_name = "omp_target_pretty"}> ({
  ^bb0(%arg0: i1, %arg1: si32, %arg2: i32):
    "omp.target"(%arg1, %arg0) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (si32, i1) -> ()
    "omp.target"(%arg1, %arg0, %arg2) <{kernel_type = #omp<kernel_type(generic)>, nowait, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1>}> ({
      "omp.terminator"() : () -> ()
    }) : (si32, i1, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept target_cover_2 {
            input: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @_QPomp_target_is_device_ptr(%arg0 : !llvm.ptr) {
    %map = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.ptr)
        map_clauses(is_device_ptr) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.target kernel_type(generic) map_entries(%map -> %ptr_arg : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @_QPomp_target_is_device_ptr(%arg0: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.ptr) map_clauses(is_device_ptr) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.target kernel_type(generic) map_entries(%0 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPomp_target_is_device_ptr", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "omp.map.info"(%arg0) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags is_device_ptr>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%0) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.target_triples = ["amdgcn-amd-amdhsa"]} : () -> ()

"#,
        }
        accept target_cover_3 {
            input: r#"module attributes {omp.is_target_device = false, omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @main(%num_teams : i32) {
    %target_threads = llvm.mlir.constant(20) : i32
    %teams_threads = llvm.mlir.constant(10) : i32
    omp.target kernel_type(generic) thread_limit(%target_threads : i32)
               host_eval(%num_teams -> %arg_teams, %teams_threads -> %arg_teams_threads : i32, i32) {
      omp.teams num_teams(to %arg_teams : i32) thread_limit(%arg_teams_threads : i32) {
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {omp.is_target_device = false, omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @main(%arg0: i32) {
    %0 = llvm.mlir.constant(20 : i64) : i32
    %1 = llvm.mlir.constant(10 : i64) : i32
    omp.target kernel_type(generic) thread_limit(%0 : i32) host_eval(%arg0 -> %arg1, %1 -> %arg2 : i32, i32) {
      omp.teams num_teams( to %arg1 : i32) thread_limit(%arg2 : i32) {
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "main", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.mlir.constant"() <{value = 20 : i64}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 10 : i64}> : () -> i32
    "omp.target"(%arg0, %1, %0) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 1>}> ({
    ^bb0(%arg1: i32, %arg2: i32):
      "omp.teams"(%arg1, %arg2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 1>}> ({
        "omp.terminator"() : () -> ()
      }) : (i32, i32) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.is_target_device = false, omp.target_triples = ["amdgcn-amd-amdhsa"]} : () -> ()

"#,
        }
        accept target_cover_4 {
            input: r#"func.func @omp_target_dyn_groupprivate(%dyn_size: i32, %large_size: i64) {
  omp.target kernel_type(generic) dyn_groupprivate(%dyn_size : i32) {
    omp.terminator
  }
  omp.target kernel_type(generic) dyn_groupprivate(cgroup, %large_size : i64) {
    omp.terminator
  }
  omp.target kernel_type(generic) dyn_groupprivate(cgroup, fallback(abort), %dyn_size : i32) {
    omp.terminator
  }
  omp.target kernel_type(generic) dyn_groupprivate(fallback(null), cgroup, %dyn_size : i32) {
    omp.terminator
  }
  omp.target kernel_type(generic) dyn_groupprivate(%large_size : i64) {
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_target_dyn_groupprivate(%arg0: i32, %arg1: i64) {
    omp.target kernel_type(generic) dyn_groupprivate(%arg0 : i32) {
      omp.terminator
    }
    omp.target kernel_type(generic) dyn_groupprivate(cgroup, %arg1 : i64) {
      omp.terminator
    }
    omp.target kernel_type(generic) dyn_groupprivate(cgroup, fallback(abort), %arg0 : i32) {
      omp.terminator
    }
    omp.target kernel_type(generic) dyn_groupprivate(cgroup, fallback(null), %arg0 : i32) {
      omp.terminator
    }
    omp.target kernel_type(generic) dyn_groupprivate(%arg1 : i64) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i64) -> (), sym_name = "omp_target_dyn_groupprivate"}> ({
  ^bb0(%arg0: i32, %arg1: i64):
    "omp.target"(%arg0) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "omp.target"(%arg1) <{dyn_groupprivate_access_group = #omp<access_group_modifier(cgroup)>, kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i64) -> ()
    "omp.target"(%arg0) <{dyn_groupprivate_access_group = #omp<access_group_modifier(cgroup)>, dyn_groupprivate_fallback = #omp<fallback_modifier(abort)>, kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "omp.target"(%arg0) <{dyn_groupprivate_access_group = #omp<access_group_modifier(cgroup)>, dyn_groupprivate_fallback = #omp<fallback_modifier(null)>, kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "omp.target"(%arg1) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept target_cover_5 {
            input: r#"func.func @omp_target_map_iterated(%lb : index, %ub : index, %step : index,
                                   %addr : !llvm.ptr) -> () {
  %map = omp.map.info var_ptr(%addr : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}

  %it = omp.iterator(%iv: index) = (%lb to %ub step %step) {
    %m = omp.map.info var_ptr(%addr : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.yield(%m : !llvm.ptr)
  } -> !omp.iterated<!llvm.ptr>

  omp.target kernel_type(generic) map_iterated(%it : !omp.iterated<!llvm.ptr>) map_entries(%map -> %arg0 : !llvm.ptr) {
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_target_map_iterated(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    %1 = omp.iterator(%arg4: index) = (%arg0 to %arg1 step %arg2) {
      %2 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
      omp.yield(%2 : !llvm.ptr)
    } -> !omp.iterated<!llvm.ptr>
    omp.target kernel_type(generic) map_iterated(%1 : !omp.iterated<!llvm.ptr>) map_entries(%0 -> %arg4 : !llvm.ptr) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, !llvm.ptr) -> (), sym_name = "omp_target_map_iterated"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr):
    %0 = "omp.map.info"(%arg3) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "omp.iterator"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1>}> ({
    ^bb0(%arg5: index):
      %2 = "omp.map.info"(%arg3) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.yield"(%2) : (!llvm.ptr) -> ()
    }) : (index, index, index) -> !omp.iterated<!llvm.ptr>
    "omp.target"(%0, %1) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0>}> ({
    ^bb0(%arg4: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !omp.iterated<!llvm.ptr>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept target_cover_6 {
            input: r#"module attributes { llvm.target_triple = "x86_64-unknown-linux-gnu", omp.target_triples = ["amdgcn-amd-amdhsa"], omp.version = #omp.version<version = 52>} {
  llvm.func @has_device_addr(%arg0: !llvm.ptr) attributes {target_cpu = "x86-64"} {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %41 = omp.map.info var_ptr(%1 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>) map_clauses(always, implicit, to) capture(ByRef) -> !llvm.ptr {name = "x"}
    omp.target kernel_type(generic) has_device_addr(%41 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {llvm.target_triple = "x86_64-unknown-linux-gnu", omp.target_triples = ["amdgcn-amd-amdhsa"], omp.version = #omp.version<version = 52>} {
  llvm.func @has_device_addr(%arg0: !llvm.ptr) attributes {target_cpu = "x86-64"} {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>) map_clauses(always, implicit, to) capture(ByRef) -> !llvm.ptr {name = "x"}
    omp.target kernel_type(generic) has_device_addr(%2 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "has_device_addr", target_cpu = "x86-64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.alloca"(%0) <{alignment = 8 : i64, elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>}> : (i32) -> !llvm.ptr
    %2 = "omp.map.info"(%1) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|always|implicit>, name = "x", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%2) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {llvm.target_triple = "x86_64-unknown-linux-gnu", omp.target_triples = ["amdgcn-amd-amdhsa"], omp.version = #omp.version<version = 52>} : () -> ()

"#,
        }
        accept target_cover_7 {
            input: r#"omp.private {type = private} @simple_var.privatizer : i32
llvm.func @target_map_single_private() attributes {fir.internal_name = "_QPtarget_map_single_private"} {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x i32 {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
  %3 = llvm.alloca %0 x i32 {bindc_name = "a"} : (i64) -> !llvm.ptr
  %4 = llvm.mlir.constant(2 : i32) : i32
  llvm.store %4, %3 : i32, !llvm.ptr
  %5 = omp.map.info var_ptr(%3 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = "a"}
  omp.target kernel_type(generic) map_entries(%5 -> %arg0 : !llvm.ptr) private(@simple_var.privatizer %1 -> %arg1 : !llvm.ptr) {
    %6 = llvm.mlir.constant(10 : i32) : i32
    %7 = llvm.load %arg0 : !llvm.ptr -> i32
    %8 = llvm.add %7, %6 : i32
    llvm.store %8, %arg1 : i32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  omp.private {type = private} @simple_var.privatizer : i32
  llvm.func @target_map_single_private() attributes {fir.internal_name = "_QPtarget_map_single_private"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
    %2 = llvm.alloca %0 x i32 {bindc_name = "a"} : (i64) -> !llvm.ptr
    %3 = llvm.mlir.constant(2 : i32) : i32
    llvm.store %3, %2 : i32, !llvm.ptr
    %4 = omp.map.info var_ptr(%2 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr {name = "a"}
    omp.target kernel_type(generic) map_entries(%4 -> %arg0 : !llvm.ptr) private(@simple_var.privatizer %1 -> %arg1 : !llvm.ptr) {
      %5 = llvm.mlir.constant(10 : i32) : i32
      %6 = llvm.load %arg0 : !llvm.ptr -> i32
      %7 = llvm.add %6, %5 : i32
      llvm.store %7, %arg1 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "simple_var.privatizer", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "target_map_single_private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "simple_var"} : (i64) -> !llvm.ptr
    %2 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "a"} : (i64) -> !llvm.ptr
    %3 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    "llvm.store"(%3, %2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %4 = "omp.map.info"(%2) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, name = "a", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%4, %1) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0>, private_maps = array<i64: -1>, private_syms = [@simple_var.privatizer]}> ({
    ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
      %5 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      %6 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %7 = "llvm.add"(%6, %5) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%7, %arg1) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPtarget_map_single_private"} : () -> ()
}) : () -> ()

"#,
        }
        accept target_cover_8 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_target_region_host_device", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.target"() <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, private_needs_barrier = unit}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {llvm.target_triple = "x86_64-unknown-linux-gnu", omp.is_target_device = true} : () -> ()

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
    "omp.target"() <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, private_needs_barrier}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {llvm.target_triple = "x86_64-unknown-linux-gnu", omp.is_target_device = true} : () -> ()

"#,
        }
        accept target_cover_9 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_target_region_host_device", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.target"() <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, in_reduction_syms = []}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {llvm.target_triple = "x86_64-unknown-linux-gnu", omp.is_target_device = true} : () -> ()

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
    "omp.target"() <{in_reduction_syms = [], kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {llvm.target_triple = "x86_64-unknown-linux-gnu", omp.is_target_device = true} : () -> ()

"#,
        }
        accept target_cover_11 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>) -> (), sym_name = "omp_target_depend"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    "omp.target"(%arg0, %arg1, %arg0, %arg0) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependin)>, #omp<clause_task_depend(taskdependin)>, #omp<clause_task_depend(taskdependinout)>], kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (memref<i32>, memref<i32>, memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_target_depend(%arg0: memref<i32>, %arg1: memref<i32>) {
    omp.target kernel_type(generic) depend(taskdependin -> %arg0 : memref<i32>, taskdependin -> %arg1 : memref<i32>, taskdependinout -> %arg0 : memref<i32>) is_device_ptr(%arg0 : memref<i32>) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>) -> (), sym_name = "omp_target_depend"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    "omp.target"(%arg0, %arg1, %arg0, %arg0) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependin)>, #omp<clause_task_depend(taskdependin)>, #omp<clause_task_depend(taskdependinout)>], kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (memref<i32>, memref<i32>, memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept target_cover_12 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "target_if_variable", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1):
    "omp.target"(%arg0, %arg0, %arg0) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 1, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i1, i1, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {llvm.target_triple = "spirv64-intel", omp.is_gpu = true, omp.is_target_device = true, omp.target_triples = ["spirv64-intel"]} : () -> ()

"#,
            custom: r#"module attributes {llvm.target_triple = "spirv64-intel", omp.is_gpu = true, omp.is_target_device = true, omp.target_triples = ["spirv64-intel"]} {
  llvm.func @target_if_variable(%arg0: i1) {
    omp.target kernel_type(generic) allocate(%arg0 : i1 -> %arg0 : i1) if(%arg0) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "target_if_variable", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1):
    "omp.target"(%arg0, %arg0, %arg0) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 1, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i1, i1, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {llvm.target_triple = "spirv64-intel", omp.is_gpu = true, omp.is_target_device = true, omp.target_triples = ["spirv64-intel"]} : () -> ()

"#,
        }
        reject_verify target_cover_13 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "target_if_variable", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1):
    "omp.target"(%arg0, %arg0) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i1, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {llvm.target_triple = "spirv64-intel", omp.is_gpu = true, omp.is_target_device = true, omp.target_triples = ["spirv64-intel"]} : () -> ()

"#,
            error: r#"'omp.target' op operand #0 must be variadic of OpenMP iterator-produced list handle, but got 'i1'"#,
        }
        reject_verify target_cover_14 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "target_if_variable", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1):
    "omp.target"(%arg0, %arg0) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i1, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {llvm.target_triple = "spirv64-intel", omp.is_gpu = true, omp.is_target_device = true, omp.target_triples = ["spirv64-intel"]} : () -> ()

"#,
            error: r#"'omp.target' op operand #1 must be variadic of OpenMP-compatible variable type, but got 'i1'"#,
        }
        accept target_variant7_hand_cover_0 {
            input: r#"omp.declare_reduction @add_f32 : f32 init {
^bb0(%arg: f32):
  %0 = llvm.mlir.constant(0.0 : f32) : f32
  omp.yield (%0 : f32)
} combiner {
^bb1(%arg0: f32, %arg1: f32):
  %1 = llvm.fadd %arg0, %arg1 : f32
  omp.yield (%1 : f32)
}
func.func @f(%p: !llvm.ptr) {
  omp.target kernel_type(generic) in_reduction(byref @add_f32 %p -> %a : !llvm.ptr) {
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  omp.declare_reduction @add_f32 : f32 init {
  ^bb0(%arg0: f32):
    %0 = llvm.mlir.constant(0.000000e+00 : f32) : f32
    omp.yield(%0 : f32)
  } combiner {
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = llvm.fadd %arg0, %arg1 : f32
    omp.yield(%0 : f32)
  }
  func.func @f(%arg0: !llvm.ptr) {
    omp.target kernel_type(generic) in_reduction(byref @add_f32 %arg0 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_f32", type = f32}> ({
  }, {
  ^bb0(%arg4: f32):
    %1 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "omp.yield"(%1) : (f32) -> ()
  }, {
  ^bb0(%arg2: f32, %arg3: f32):
    %0 = "llvm.fadd"(%arg2, %arg3) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    "omp.yield"(%0) : (f32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.target"(%arg0) <{in_reduction_byref = array<i1: true>, in_reduction_syms = [@add_f32], kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0>}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
