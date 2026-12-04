#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.present`: Specifies that the variable is already present on device.
///
/// Description of arguments:
/// - `var`: The variable to copy. Must be either `MappableType` or
/// `PointerLikeType`.
/// - `varType`: The type of the variable that is being copied. When `var` is
/// a `MappableType`, this matches the type of `var`. When `var` is a
/// `PointerLikeType`, this type holds information about the target of the
/// pointer.
/// - `varPtrPtr`: Specifies the address of the address of `var` - only used
/// when the variable copied is a field in a struct. This is important for
/// OpenACC due to implicit attach semantics on data clauses (2.6.4).
/// - `bounds`: Used when copying just slice of array or array's bounds are not
/// encoded in type. They are in rank order where rank 0 is inner-most dimension.
/// - `asyncOperands` and `asyncOperandsDeviceType`:
/// pair-wise lists of the async clause values associated with device_type's.
/// - `asyncOnly`: a list of device_type's for which async clause
/// does not specify a value (default is acc_async_noval - OpenACC 3.3 2.16.1).
/// - `dataClause`: Keeps track of the data clause the user used. This is because
/// the acc operations are decomposed. So a 'copy' clause is decomposed to both
/// `acc.copyin` and `acc.copyout` operations, but both have dataClause that
/// specifies `acc_copy` in this field.
/// - `structured`: Flag to note whether this is associated with structured region
/// (parallel, kernels, data) or unstructured (enter data, exit data). This is
/// important due to spec specifically calling out structured and dynamic reference
/// counters (2.6.7).
/// - `implicit`: Whether this is an implicitly generated operation, such as copies
/// done to satisfy "Variables with Implicitly Determined Data Attributes" in 2.6.2.
/// - `modifiers`: Keeps track of the data clause modifiers (eg zero, readonly, etc)
/// - `name`: Holds the name of variable as specified in user clause (including bounds).
///
/// The async values attached to the data entry operation imply that the data
/// action applies to all device types specified by the device_type clauses
/// using the activity queues on these devices as defined by the async values.
#[mlir::op(
    "acc.present",
    format = "custom<Var>($var) `:` custom<VarPtrType>(type($var), $varType) oilist(`varPtrPtr` `(` $varPtrPtr `:` type($varPtrPtr) `)` | `bounds` `(` $bounds `)` | `async` `` custom<DeviceTypeOperandsWithKeywordOnly>($asyncOperands, type($asyncOperands), $asyncOperandsDeviceType, $asyncOnly) | `recipe` `(` custom<RecipeSym>($recipe) `)`) `->` type($accVar) attr-dict",
    results(acc_var),
    traits(AttrSizedOperandSegments),
    effects(custom),
    ods(
        "varType" = C::Type(None),
        "dataClause" = C::DialectCases(
            "acc.data_clause",
            Pick::OneOf(&[
                "acc_copyin",
                "acc_copyin_readonly",
                "acc_copy",
                "acc_copyout",
                "acc_copyout_zero",
                "acc_present",
                "acc_create",
                "acc_create_zero",
                "acc_delete",
                "acc_attach",
                "acc_detach",
                "acc_no_create",
                "acc_private",
                "acc_firstprivate",
                "acc_deviceptr",
                "acc_getdeviceptr",
                "acc_update_host",
                "acc_update_self",
                "acc_update_device",
                "acc_use_device",
                "acc_reduction",
                "acc_declare_device_resident",
                "acc_declare_link",
                "acc_cache",
                "acc_cache_readonly"
            ])
        ),
        "structured" = C::Bool,
        "implicit" = C::Bool,
        "modifiers" = C::Dialect("acc.data_clause_modifier"),
        "name" = C::Str,
        "recipe" = C::SymbolRef
    ),
    types(
        "bounds" = Tp::Dialect("acc.data_bounds_ty"),
        "asyncOperands" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ])
    )
)]
pub struct PresentOp<'a> {
    #[slot(var_ty)]
    pub var: ValueId,
    #[slot(var_ptr_ptr_ty, name = "varPtrPtr")]
    pub var_ptr_ptr: Vec<ValueId>,
    #[slot(bounds_ty)]
    pub bounds: Vec<ValueId>,
    #[slot(async_operands_ty, name = "asyncOperands")]
    pub async_operands: Vec<ValueId>,
    #[attr(name = "varType")]
    pub var_type: Attribute<'a>,
    #[attr(name = "asyncOperandsDeviceType")]
    pub async_operands_device_type: Option<Attribute<'a>>,
    #[attr(name = "asyncOnly")]
    pub async_only: Option<Attribute<'a>>,
    #[attr(name = "dataClause", dialect = "acc<data_clause", default = "acc_present")]
    pub data_clause: Option<Attribute<'a>>,
    #[attr(default = "true")]
    pub structured: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub implicit: Option<Attribute<'a>>,
    #[attr(dialect = "acc<data_clause_modifier", default = "none")]
    pub modifiers: Option<Attribute<'a>>,
    pub name: Option<Attribute<'a>>,
    pub recipe: Option<Attribute<'a>>,
    pub var_ty: Type<'a>,
    pub var_ptr_ptr_ty: Vec<Type<'a>>,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub bounds_ty: Type<'a>,
    pub async_operands_ty: Vec<Type<'a>>,
    #[dtype(name = "accVar")]
    pub acc_var: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept present_accept_0 {
            input: r#"func.func @test_kernels_if_shared_present(%arg0: memref<10xi32>, %cond: i1) {
  %c0_i32 = arith.constant 0 : i32
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c10 = arith.constant 10 : index
  %present = acc.present varPtr(%arg0 : memref<10xi32>) -> memref<10xi32>
  acc.data dataOperands(%present : memref<10xi32>) {
    acc.kernels dataOperands(%present : memref<10xi32>) if(%cond) {
      scf.for %i = %c0 to %c10 step %c1 {
        memref.store %c0_i32, %present[%i] : memref<10xi32>
      }
      acc.terminator
    }
    acc.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_kernels_if_shared_present(%arg0: memref<10xi32>, %arg1: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.present varPtr(%arg0 : memref<10xi32>) -> memref<10xi32>
    acc.data dataOperands(%0 : memref<10xi32>) {
      acc.kernels dataOperands(%0 : memref<10xi32>) if(%arg1) {
        scf.for %arg2 = %c0 to %c10 step %c1 {
          memref.store %c0_i32, %0[%arg2] : memref<10xi32>
        }
        acc.terminator
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept present_accept_1 {
            input: r#"func.func @compute3(%a: memref<10x10xf32>, %b: memref<10x10xf32>, %c: memref<10xf32>, %d: memref<10xf32>) {
  %lb = arith.constant 0 : index
  %st = arith.constant 1 : index
  %c10 = arith.constant 10 : index
  %numGangs = arith.constant 10 : i64
  %numWorkers = arith.constant 10 : i64

  %c20 = arith.constant 20 : i32
  %alloc = llvm.alloca %c20 x i32 { acc.declare = #acc.declare<dataClause = acc_create, implicit = true> } : (i32) -> !llvm.ptr
  %createlocal = acc.create varPtr(%alloc : !llvm.ptr) varType(!llvm.array<20 x i32>) -> !llvm.ptr {implicit = true}

  %pa = acc.present varPtr(%a : memref<10x10xf32>) varType(tensor<10x10xf32>) -> memref<10x10xf32>
  %pb = acc.present varPtr(%b : memref<10x10xf32>) varType(tensor<10x10xf32>) -> memref<10x10xf32>
  %pc = acc.present varPtr(%c : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
  %pd = acc.present varPtr(%d : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
  acc.declare dataOperands(%pa, %pb, %pc, %pd, %createlocal: memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>, !llvm.ptr) {
  }

  return
}
"#,
            custom: r#"module {
  func.func @compute3(%arg0: memref<10x10xf32>, %arg1: memref<10x10xf32>, %arg2: memref<10xf32>, %arg3: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %c10_i64 = arith.constant 10 : i64
    %c10_i64_0 = arith.constant 10 : i64
    %c20_i32 = arith.constant 20 : i32
    %0 = llvm.alloca %c20_i32 x i32 {acc.declare = #acc.declare<dataClause = acc_create, implicit = true>} : (i32) -> !llvm.ptr
    %1 = acc.create varPtr(%0 : !llvm.ptr) varType(!llvm.array<20 x i32>) -> !llvm.ptr {implicit = true}
    %2 = acc.present varPtr(%arg0 : memref<10x10xf32>) varType(tensor<10x10xf32>) -> memref<10x10xf32>
    %3 = acc.present varPtr(%arg1 : memref<10x10xf32>) varType(tensor<10x10xf32>) -> memref<10x10xf32>
    %4 = acc.present varPtr(%arg2 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    %5 = acc.present varPtr(%arg3 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.declare dataOperands(%2, %3, %4, %5, %1 : memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>, !llvm.ptr) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>) -> (), sym_name = "compute3"}> ({
  ^bb0(%arg0: memref<10x10xf32>, %arg1: memref<10x10xf32>, %arg2: memref<10xf32>, %arg3: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : i64}> : () -> i64
    %4 = "arith.constant"() <{value = 10 : i64}> : () -> i64
    %5 = "arith.constant"() <{value = 20 : i32}> : () -> i32
    %6 = "llvm.alloca"(%5) <{elem_type = i32}> {acc.declare = #acc.declare<dataClause = acc_create, implicit = true>} : (i32) -> !llvm.ptr
    %7 = "acc.create"(%6) <{dataClause = #acc<data_clause acc_create>, implicit = true, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.array<20 x i32>}> : (!llvm.ptr) -> !llvm.ptr
    %8 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10x10xf32>}> : (memref<10x10xf32>) -> memref<10x10xf32>
    %9 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10x10xf32>}> : (memref<10x10xf32>) -> memref<10x10xf32>
    %10 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    %11 = "acc.present"(%arg3) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.declare"(%8, %9, %10, %11, %7) ({
    }) : (memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept present_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32, name = "x"}> : (memref<10xi32>) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_kernels_if_shared_present(%arg0: memref<10xi32>, %arg1: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.present varPtr(%arg0 : memref<10xi32>) -> memref<10xi32> {name = "x"}
    acc.data dataOperands(%0 : memref<10xi32>) {
      acc.kernels dataOperands(%0 : memref<10xi32>) if(%arg1) {
        scf.for %arg2 = %c0 to %c10 step %c1 {
          memref.store %c0_i32, %0[%arg2] : memref<10xi32>
        }
        acc.terminator
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "x", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept present_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32, recipe = @f}> : (memref<10xi32>) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_kernels_if_shared_present(%arg0: memref<10xi32>, %arg1: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.present varPtr(%arg0 : memref<10xi32>) recipe(@f) -> memref<10xi32>
    acc.data dataOperands(%0 : memref<10xi32>) {
      acc.kernels dataOperands(%0 : memref<10xi32>) if(%arg1) {
        scf.for %arg2 = %c0 to %c10 step %c1 {
          memref.store %c0_i32, %0[%arg2] : memref<10xi32>
        }
        acc.terminator
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @f, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept present_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_kernels_if_shared_present(%arg0: memref<10xi32>, %arg1: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.present varPtr(%arg0 : memref<10xi32>) varPtrPtr(%arg0 : memref<10xi32>) -> memref<10xi32>
    acc.data dataOperands(%0 : memref<10xi32>) {
      acc.kernels dataOperands(%0 : memref<10xi32>) if(%arg1) {
        scf.for %arg2 = %c0 to %c10 step %c1 {
          memref.store %c0_i32, %0[%arg2] : memref<10xi32>
        }
        acc.terminator
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify present_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0, %arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = i32}> : (memref<10xi32>, memref<10xi32>) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.present' op operand #1 must be variadic of Type for representing acc data clause bounds information, but got 'memref<10xi32>'"#,
        }
        accept present_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32, asyncOnly = []}> : (memref<10xi32>) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_kernels_if_shared_present(%arg0: memref<10xi32>, %arg1: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.present varPtr(%arg0 : memref<10xi32>) async() -> memref<10xi32>
    acc.data dataOperands(%0 : memref<10xi32>) {
      acc.kernels dataOperands(%0 : memref<10xi32>) if(%arg1) {
        scf.for %arg2 = %c0 to %c10 step %c1 {
          memref.store %c0_i32, %0[%arg2] : memref<10xi32>
        }
        acc.terminator
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0) <{asyncOnly = [], dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept present_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0, %arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 1>, structured = true, varType = i32}> : (memref<10xi32>, i1) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_kernels_if_shared_present(%arg0: memref<10xi32>, %arg1: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.present varPtr(%arg0 : memref<10xi32>) async() -> memref<10xi32>
    acc.data dataOperands(%0 : memref<10xi32>) {
      acc.kernels dataOperands(%0 : memref<10xi32>) if(%arg1) {
        scf.for %arg2 = %c0 to %c10 step %c1 {
          memref.store %c0_i32, %0[%arg2] : memref<10xi32>
        }
        acc.terminator
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0, %arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 1>, structured = true, varType = i32}> : (memref<10xi32>, i1) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept present_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32, asyncOperandsDeviceType = []}> : (memref<10xi32>) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_kernels_if_shared_present(%arg0: memref<10xi32>, %arg1: i1) {
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.present varPtr(%arg0 : memref<10xi32>) async() -> memref<10xi32>
    acc.data dataOperands(%0 : memref<10xi32>) {
      acc.kernels dataOperands(%0 : memref<10xi32>) if(%arg1) {
        scf.for %arg2 = %c0 to %c10 step %c1 {
          memref.store %c0_i32, %0[%arg2] : memref<10xi32>
        }
        acc.terminator
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xi32>, i1) -> (), sym_name = "test_kernels_if_shared_present"}> ({
  ^bb0(%arg0: memref<10xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : index}> : () -> index
    %4 = "acc.present"(%arg0) <{asyncOperandsDeviceType = [], dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    "acc.data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      "acc.kernels"(%arg1, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1>}> ({
        "scf.for"(%1, %3, %2) ({
        ^bb0(%arg2: index):
          "memref.store"(%0, %4, %arg2) : (i32, memref<10xi32>, index) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "acc.terminator"() : () -> ()
      }) : (i1, memref<10xi32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
