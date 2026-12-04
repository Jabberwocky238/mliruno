#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The MapInfoOp captures information relating to individual OpenMP map clauses
/// that are applied to certain OpenMP directives such as Target and Target Data.
///
/// For example, the map type modifier; such as from, tofrom and to, the variable
/// being captured or the bounds of an array section being mapped.
///
/// It can be used to capture both implicit and explicit map information, where
/// explicit is an argument directly specified to an OpenMP map clause or implicit
/// where a variable is utilised in a target region but is defined externally to
/// the target region.
///
/// This map information is later used to aid the lowering of the target operations
/// they are attached to providing argument input and output context for kernels
/// generated or the target data mapping environment.
///
/// Example (Fortran):
///
/// ```text
/// integer :: index
/// !$target map(to: index)
/// ```
/// =>
/// ```mlir
/// omp.map.info var_ptr(%index_ssa : ref<i32>, i32) map_type(to) map_capture_type(ByRef)
///   name(index)
/// ```
///
/// Description of arguments:
/// - `var_ptr`: The address of variable to copy.
/// - `var_ptr_type`: The type of the variable (`var_ptr`) to copy.
/// - 'map_type': OpenMP map type for this map capture, for example: from, to and
///    always. It's a bitfield composed of the OpenMP runtime flags stored in
///    OpenMPOffloadMappingFlags.
/// - 'map_capture_type': Capture type for the variable e.g. this, byref, byvalue, byvla
///    this can affect how the variable is lowered.
/// - `var_ptr_ptr`: Used when the variable being copied is a fortran, C or C++ pointer,
///    with this field referring to the base address of the pointer. If the `var_ptr_ptr`
///    field is present, a corresponding `var_ptr_ptr_type` must also be present.
/// - `var_ptr_ptr_type`: Used when the variable being copied is a fortran, C or
///    C++ pointer, with this field referring to the underlying type of the pointed
///    to data. If the `var_ptr_ptr_type` field is present, a corresponding `var_ptr_ptr`
///    must also be present.
/// - `members`: Used to indicate mapped child members for the current MapInfoOp,
///    represented as other MapInfoOp's, utilised in cases where a parent structure
///    type and members of the structure type are being mapped at the same time.
///    For example: map(to: parent, parent->member, parent->member2[:10])
/// - `members_index`: Used to indicate the ordering of members within the containing
///    parent (generally a record type such as a structure, class or derived type),
///    e.g. struct {int x, float y, double z}, x would be 0, y would be 1, and z
///    would be 2. This aids the mapping.
/// - `bounds`: Used when copying slices of array's, pointers or pointer members of
///    objects (e.g. derived types or classes), indicates the bounds to be copied
///    of the variable. When it's an array slice it is in rank order where rank 0
///    is the inner-most dimension.
/// - 'mapper_id': OpenMP mapper map type modifier for this map capture. It's used to
///    specify a user defined mapper to be used for mapping.
/// - `name`: Holds the name of variable as specified in user clause (including bounds).
/// - `partial_map`: The record type being mapped will not be mapped in its entirety,
///    it may be used however, in a mapping to bind it's mapped components together.
///
/// Generic form only (directive `custom<MapClause>`).
#[mlir::op("omp.map.info", results(omp_ptr), traits(AttrSizedOperandSegments), ods("var_ptr_type" = C::Type(None), "map_type" = C::Dialect("omp.clause_map_flags"), "map_capture_type" = C::DialectCases("omp.variable_capture_kind", Pick::OneOf(&["This", "ByRef", "ByCopy", "VLAType"])), "var_ptr_ptr_type" = C::Type(None), "mapper_id" = C::FlatSymbolRef, "name" = C::Str, "partial_map" = C::Bool))]
pub struct MapInfoOp<'a> {
    #[slot(var_ptr_ty)]
    pub var_ptr: ValueId,
    #[slot(var_ptr_ptr_ty)]
    pub var_ptr_ptr: Vec<ValueId>,
    #[slot(members_ty)]
    pub members: Vec<ValueId>,
    #[slot(bounds_ty)]
    pub bounds: Vec<ValueId>,
    pub var_ptr_type: Attribute<'a>,
    #[attr(dialect = "omp<clause_map_flags")]
    pub map_type: Attribute<'a>,
    #[attr(dialect = "omp<variable_capture_kind")]
    pub map_capture_type: Attribute<'a>,
    pub var_ptr_ptr_type: Option<Attribute<'a>>,
    pub members_index: Option<Attribute<'a>>,
    pub mapper_id: Option<Attribute<'a>>,
    pub name: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub partial_map: Option<Attribute<'a>>,
    pub var_ptr_ty: Type<'a>,
    pub var_ptr_ptr_ty: Vec<Type<'a>>,
    pub members_ty: Vec<Type<'a>>,
    #[dtype(is = "!omp.map_bounds_ty")]
    pub bounds_ty: Type<'a>,
    pub omp_ptr: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept map_info_accept_0 {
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
        accept map_info_accept_1 {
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
        accept map_info_accept_2 {
            input: r#"func.func @omp_target_exit_data_map_iterated(%lb : index, %ub : index, %step : index,
                                              %addr : !llvm.ptr) -> () {
  %it = omp.iterator(%iv: index) = (%lb to %ub step %step) {
    %m = omp.map.info var_ptr(%addr : !llvm.ptr, i32) map_clauses(from) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.yield(%m : !llvm.ptr)
  } -> !omp.iterated<!llvm.ptr>

  omp.target_exit_data map_iterated(%it : !omp.iterated<!llvm.ptr>) {}
  return
}
"#,
            custom: r#"module {
  func.func @omp_target_exit_data_map_iterated(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    %0 = omp.iterator(%arg4: index) = (%arg0 to %arg1 step %arg2) {
      %1 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(from) capture(ByRef) -> !llvm.ptr {name = ""}
      omp.yield(%1 : !llvm.ptr)
    } -> !omp.iterated<!llvm.ptr>
    omp.target_exit_data map_iterated(%0 : !omp.iterated<!llvm.ptr>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, !llvm.ptr) -> (), sym_name = "omp_target_exit_data_map_iterated"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr):
    %0 = "omp.iterator"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1>}> ({
    ^bb0(%arg4: index):
      %1 = "omp.map.info"(%arg3) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.yield"(%1) : (!llvm.ptr) -> ()
    }) : (index, index, index) -> !omp.iterated<!llvm.ptr>
    "omp.target_exit_data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1>}> : (!omp.iterated<!llvm.ptr>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
