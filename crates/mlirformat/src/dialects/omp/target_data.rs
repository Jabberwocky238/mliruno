#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.target_data`: target data construct
///
/// Map variables to a device data environment for the extent of the region.
///
/// The omp target data directive maps variables to a device data
/// environment, and defines the lexical scope of the data environment
/// that is created. The omp target data directive can reduce data copies
/// to and from the offloading device when multiple target regions are using
/// the same data.
///
/// The optional `if_expr` parameter specifies a boolean result of a conditional
/// check. If this value is 1 or is not provided then the target region runs on
/// a device, if it is 0 then the target region is executed on the host device.
///
/// The optional `device` parameter specifies the device number for the target
/// region.
///
/// The optional `map_vars` maps data from the current task's data environment
/// to the device data environment.
///
/// The optional `map_iterated` holds iterator-produced handles (from
/// `omp.iterator`) whose bodies create `omp.map.info` ops, specifying
/// map entries expanded at runtime via an iterator modifier.
///
/// The optional `use_device_addr_vars` specifies the address of the objects in
/// the device data environment.
///
/// The optional `use_device_ptr_vars` specifies the device pointers to the
/// corresponding list items in the device data environment.
///
#[mlir::op(
    "omp.target_data",
    custom,
    verifier,
    traits(AttrSizedOperandSegments),
    types(
        "device" = Tp::Int(
            None,
            None
        ),
        "if_expr" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "map_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "map_iterated" = Tp::Dialect("omp.iterated"),
        "use_device_addr_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "use_device_ptr_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ])
    )
)]
pub struct TargetDataOp<'a> {
    #[slot(device_ty)]
    pub device: Vec<ValueId>,
    #[slot(if_expr_ty)]
    pub if_expr: Vec<ValueId>,
    #[slot(map_vars_ty)]
    pub map_vars: Vec<ValueId>,
    #[slot(map_iterated_ty)]
    pub map_iterated: Vec<ValueId>,
    #[slot(use_device_addr_vars_ty)]
    pub use_device_addr_vars: Vec<ValueId>,
    #[slot(use_device_ptr_vars_ty)]
    pub use_device_ptr_vars: Vec<ValueId>,
    pub region: RegionId,
    pub device_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_expr_ty: Type<'a>,
    pub map_vars_ty: Vec<Type<'a>>,
    pub map_iterated_ty: Vec<Type<'a>>,
    pub use_device_addr_vars_ty: Vec<Type<'a>>,
    pub use_device_ptr_vars_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for TargetDataOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::block_args(ssa, op, &["use_device_addr_vars", "use_device_ptr_vars"])?;
            Ok(())
        })
    }
}

