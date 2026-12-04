#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.data`: data construct
///
/// The "acc.data" operation represents a data construct. It defines vars to
/// be allocated in the current device memory for the duration of the region,
/// whether data should be copied from local memory to the current device
/// memory upon region entry , and copied from device memory to local memory
/// upon region exit.
///
/// Example:
///
/// ```mlir
/// acc.data present(%a: memref<10x10xf32>, %b: memref<10x10xf32>,
///     %c: memref<10xf32>, %d: memref<10xf32>) {
///   // data region
/// }
/// ```
///
/// `async` and `wait` operands are supported with `device_type` information.
/// They should only be accessed by the extra provided getters. If modified,
/// the corresponding `device_type` attributes must be modified as well.
#[mlir::op(
    "acc.data",
    format = "oilist(`if` `(` $ifCond `)` | `async` `` custom<DeviceTypeOperandsWithKeywordOnly>($asyncOperands, type($asyncOperands), $asyncOperandsDeviceType, $asyncOnly) | `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` | `wait` `` custom<WaitClause>($waitOperands, type($waitOperands), $waitOperandsDeviceType, $waitOperandsSegments, $hasWaitDevnum, $waitOnly)) $region attr-dict-with-keyword",
    traits(
        AttrSizedOperandSegments,
        HasRecursiveMemoryEffects
    ),
    effects(
        write(
            op,
            resource = "ConstructResource"
        ),
        read(
            op,
            resource = "CurrentDeviceIdResource"
        )
    ),
    ods(
        "waitOperandsSegments" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "defaultAttr" = C::DialectCases(
            "acc.defaultvalue",
            Pick::OneOf(&[
                "present",
                "none"
            ])
        )
    ),
    types(
        "ifCond" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "asyncOperands" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "waitOperands" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ])
    )
)]
pub struct DataOp<'a> {
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    #[slot(async_operands_ty, name = "asyncOperands")]
    pub async_operands: Vec<ValueId>,
    #[slot(wait_operands_ty, name = "waitOperands")]
    pub wait_operands: Vec<ValueId>,
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    #[attr(name = "asyncOperandsDeviceType")]
    pub async_operands_device_type: Option<Attribute<'a>>,
    #[attr(name = "asyncOnly")]
    pub async_only: Option<Attribute<'a>>,
    #[attr(name = "waitOperandsSegments", dense = "i32")]
    pub wait_operands_segments: Option<Attribute<'a>>,
    #[attr(name = "waitOperandsDeviceType")]
    pub wait_operands_device_type: Option<Attribute<'a>>,
    #[attr(name = "hasWaitDevnum")]
    pub has_wait_devnum: Option<Attribute<'a>>,
    #[attr(name = "waitOnly")]
    pub wait_only: Option<Attribute<'a>>,
    #[attr(name = "defaultAttr", dialect = "acc<defaultvalue")]
    pub default_attr: Option<Attribute<'a>>,
    pub region: RegionId,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
    pub async_operands_ty: Vec<Type<'a>>,
    pub wait_operands_ty: Vec<Type<'a>>,
    pub data_clause_operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept data_accept_0 {
            input: r#"func.func @test(%a: memref<10xf32>, %i : index) {
  %create = acc.create varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
  acc.data dataOperands(%create : memref<10xf32>) {
    %c0 = arith.constant 0.000000e+00 : f32
    memref.store %c0, %a[%i] : memref<10xf32>
    acc.serial {
      %cs = memref.load %a[%i] : memref<10xf32>
      acc.yield
    }
    acc.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>, %arg1: index) {
    %0 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.data dataOperands(%0 : memref<10xf32>) {
      %cst = arith.constant 0.000000e+00 : f32
      memref.store %cst, %arg0[%arg1] : memref<10xf32>
      acc.serial {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept data_accept_1 {
            input: r#"func.func @last_mod_openacc_data(%arg0: memref<f32>, %mapped: memref<f32>) -> memref<f32> {
  %zero = arith.constant 0.0 : f32
  memref.store %zero, %arg0[] {tag_name = "pre"} : memref<f32>
  memref.load %arg0[] {tag = "acc_data_before"} : memref<f32>
  acc.data {
    acc.terminator
  } attributes {defaultAttr = #acc<defaultvalue none>}
  memref.load %arg0[] {tag = "acc_data_after"} : memref<f32>
  return %arg0 : memref<f32>
}
"#,
            custom: r#"module {
  func.func @last_mod_openacc_data(%arg0: memref<f32>, %arg1: memref<f32>) -> memref<f32> {
    %cst = arith.constant 0.000000e+00 : f32
    memref.store %cst, %arg0[] {tag_name = "pre"} : memref<f32>
    %0 = memref.load %arg0[] {tag = "acc_data_before"} : memref<f32>
    acc.data {
      acc.terminator
    } attributes {defaultAttr = #acc<defaultvalue none>}
    %1 = memref.load %arg0[] {tag = "acc_data_after"} : memref<f32>
    return %arg0 : memref<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>) -> memref<f32>, sym_name = "last_mod_openacc_data"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "memref.store"(%0, %arg0) {tag_name = "pre"} : (f32, memref<f32>) -> ()
    %1 = "memref.load"(%arg0) {tag = "acc_data_before"} : (memref<f32>) -> f32
    "acc.data"() <{defaultAttr = #acc<defaultvalue none>, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "acc.terminator"() : () -> ()
    }) : () -> ()
    %2 = "memref.load"(%arg0) {tag = "acc_data_after"} : (memref<f32>) -> f32
    "func.return"(%arg0) : (memref<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept data_accept_2 {
            input: r#"llvm.func @testdataop(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
  
  %0 = acc.copyin varPtr(%arg0 : !llvm.ptr) varType(f32) -> !llvm.ptr
  %1 = acc.create varPtr(%arg1 : !llvm.ptr) varType(f32) -> !llvm.ptr
  acc.data dataOperands(%0, %1 : !llvm.ptr, !llvm.ptr) {
    %9 = llvm.mlir.constant(2 : i32) : i32
    llvm.store %9, %arg2 : i32, !llvm.ptr
    acc.terminator
  }
  acc.copyout accPtr(%0 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f32)
  acc.copyout accPtr(%1 : !llvm.ptr) to varPtr(%arg1 : !llvm.ptr) varType(f32)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @testdataop(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    %0 = acc.copyin varPtr(%arg0 : !llvm.ptr) varType(f32) -> !llvm.ptr
    %1 = acc.create varPtr(%arg1 : !llvm.ptr) varType(f32) -> !llvm.ptr
    acc.data dataOperands(%0, %1 : !llvm.ptr, !llvm.ptr) {
      %2 = llvm.mlir.constant(2 : i32) : i32
      llvm.store %2, %arg2 : i32, !llvm.ptr
      acc.terminator
    }
    acc.copyout accPtr(%0 : !llvm.ptr) to varPtr(%arg0 : !llvm.ptr) varType(f32)
    acc.copyout accPtr(%1 : !llvm.ptr) to varPtr(%arg1 : !llvm.ptr) varType(f32)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "testdataop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (!llvm.ptr) -> !llvm.ptr
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 0, 0, 0, 2>}> ({
      %2 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
      "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "acc.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "acc.copyout"(%0, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (!llvm.ptr, !llvm.ptr) -> ()
    "acc.copyout"(%1, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify data_cover_8 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%arg0, %0) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>, memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.data' op operand #0 must be 1-bit signless integer, but got 'memref<10xf32>'"#,
        }
        accept data_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, waitOperandsSegments = array<i32: 0>}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>, %arg1: index) {
    %0 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.data dataOperands(%0 : memref<10xf32>) wait() {
      %cst = arith.constant 0.000000e+00 : f32
      memref.store %cst, %arg0[%arg1] : memref<10xf32>
      acc.serial {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, waitOperandsSegments = array<i32: 0>}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept data_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, asyncOnly = []}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>, %arg1: index) {
    %0 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.data async() dataOperands(%0 : memref<10xf32>) {
      %cst = arith.constant 0.000000e+00 : f32
      memref.store %cst, %arg0[%arg1] : memref<10xf32>
      acc.serial {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{asyncOnly = [], operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept data_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%arg1, %0) <{operandSegmentSizes = array<i32: 0, 1, 0, 1>}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (index, memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>, %arg1: index) {
    %0 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.data async() dataOperands(%0 : memref<10xf32>) {
      %cst = arith.constant 0.000000e+00 : f32
      memref.store %cst, %arg0[%arg1] : memref<10xf32>
      acc.serial {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%arg1, %0) <{operandSegmentSizes = array<i32: 0, 1, 0, 1>}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (index, memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept data_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, asyncOperandsDeviceType = []}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>, %arg1: index) {
    %0 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.data async() dataOperands(%0 : memref<10xf32>) {
      %cst = arith.constant 0.000000e+00 : f32
      memref.store %cst, %arg0[%arg1] : memref<10xf32>
      acc.serial {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{asyncOperandsDeviceType = [], operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept data_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, hasWaitDevnum = []}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>, %arg1: index) {
    %0 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.data dataOperands(%0 : memref<10xf32>) wait() {
      %cst = arith.constant 0.000000e+00 : f32
      memref.store %cst, %arg0[%arg1] : memref<10xf32>
      acc.serial {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{hasWaitDevnum = [], operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept data_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, waitOnly = []}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>, %arg1: index) {
    %0 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.data dataOperands(%0 : memref<10xf32>) wait() {
      %cst = arith.constant 0.000000e+00 : f32
      memref.store %cst, %arg0[%arg1] : memref<10xf32>
      acc.serial {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, waitOnly = []}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept data_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%arg1, %0) <{operandSegmentSizes = array<i32: 0, 0, 1, 1>}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (index, memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>, %arg1: index) {
    %0 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.data dataOperands(%0 : memref<10xf32>) wait() {
      %cst = arith.constant 0.000000e+00 : f32
      memref.store %cst, %arg0[%arg1] : memref<10xf32>
      acc.serial {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%arg1, %0) <{operandSegmentSizes = array<i32: 0, 0, 1, 1>}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (index, memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept data_cover_7 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, waitOperandsDeviceType = []}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>, %arg1: index) {
    %0 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.data dataOperands(%0 : memref<10xf32>) wait() {
      %cst = arith.constant 0.000000e+00 : f32
      memref.store %cst, %arg0[%arg1] : memref<10xf32>
      acc.serial {
        %1 = memref.load %arg0[%arg1] : memref<10xf32>
        acc.yield
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, waitOperandsDeviceType = []}> ({
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "memref.store"(%1, %arg0, %arg1) : (f32, memref<10xf32>, index) -> ()
      "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
        "acc.yield"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