impl<'a> crate::Parse<'a> for TargetDataOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let (device, device_ty) = r.take("device");
        let (if_expr, __if_expr_ty) = r.take("if_expr");
        let if_expr_ty = __if_expr_ty.into_iter().next().unwrap_or_default();
        let (map_vars, map_vars_ty) = r.take("map_vars");
        let (map_iterated, map_iterated_ty) = r.take("map_iterated");
        let (use_device_addr_vars, use_device_addr_vars_ty) = r.take("use_device_addr_vars");
        let (use_device_ptr_vars, use_device_ptr_vars_ty) = r.take("use_device_ptr_vars");
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.target_data` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = TargetDataOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = TargetDataOpParts { device, if_expr, map_vars, map_iterated, use_device_addr_vars, use_device_ptr_vars, region, device_ty, if_expr_ty, map_vars_ty, map_iterated_ty, use_device_addr_vars_ty, use_device_ptr_vars_ty };
        Ok((op, TargetDataOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for TargetDataOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = TargetDataOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("device", &parts.device[..]), ("if_expr", &parts.if_expr[..]), ("map_vars", &parts.map_vars[..]), ("map_iterated", &parts.map_iterated[..]), ("use_device_addr_vars", &parts.use_device_addr_vars[..]), ("use_device_ptr_vars", &parts.use_device_ptr_vars[..])]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept target_data_accept_0 {
            input: r#"llvm.func @_QPomp_target_data_region(%a : !llvm.ptr, %i : !llvm.ptr) {
  %1 = omp.map.info var_ptr(%a : !llvm.ptr, !llvm.array<1024 x i32>)   map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
  omp.target_data map_entries(%1 : !llvm.ptr) {
    %2 = llvm.mlir.constant(10 : i32) : i32
    llvm.store %2, %i : i32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @_QPomp_target_data_region(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.array<1024 x i32>) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.target_data map_entries(%0 : !llvm.ptr) {
      %1 = llvm.mlir.constant(10 : i32) : i32
      llvm.store %1, %arg1 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPomp_target_data_region", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "omp.map.info"(%arg0) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.array<1024 x i32>}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      %1 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      "llvm.store"(%1, %arg1) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept target_data_accept_1 {
            input: r#"func.func @omp_target_data_map_iterated(%lb : index, %ub : index, %step : index,
                                         %addr : !llvm.ptr) -> () {
  %map = omp.map.info var_ptr(%addr : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}

  %it = omp.iterator(%iv: index) = (%lb to %ub step %step) {
    %m = omp.map.info var_ptr(%addr : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.yield(%m : !llvm.ptr)
  } -> !omp.iterated<!llvm.ptr>

  omp.target_data map_entries(%map : !llvm.ptr) map_iterated(%it : !omp.iterated<!llvm.ptr>) {}
  return
}
"#,
            custom: r#"module {
  func.func @omp_target_data_map_iterated(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    %1 = omp.iterator(%arg4: index) = (%arg0 to %arg1 step %arg2) {
      %2 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
      omp.yield(%2 : !llvm.ptr)
    } -> !omp.iterated<!llvm.ptr>
    omp.target_data map_entries(%0 : !llvm.ptr) map_iterated(%1 : !omp.iterated<!llvm.ptr>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, !llvm.ptr) -> (), sym_name = "omp_target_data_map_iterated"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr):
    %0 = "omp.map.info"(%arg3) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "omp.iterator"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1>}> ({
    ^bb0(%arg4: index):
      %2 = "omp.map.info"(%arg3) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.yield"(%2) : (!llvm.ptr) -> ()
    }) : (index, index, index) -> !omp.iterated<!llvm.ptr>
    "omp.target_data"(%0, %1) <{operandSegmentSizes = array<i32: 0, 0, 1, 1, 0, 0>}> ({
    }) : (!llvm.ptr, !omp.iterated<!llvm.ptr>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept target_data_accept_2 {
            input: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @_QPopenmp_target_data() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "i", in_type = i32, operand_segment_sizes = array<i32: 0, 0>, uniq_name = "_QFopenmp_target_dataEi"} : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32)   map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.target_data map_entries(%2 : !llvm.ptr) {
      %3 = llvm.mlir.constant(99 : i32) : i32
      llvm.store %3, %1 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @_QPopenmp_target_data() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "i", in_type = i32, operand_segment_sizes = array<i32: 0, 0>, uniq_name = "_QFopenmp_target_dataEi"} : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.target_data map_entries(%2 : !llvm.ptr) {
      %3 = llvm.mlir.constant(99 : i32) : i32
      llvm.store %3, %1 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QPopenmp_target_data", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "i", in_type = i32, operand_segment_sizes = array<i32: 0, 0>, uniq_name = "_QFopenmp_target_dataEi"} : (i64) -> !llvm.ptr
    %2 = "omp.map.info"(%1) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%2) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      %3 = "llvm.mlir.constant"() <{value = 99 : i32}> : () -> i32
      "llvm.store"(%3, %1) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.target_triples = ["amdgcn-amd-amdhsa"]} : () -> ()

"#,
        }
        accept target_data_cover_0 {
            input: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @_QPopenmp_target_use_dev_addr_no_ptr() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %a = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %map = omp.map.info var_ptr(%a : !llvm.ptr, i32)   map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    %map2 = omp.map.info var_ptr(%a : !llvm.ptr, i32)   map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.target_data  map_entries(%map : !llvm.ptr) use_device_addr(%map2 -> %arg0 : !llvm.ptr)  {
      %1 = llvm.mlir.constant(10 : i32) : i32
      llvm.store %1, %arg0 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @_QPopenmp_target_use_dev_addr_no_ptr() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    %3 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.target_data map_entries(%2 : !llvm.ptr) use_device_addr(%3 -> %arg0 : !llvm.ptr) {
      %4 = llvm.mlir.constant(10 : i32) : i32
      llvm.store %4, %arg0 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QPopenmp_target_use_dev_addr_no_ptr", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %2 = "omp.map.info"(%1) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %3 = "omp.map.info"(%1) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%2, %3) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 1, 0>}> ({
    ^bb0(%arg0: !llvm.ptr):
      %4 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      "llvm.store"(%4, %arg0) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.target_triples = ["amdgcn-amd-amdhsa"]} : () -> ()

"#,
        }
        accept target_data_cover_1 {
            input: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @_QPopenmp_target_use_dev_ptr() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %a = llvm.alloca %0 x !llvm.ptr : (i64) -> !llvm.ptr
    %map1 = omp.map.info var_ptr(%a : !llvm.ptr, !llvm.ptr)   map_clauses(from) capture(ByRef) -> !llvm.ptr {name = ""}
    %map2 = omp.map.info var_ptr(%a : !llvm.ptr, !llvm.ptr)   map_clauses(from) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.target_data  map_entries(%map1 : !llvm.ptr) use_device_ptr(%map2 -> %arg0 : !llvm.ptr)  {
      %1 = llvm.mlir.constant(10 : i32) : i32
      %2 = llvm.load %arg0 : !llvm.ptr -> !llvm.ptr
      llvm.store %1, %2 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @_QPopenmp_target_use_dev_ptr() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x !llvm.ptr : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, !llvm.ptr) map_clauses(from) capture(ByRef) -> !llvm.ptr {name = ""}
    %3 = omp.map.info var_ptr(%1 : !llvm.ptr, !llvm.ptr) map_clauses(from) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.target_data map_entries(%2 : !llvm.ptr) use_device_ptr(%3 -> %arg0 : !llvm.ptr) {
      %4 = llvm.mlir.constant(10 : i32) : i32
      %5 = llvm.load %arg0 : !llvm.ptr -> !llvm.ptr
      llvm.store %4, %5 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QPopenmp_target_use_dev_ptr", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = !llvm.ptr}> : (i64) -> !llvm.ptr
    %2 = "omp.map.info"(%1) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    %3 = "omp.map.info"(%1) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%2, %3) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 1>}> ({
    ^bb0(%arg0: !llvm.ptr):
      %4 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      %5 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> !llvm.ptr
      "llvm.store"(%4, %5) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.target_triples = ["amdgcn-amd-amdhsa"]} : () -> ()

"#,
        }
        accept target_data_cover_2 {
            input: r#"module attributes {omp.is_target_device = false, omp.target_triples = ["nvptx64-nvidia-cuda"]} {
  llvm.func @_QPopenmp_target_data(%d16 : i16, %d32 : i32, %d64 : i64) {
    %one = llvm.mlir.constant(1 : i64) : i64
    %buf = llvm.alloca %one x i32 : (i64) -> !llvm.ptr
    %map = omp.map.info var_ptr(%buf : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}

    // Constant i16 -> i64 in the runtime call.
    %c1_i16 = llvm.mlir.constant(1 : i16) : i16
    omp.target_data device(%c1_i16 : i16) map_entries(%map : !llvm.ptr) {
      omp.terminator
    }

    // Constant i32 -> i64 in the runtime call.
    %c2_i32 = llvm.mlir.constant(2 : i32) : i32
    omp.target_data device(%c2_i32 : i32) map_entries(%map : !llvm.ptr) {
      omp.terminator
    }

    // Constant i64 stays i64 in the runtime call.
    %c3_i64 = llvm.mlir.constant(3 : i64) : i64
    omp.target_data device(%c3_i64 : i64) map_entries(%map : !llvm.ptr) {
      omp.terminator
    }

    // Variable i16 -> cast to i64.
    omp.target_data device(%d16 : i16) map_entries(%map : !llvm.ptr) {
      omp.terminator
    }

    // Variable i32 -> cast to i64.
    omp.target_data device(%d32 : i32) map_entries(%map : !llvm.ptr) {
      omp.terminator
    }

    // Variable i64 stays i64.
    omp.target_data device(%d64 : i64) map_entries(%map : !llvm.ptr) {
      omp.terminator
    }

    llvm.return
  }
}


// ---- Constant cases (device id is 2nd argument) ----



// Variable i16 -> i64

// Variable i32 -> i64

// Variable i64
"#,
            custom: r#"module attributes {omp.is_target_device = false, omp.target_triples = ["nvptx64-nvidia-cuda"]} {
  llvm.func @_QPopenmp_target_data(%arg0: i16, %arg1: i32, %arg2: i64) {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    %3 = llvm.mlir.constant(1 : i16) : i16
    omp.target_data device(%3 : i16) map_entries(%2 : !llvm.ptr) {
      omp.terminator
    }
    %4 = llvm.mlir.constant(2 : i32) : i32
    omp.target_data device(%4 : i32) map_entries(%2 : !llvm.ptr) {
      omp.terminator
    }
    %5 = llvm.mlir.constant(3 : i64) : i64
    omp.target_data device(%5 : i64) map_entries(%2 : !llvm.ptr) {
      omp.terminator
    }
    omp.target_data device(%arg0 : i16) map_entries(%2 : !llvm.ptr) {
      omp.terminator
    }
    omp.target_data device(%arg1 : i32) map_entries(%2 : !llvm.ptr) {
      omp.terminator
    }
    omp.target_data device(%arg2 : i64) map_entries(%2 : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i16, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "_QPopenmp_target_data", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i16, %arg1: i32, %arg2: i64):
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %2 = "omp.map.info"(%1) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %3 = "llvm.mlir.constant"() <{value = 1 : i16}> : () -> i16
    "omp.target_data"(%3, %2) <{operandSegmentSizes = array<i32: 1, 0, 1, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i16, !llvm.ptr) -> ()
    %4 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    "omp.target_data"(%4, %2) <{operandSegmentSizes = array<i32: 1, 0, 1, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32, !llvm.ptr) -> ()
    %5 = "llvm.mlir.constant"() <{value = 3 : i64}> : () -> i64
    "omp.target_data"(%5, %2) <{operandSegmentSizes = array<i32: 1, 0, 1, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i64, !llvm.ptr) -> ()
    "omp.target_data"(%arg0, %2) <{operandSegmentSizes = array<i32: 1, 0, 1, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i16, !llvm.ptr) -> ()
    "omp.target_data"(%arg1, %2) <{operandSegmentSizes = array<i32: 1, 0, 1, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32, !llvm.ptr) -> ()
    "omp.target_data"(%arg2, %2) <{operandSegmentSizes = array<i32: 1, 0, 1, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i64, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.is_target_device = false, omp.target_triples = ["nvptx64-nvidia-cuda"]} : () -> ()

"#,
        }
        accept target_data_cover_3 {
            input: r#"func.func @omp_target_data (%if_cond : i1, %device : si32, %device_ptr: memref<i32>, %device_addr: memref<?xi32>, %map1: memref<?xi32>, %map2: memref<?xi32>) -> () {
    %mapv1 = omp.map.info var_ptr(%map1 : memref<?xi32>, tensor<?xi32>)   map_clauses(always, from) capture(ByRef) -> memref<?xi32> {name = ""}
    omp.target_data if(%if_cond) device(%device : si32) map_entries(%mapv1 : memref<?xi32>){}

    %mapv2 = omp.map.info var_ptr(%map1 : memref<?xi32>, tensor<?xi32>)   map_clauses(close, present, to) capture(ByRef) -> memref<?xi32> {name = ""}
    %device_addrv1 = omp.map.info var_ptr(%device_addr : memref<?xi32>, tensor<?xi32>) map_clauses(return_param) capture(ByRef) -> memref<?xi32> {name = ""}
    %device_ptrv1 = omp.map.info var_ptr(%device_ptr : memref<i32>, tensor<i32>) map_clauses(return_param) capture(ByRef) -> memref<i32> {name = ""}
    omp.target_data map_entries(%mapv2 : memref<?xi32>) use_device_addr(%device_addrv1 -> %arg0 : memref<?xi32>) use_device_ptr(%device_ptrv1 -> %arg1 : memref<i32>) {
      omp.terminator
    }

    %mapv3 = omp.map.info var_ptr(%map1 : memref<?xi32>, tensor<?xi32>)   map_clauses(tofrom) capture(ByRef) -> memref<?xi32> {name = ""}
    %mapv4 = omp.map.info var_ptr(%map2 : memref<?xi32>, tensor<?xi32>)   map_clauses(storage) capture(ByRef) -> memref<?xi32> {name = ""}
    omp.target_data map_entries(%mapv3, %mapv4 : memref<?xi32>, memref<?xi32>) {}

    %mapv5 = omp.map.info var_ptr(%map1 : memref<?xi32>, tensor<?xi32>)   map_clauses(storage) capture(ByRef) -> memref<?xi32> {name = ""}
    omp.target_enter_data if(%if_cond) device(%device : si32) nowait map_entries(%mapv5 : memref<?xi32>)

    %mapv6 = omp.map.info var_ptr(%map2 : memref<?xi32>, tensor<?xi32>)   map_clauses(storage) capture(ByRef) -> memref<?xi32> {name = ""}
    omp.target_exit_data if(%if_cond) device(%device : si32) nowait map_entries(%mapv6 : memref<?xi32>)

    %mapv7 = omp.map.info var_ptr(%map1 : memref<?xi32>, tensor<?xi32>)   map_clauses(ompx_hold, to) capture(ByRef) -> memref<?xi32> {name = ""}
    omp.target_data map_entries(%mapv7 : memref<?xi32>) {
      omp.terminator
    }
    return
}
"#,
            custom: r#"module {
  func.func @omp_target_data(%arg0: i1, %arg1: si32, %arg2: memref<i32>, %arg3: memref<?xi32>, %arg4: memref<?xi32>, %arg5: memref<?xi32>) {
    %0 = omp.map.info var_ptr(%arg4 : memref<?xi32>, tensor<?xi32>) map_clauses(always, from) capture(ByRef) -> memref<?xi32> {name = ""}
    omp.target_data device(%arg1 : si32) if(%arg0) map_entries(%0 : memref<?xi32>) {
    }
    %1 = omp.map.info var_ptr(%arg4 : memref<?xi32>, tensor<?xi32>) map_clauses(close, present, to) capture(ByRef) -> memref<?xi32> {name = ""}
    %2 = omp.map.info var_ptr(%arg3 : memref<?xi32>, tensor<?xi32>) map_clauses(return_param) capture(ByRef) -> memref<?xi32> {name = ""}
    %3 = omp.map.info var_ptr(%arg2 : memref<i32>, tensor<i32>) map_clauses(return_param) capture(ByRef) -> memref<i32> {name = ""}
    omp.target_data map_entries(%1 : memref<?xi32>) use_device_addr(%2 -> %arg6 : memref<?xi32>) use_device_ptr(%3 -> %arg7 : memref<i32>) {
      omp.terminator
    }
    %4 = omp.map.info var_ptr(%arg4 : memref<?xi32>, tensor<?xi32>) map_clauses(tofrom) capture(ByRef) -> memref<?xi32> {name = ""}
    %5 = omp.map.info var_ptr(%arg5 : memref<?xi32>, tensor<?xi32>) map_clauses(storage) capture(ByRef) -> memref<?xi32> {name = ""}
    omp.target_data map_entries(%4, %5 : memref<?xi32>, memref<?xi32>) {
    }
    %6 = omp.map.info var_ptr(%arg4 : memref<?xi32>, tensor<?xi32>) map_clauses(storage) capture(ByRef) -> memref<?xi32> {name = ""}
    omp.target_enter_data device(%arg1 : si32) if(%arg0) map_entries(%6 : memref<?xi32>) nowait
    %7 = omp.map.info var_ptr(%arg5 : memref<?xi32>, tensor<?xi32>) map_clauses(storage) capture(ByRef) -> memref<?xi32> {name = ""}
    omp.target_exit_data device(%arg1 : si32) if(%arg0) map_entries(%7 : memref<?xi32>) nowait
    %8 = omp.map.info var_ptr(%arg4 : memref<?xi32>, tensor<?xi32>) map_clauses(ompx_hold, to) capture(ByRef) -> memref<?xi32> {name = ""}
    omp.target_data map_entries(%8 : memref<?xi32>) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, si32, memref<i32>, memref<?xi32>, memref<?xi32>, memref<?xi32>) -> (), sym_name = "omp_target_data"}> ({
  ^bb0(%arg0: i1, %arg1: si32, %arg2: memref<i32>, %arg3: memref<?xi32>, %arg4: memref<?xi32>, %arg5: memref<?xi32>):
    %0 = "omp.map.info"(%arg4) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags from|always>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = tensor<?xi32>}> : (memref<?xi32>) -> memref<?xi32>
    "omp.target_data"(%arg1, %arg0, %0) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0>}> ({
    }) : (si32, i1, memref<?xi32>) -> ()
    %1 = "omp.map.info"(%arg4) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|close|present>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = tensor<?xi32>}> : (memref<?xi32>) -> memref<?xi32>
    %2 = "omp.map.info"(%arg3) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags return_param>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = tensor<?xi32>}> : (memref<?xi32>) -> memref<?xi32>
    %3 = "omp.map.info"(%arg2) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags return_param>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = tensor<i32>}> : (memref<i32>) -> memref<i32>
    "omp.target_data"(%1, %2, %3) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 1, 1>}> ({
    ^bb0(%arg6: memref<?xi32>, %arg7: memref<i32>):
      "omp.terminator"() : () -> ()
    }) : (memref<?xi32>, memref<?xi32>, memref<i32>) -> ()
    %4 = "omp.map.info"(%arg4) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = tensor<?xi32>}> : (memref<?xi32>) -> memref<?xi32>
    %5 = "omp.map.info"(%arg5) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags storage>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = tensor<?xi32>}> : (memref<?xi32>) -> memref<?xi32>
    "omp.target_data"(%4, %5) <{operandSegmentSizes = array<i32: 0, 0, 2, 0, 0, 0>}> ({
    }) : (memref<?xi32>, memref<?xi32>) -> ()
    %6 = "omp.map.info"(%arg4) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags storage>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = tensor<?xi32>}> : (memref<?xi32>) -> memref<?xi32>
    "omp.target_enter_data"(%arg1, %arg0, %6) <{nowait, operandSegmentSizes = array<i32: 0, 0, 1, 1, 1, 0>}> : (si32, i1, memref<?xi32>) -> ()
    %7 = "omp.map.info"(%arg5) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags storage>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = tensor<?xi32>}> : (memref<?xi32>) -> memref<?xi32>
    "omp.target_exit_data"(%arg1, %arg0, %7) <{nowait, operandSegmentSizes = array<i32: 0, 0, 1, 1, 1, 0>}> : (si32, i1, memref<?xi32>) -> ()
    %8 = "omp.map.info"(%arg4) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|ompx_hold>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = tensor<?xi32>}> : (memref<?xi32>) -> memref<?xi32>
    "omp.target_data"(%8) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (memref<?xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept target_data_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, !llvm.ptr) -> (), sym_name = "omp_target_data_map_iterated"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr):
    %0 = "omp.map.info"(%arg3) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "omp.iterator"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1>}> ({
    ^bb0(%arg4: index):
      %2 = "omp.map.info"(%arg3) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.yield"(%2) : (!llvm.ptr) -> ()
    }) : (index, index, index) -> !omp.iterated<!llvm.ptr>
    "omp.target_data"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 1, 0, 0>}> ({
    }) : (!omp.iterated<!llvm.ptr>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_target_data_map_iterated(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    %1 = omp.iterator(%arg4: index) = (%arg0 to %arg1 step %arg2) {
      %2 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
      omp.yield(%2 : !llvm.ptr)
    } -> !omp.iterated<!llvm.ptr>
    omp.target_data map_iterated(%1 : !omp.iterated<!llvm.ptr>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, !llvm.ptr) -> (), sym_name = "omp_target_data_map_iterated"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr):
    %0 = "omp.map.info"(%arg3) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "omp.iterator"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1>}> ({
    ^bb0(%arg4: index):
      %2 = "omp.map.info"(%arg3) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.yield"(%2) : (!llvm.ptr) -> ()
    }) : (index, index, index) -> !omp.iterated<!llvm.ptr>
    "omp.target_data"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 1, 0, 0>}> ({
    }) : (!omp.iterated<!llvm.ptr>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
