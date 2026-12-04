#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.kernels`: kernels construct
///
/// The "acc.kernels" operation represents a kernels construct block. It has
/// one region to be compiled into a sequence of kernels for execution on the
/// current device.
///
/// Example:
///
/// ```mlir
/// acc.kernels num_gangs(%c10) num_workers(%c10)
///     private(%c : memref<10xf32>) {
///   // kernels region
/// }
/// ```
///
/// `collapse`, `gang`, `worker`, `vector`, `seq`, `independent`, `auto` and
/// `tile` operands are supported with `device_type` information. They should
/// only be accessed by the extra provided getters. If modified, the
/// corresponding `device_type` attributes must be modified as well.
#[mlir::op(
    "acc.kernels",
    format = "(`combined` `(` `loop` `)` $combined^)? oilist(`dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` | `async` `` custom<DeviceTypeOperandsWithKeywordOnly>($asyncOperands, type($asyncOperands), $asyncOperandsDeviceType, $asyncOnly) | `firstprivate` `(` $firstprivateOperands `:` type($firstprivateOperands) `)` | `num_gangs` `(` custom<NumGangs>($numGangs, type($numGangs), $numGangsDeviceType, $numGangsSegments) `)` | `num_workers` `(` custom<DeviceTypeOperands>($numWorkers, type($numWorkers), $numWorkersDeviceType) `)` | `private` `(` $privateOperands `:` type($privateOperands) `)` | `vector_length` `(` custom<DeviceTypeOperands>($vectorLength, type($vectorLength), $vectorLengthDeviceType) `)` | `wait` `` custom<WaitClause>($waitOperands, type($waitOperands), $waitOperandsDeviceType, $waitOperandsSegments, $hasWaitDevnum, $waitOnly) | `self` `(` $selfCond `)` | `if` `(` $ifCond `)` | `reduction` `(` $reductionOperands `:` type($reductionOperands) `)`) $region attr-dict-with-keyword",
    traits(
        AttrSizedOperandSegments,
        AutomaticAllocationScope,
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
        "numGangsSegments" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "selfAttr" = C::Unit,
        "defaultAttr" = C::DialectCases(
            "acc.defaultvalue",
            Pick::OneOf(&[
                "present",
                "none"
            ])
        ),
        "combined" = C::Unit
    ),
    types(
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
        ]),
        "numGangs" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "numWorkers" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "vectorLength" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "ifCond" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "selfCond" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct KernelsOp<'a> {
    #[slot(async_operands_ty, name = "asyncOperands")]
    pub async_operands: Vec<ValueId>,
    #[slot(wait_operands_ty, name = "waitOperands")]
    pub wait_operands: Vec<ValueId>,
    #[slot(num_gangs_ty, name = "numGangs")]
    pub num_gangs: Vec<ValueId>,
    #[slot(num_workers_ty, name = "numWorkers")]
    pub num_workers: Vec<ValueId>,
    #[slot(vector_length_ty, name = "vectorLength")]
    pub vector_length: Vec<ValueId>,
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    #[slot(self_cond_ty, name = "selfCond")]
    pub self_cond: Vec<ValueId>,
    #[slot(reduction_operands_ty, name = "reductionOperands")]
    pub reduction_operands: Vec<ValueId>,
    #[slot(private_operands_ty, name = "privateOperands")]
    pub private_operands: Vec<ValueId>,
    #[slot(firstprivate_operands_ty, name = "firstprivateOperands")]
    pub firstprivate_operands: Vec<ValueId>,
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
    #[attr(name = "numGangsSegments", dense = "i32")]
    pub num_gangs_segments: Option<Attribute<'a>>,
    #[attr(name = "numGangsDeviceType")]
    pub num_gangs_device_type: Option<Attribute<'a>>,
    #[attr(name = "numWorkersDeviceType")]
    pub num_workers_device_type: Option<Attribute<'a>>,
    #[attr(name = "vectorLengthDeviceType")]
    pub vector_length_device_type: Option<Attribute<'a>>,
    #[attr(name = "selfAttr")]
    pub self_attr: bool,
    #[attr(name = "defaultAttr", dialect = "acc<defaultvalue")]
    pub default_attr: Option<Attribute<'a>>,
    pub combined: bool,
    pub region: RegionId,
    pub async_operands_ty: Vec<Type<'a>>,
    pub wait_operands_ty: Vec<Type<'a>>,
    pub num_gangs_ty: Vec<Type<'a>>,
    pub num_workers_ty: Vec<Type<'a>>,
    pub vector_length_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
    #[dtype(is = i1)]
    pub self_cond_ty: Type<'a>,
    pub reduction_operands_ty: Vec<Type<'a>>,
    pub private_operands_ty: Vec<Type<'a>>,
    pub firstprivate_operands_ty: Vec<Type<'a>>,
    pub data_clause_operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept kernels_accept_0 {
            input: r#"func.func @test_scalar_in_kernels() {
  %alloc = memref.alloca() : memref<f64>
  acc.kernels {
    %load = memref.load %alloc[] : memref<f64>
    acc.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_scalar_in_kernels() {
    %alloca = memref.alloca() : memref<f64>
    acc.kernels {
      %0 = memref.load %alloca[] : memref<f64>
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_kernels"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f64>
    "acc.kernels"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.load"(%0) : (memref<f64>) -> f64
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernels_accept_1 {
            input: r#"module {
  func.func @kernels_callee() {
    return
  }
  func.func @test_kernels_call() {
    acc.kernels {
      func.call @kernels_callee() : () -> ()
      acc.terminator
    }
    return
  }
}
"#,
            custom: r#"module {
  func.func @kernels_callee() {
    return
  }
  func.func @test_kernels_call() {
    acc.kernels {
      func.call @kernels_callee() : () -> ()
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "kernels_callee"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_kernels_call"}> ({
    "acc.kernels"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "func.call"() <{callee = @kernels_callee}> : () -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernels_accept_2 {
            input: r#"func.func private @use_f32(f32) -> ()

func.func @test_kernels_region() {
  %cst = arith.constant 3.14 : f32
  acc.kernels {
    func.call @use_f32(%cst) : (f32) -> ()
    acc.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func private @use_f32(f32)
  func.func @test_kernels_region() {
    %cst = arith.constant 3.140000e+00 : f32
    acc.kernels {
      func.call @use_f32(%cst) : (f32) -> ()
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "use_f32", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_kernels_region"}> ({
    %0 = "arith.constant"() <{value = 3.140000e+00 : f32}> : () -> f32
    "acc.kernels"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "func.call"(%0) <{callee = @use_f32}> : (f32) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernels_cover_0 {
            input: r#"func.func @test(%a: memref<10xf32>, %i : index) {
  %create = acc.create varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
  acc.kernels dataOperands(%create : memref<10xf32>) {
    %ci = memref.load %a[%i] : memref<10xf32>
    acc.terminator
  }
  return
}

// DEVICE:   %{{.*}} = memref.load %[[CREATE]][%[[I]]] : memref<10xf32>
// HOST:    %{{.*}} = memref.load %[[A]][%[[I]]] : memref<10xf32>
"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>, %arg1: index) {
    %0 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.kernels dataOperands(%0 : memref<10xf32>) {
      %1 = memref.load %arg0[%arg1] : memref<10xf32>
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
    "acc.kernels"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
      %1 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernels_cover_1 {
            input: r#"func.func @test_kernels_if(%arg0: memref<5xi32>, %cond: i1) {
  %c1_i32 = arith.constant 1 : i32
  %c1 = arith.constant 1 : index
  %c5 = arith.constant 5 : index

  %copyin = acc.copyin varPtr(%arg0 : memref<5xi32>) -> memref<5xi32>
  %create = acc.create varPtr(%arg0 : memref<5xi32>) -> memref<5xi32> {dataClause = #acc<data_clause acc_copyout>}

  acc.kernels dataOperands(%copyin, %create : memref<5xi32>, memref<5xi32>) if(%cond) {
    scf.for %i = %c1 to %c5 step %c1 {
      memref.store %c1_i32, %arg0[%i] : memref<5xi32>
    }
    acc.terminator
  }

  acc.delete accPtr(%create : memref<5xi32>)
  acc.copyout accPtr(%copyin : memref<5xi32>) to varPtr(%arg0 : memref<5xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @test_kernels_if(%arg0: memref<5xi32>, %arg1: i1) {
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    %c5 = arith.constant 5 : index
    %0 = acc.copyin varPtr(%arg0 : memref<5xi32>) -> memref<5xi32>
    %1 = acc.create varPtr(%arg0 : memref<5xi32>) -> memref<5xi32> {dataClause = #acc<data_clause acc_copyout>}
    acc.kernels dataOperands(%0, %1 : memref<5xi32>, memref<5xi32>) if(%arg1) {
      scf.for %arg2 = %c1 to %c5 step %c1 {
        memref.store %c1_i32, %arg0[%arg2] : memref<5xi32>
      }
      acc.terminator
    }
    acc.delete accPtr(%1 : memref<5xi32>)
    acc.copyout accPtr(%0 : memref<5xi32>) to varPtr(%arg0 : memref<5xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<5xi32>, i1) -> (), sym_name = "test_kernels_if"}> ({
  ^bb0(%arg0: memref<5xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 5 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<5xi32>) -> memref<5xi32>
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<5xi32>) -> memref<5xi32>
    "acc.kernels"(%arg1, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 2>}> ({
      "scf.for"(%1, %2, %1) ({
      ^bb0(%arg2: index):
        "memref.store"(%0, %arg0, %arg2) : (i32, memref<5xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : (i1, memref<5xi32>, memref<5xi32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<5xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<5xi32>, memref<5xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernels_cover_2 {
            input: r#"acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
^bb0(%arg0: memref<i64>):
  %c0_i64 = arith.constant 0 : i64
  %alloca = memref.alloca() : memref<i64>
  memref.store %c0_i64, %alloca[] : memref<i64>
  acc.yield %alloca : memref<i64>
} combiner {
^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
  %0 = memref.load %arg0[] : memref<i64>
  %1 = memref.load %arg1[] : memref<i64>
  %2 = arith.addi %0, %1 : i64
  memref.store %2, %arg0[] : memref<i64>
  acc.yield %arg0 : memref<i64>
}

func.func @acc_kernels_reduc_test(%a : memref<i64>) -> () {
  %reduction_a = acc.reduction varPtr(%a : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
  acc.kernels reduction(%reduction_a : memref<i64>) {
  }
  return
}
"#,
            custom: r#"module {
  acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
  ^bb0(%arg0: memref<i64>):
    %c0_i64 = arith.constant 0 : i64
    %alloca = memref.alloca() : memref<i64>
    memref.store %c0_i64, %alloca[] : memref<i64>
    acc.yield %alloca : memref<i64>
  } combiner {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    %0 = memref.load %arg0[] : memref<i64>
    %1 = memref.load %arg1[] : memref<i64>
    %2 = arith.addi %0, %1 : i64
    memref.store %2, %arg0[] : memref<i64>
    acc.yield %arg0 : memref<i64>
  }
  func.func @acc_kernels_reduc_test(%arg0: memref<i64>) {
    %0 = acc.reduction varPtr(%arg0 : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
    acc.kernels reduction(%0 : memref<i64>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg3: memref<i64>):
    %4 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%4, %5) : (i64, memref<i64>) -> ()
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%3, %arg1) : (i64, memref<i64>) -> ()
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_kernels_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.kernels"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernels_cover_3 {
            input: r#"func.func @kernels_unit_launch_serial_loops(%buf: memref<4xi32>) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  %c1_i32 = arith.constant 1 : i32

  %dev = acc.copyin varPtr(%buf : memref<4xi32>) -> memref<4xi32>
  acc.kernels num_gangs({%c1_i32 : i32}) num_workers(%c1_i32 : i32) vector_length(%c1_i32 : i32) dataOperands(%dev : memref<4xi32>) {
    acc.loop control(%i : index) = (%c0 : index) to (%c4 : index) step (%c1 : index) {
      %vi = arith.index_cast %i : index to i32
      memref.store %vi, %dev[%i] : memref<4xi32>
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    acc.terminator
  }
  acc.copyout accPtr(%dev : memref<4xi32>) to varPtr(%buf : memref<4xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @kernels_unit_launch_serial_loops(%arg0: memref<4xi32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %c1_i32 = arith.constant 1 : i32
    %0 = acc.copyin varPtr(%arg0 : memref<4xi32>) -> memref<4xi32>
    acc.kernels dataOperands(%0 : memref<4xi32>) num_gangs({%c1_i32 : i32}) num_workers(%c1_i32 : i32) vector_length(%c1_i32 : i32) {
      acc.loop control(%arg1 : index) = (%c0 : index) to (%c4 : index)  step (%c1 : index) {
        %1 = arith.index_cast %arg1 : index to i32
        memref.store %1, %0[%arg1] : memref<4xi32>
        acc.yield
      } attributes {independent = [#acc.device_type<none>]}
      acc.terminator
    }
    acc.copyout accPtr(%0 : memref<4xi32>) to varPtr(%arg0 : memref<4xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4xi32>) -> (), sym_name = "kernels_unit_launch_serial_loops"}> ({
  ^bb0(%arg0: memref<4xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 4 : index}> : () -> index
    %3 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %4 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<4xi32>) -> memref<4xi32>
    "acc.kernels"(%3, %3, %3, %4) <{numGangsDeviceType = [#acc.device_type<none>], numGangsSegments = array<i32: 1>, numWorkersDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 1>, vectorLengthDeviceType = [#acc.device_type<none>]}> ({
      "acc.loop"(%0, %2, %1) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg1: index):
        %5 = "arith.index_cast"(%arg1) : (index) -> i32
        "memref.store"(%5, %4, %arg1) : (i32, memref<4xi32>, index) -> ()
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : (i32, i32, i32, memref<4xi32>) -> ()
    "acc.copyout"(%4, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<4xi32>, memref<4xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernels_cover_4 {
            input: r#"func.func @acc_combined() {
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %c1 = arith.constant 1 : index

  acc.parallel combined(loop) {
    acc.loop combined(parallel) control(%arg3 : index) = (%c0 : index) to (%c10 : index) step (%c1 : index) {
      acc.yield
    } attributes {independent = [#acc.device_type<none>]}
    acc.terminator
  }

  acc.kernels combined(loop) {
    acc.loop combined(kernels) control(%arg3 : index) = (%c0 : index) to (%c10 : index) step (%c1 : index) {
      acc.yield
    } attributes {auto_ = [#acc.device_type<none>]}
    acc.terminator
  }

  acc.serial combined(loop) {
    acc.loop combined(serial) control(%arg3 : index) = (%c0 : index) to (%c10 : index) step (%c1 : index) {
      acc.yield
    } attributes {seq = [#acc.device_type<none>]}
    acc.terminator
  }

  return
}
"#,
            custom: r#"module {
  func.func @acc_combined() {
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %c1 = arith.constant 1 : index
    acc.parallel combined(loop) {
      acc.loop combined(parallel) control(%arg0 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        acc.yield
      } attributes {independent = [#acc.device_type<none>]}
      acc.terminator
    }
    acc.kernels combined(loop) {
      acc.loop combined(kernels) control(%arg0 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        acc.yield
      } attributes {auto_ = [#acc.device_type<none>]}
      acc.terminator
    }
    acc.serial combined(loop) {
      acc.loop combined(serial) control(%arg0 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        acc.yield
      } attributes {seq = [#acc.device_type<none>]}
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_combined"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 10 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    "acc.parallel"() <{combined, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "acc.loop"(%0, %1, %2) <{combined = #acc.combined_constructs<parallel_loop>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg2: index):
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "acc.kernels"() <{combined, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "acc.loop"(%0, %1, %2) <{auto_ = [#acc.device_type<none>], combined = #acc.combined_constructs<kernels_loop>, operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg1: index):
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "acc.serial"() <{combined, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "acc.loop"(%0, %1, %2) <{combined = #acc.combined_constructs<serial_loop>, operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg0: index):
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernels_cover_5 {
            input: r#"func.func @testserialop(%a: memref<10xf32>, %b: memref<10xf32>, %c: memref<10x10xf32>) -> () {
  %i64value = arith.constant 1 : i64
  %i32value = arith.constant 1 : i32
  %idxValue = arith.constant 1 : index
  acc.kernels async(%i64value: i64) {
  }
  acc.kernels async(%i32value: i32) {
  }
  acc.kernels async(%idxValue: index) {
  }
  acc.kernels wait({%i64value: i64}) {
  }
  acc.kernels wait({%i32value: i32}) {
  }
  acc.kernels wait({%idxValue: index}) {
  }
  acc.kernels wait({%i64value : i64, %i32value : i32, %idxValue : index}) {
  }
  acc.kernels {
  } attributes {defaultAttr = #acc<defaultvalue none>}
  acc.kernels {
  } attributes {defaultAttr = #acc<defaultvalue present>}
  acc.kernels async {
  }
  acc.kernels wait {
  }
  acc.kernels {
  } attributes {selfAttr}
  acc.kernels {
    acc.terminator
  } attributes {selfAttr}
  return
}
"#,
            custom: r#"module {
  func.func @testserialop(%arg0: memref<10xf32>, %arg1: memref<10xf32>, %arg2: memref<10x10xf32>) {
    %c1_i64 = arith.constant 1 : i64
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    acc.kernels async(%c1_i64 : i64) {
    }
    acc.kernels async(%c1_i32 : i32) {
    }
    acc.kernels async(%c1 : index) {
    }
    acc.kernels wait({%c1_i64 : i64}) {
    }
    acc.kernels wait({%c1_i32 : i32}) {
    }
    acc.kernels wait({%c1 : index}) {
    }
    acc.kernels wait({%c1_i64 : i64, %c1_i32 : i32, %c1 : index}) {
    }
    acc.kernels {
    } attributes {defaultAttr = #acc<defaultvalue none>}
    acc.kernels {
    } attributes {defaultAttr = #acc<defaultvalue present>}
    acc.kernels async {
    }
    acc.kernels wait {
    }
    acc.kernels {
    } attributes {selfAttr}
    acc.kernels {
      acc.terminator
    } attributes {selfAttr}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, memref<10xf32>, memref<10x10xf32>) -> (), sym_name = "testserialop"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>, %arg2: memref<10x10xf32>):
    %0 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    "acc.kernels"(%0) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : (i64) -> ()
    "acc.kernels"(%1) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : (i32) -> ()
    "acc.kernels"(%2) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : (index) -> ()
    "acc.kernels"(%0) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
    }) : (i64) -> ()
    "acc.kernels"(%1) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
    }) : (i32) -> ()
    "acc.kernels"(%2) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
    }) : (index) -> ()
    "acc.kernels"(%0, %1, %2) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 3>}> ({
    }) : (i64, i32, index) -> ()
    "acc.kernels"() <{defaultAttr = #acc<defaultvalue none>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : () -> ()
    "acc.kernels"() <{defaultAttr = #acc<defaultvalue present>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : () -> ()
    "acc.kernels"() <{asyncOnly = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : () -> ()
    "acc.kernels"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, waitOnly = [#acc.device_type<none>]}> ({
    }) : () -> ()
    "acc.kernels"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, selfAttr}> ({
    }) : () -> ()
    "acc.kernels"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, selfAttr}> ({
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernels_cover_6 {
            input: r#"// acc.kernels with private: recipe materialized to alloca inside region

acc.private.recipe @privatization_memref_i32 : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %0 = memref.alloca() : memref<i32>
  acc.yield %0 : memref<i32>
}

func.func @kpriv_(%arg0: memref<i32>, %arg1: memref<32xi32>) {
  %c1 = arith.constant 1 : index
  %c32 = arith.constant 32 : index
  %iv_alloc = memref.alloca() : memref<i32>
  %start = memref.load %arg0[] : memref<i32>
  memref.store %start, %iv_alloc[] : memref<i32>
  %copy = acc.copyin varPtr(%arg1 : memref<32xi32>) -> memref<32xi32> {dataClause = #acc<data_clause acc_copy>, implicit = true, name = "a"}
  %priv = acc.private varPtr(%iv_alloc : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32> {implicit = true, name = "s"}
  acc.kernels dataOperands(%copy : memref<32xi32>) private(%priv : memref<i32>) {
    acc.loop control(%arg2 : index) = (%c1 : index) to (%c32 : index) step (%c1 : index) {
      %iv = arith.index_cast %arg2 : index to i32
      memref.store %iv, %iv_alloc[] : memref<i32>
      %s_val = memref.load %priv[] : memref<i32>
      memref.store %s_val, %copy[%arg2] : memref<32xi32>
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
    acc.terminator
  }
  acc.copyout accPtr(%copy : memref<32xi32>) to varPtr(%arg1 : memref<32xi32>) {dataClause = #acc<data_clause acc_copy>, implicit = true, name = "a"}
  return
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  }
  func.func @kpriv_(%arg0: memref<i32>, %arg1: memref<32xi32>) {
    %c1 = arith.constant 1 : index
    %c32 = arith.constant 32 : index
    %alloca = memref.alloca() : memref<i32>
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %alloca[] : memref<i32>
    %1 = acc.copyin varPtr(%arg1 : memref<32xi32>) -> memref<32xi32> {dataClause = #acc<data_clause acc_copy>, implicit = true, name = "a"}
    %2 = acc.private varPtr(%alloca : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32> {implicit = true, name = "s"}
    acc.kernels dataOperands(%1 : memref<32xi32>) private(%2 : memref<i32>) {
      acc.loop control(%arg2 : index) = (%c1 : index) to (%c32 : index)  step (%c1 : index) {
        %3 = arith.index_cast %arg2 : index to i32
        memref.store %3, %alloca[] : memref<i32>
        %4 = memref.load %2[] : memref<i32>
        memref.store %4, %1[%arg2] : memref<32xi32>
        acc.yield
      } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
      acc.terminator
    }
    acc.copyout accPtr(%1 : memref<32xi32>) to varPtr(%arg1 : memref<32xi32>) {dataClause = #acc<data_clause acc_copy>, implicit = true, name = "a"}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg3: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<32xi32>) -> (), sym_name = "kpriv_"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<32xi32>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = 32 : index}> : () -> index
    %2 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    %3 = "memref.load"(%arg0) : (memref<i32>) -> i32
    "memref.store"(%3, %2) : (i32, memref<i32>) -> ()
    %4 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copy>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "a", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<32xi32>) -> memref<32xi32>
    %5 = "acc.private"(%2) <{dataClause = #acc<data_clause acc_private>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "s", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.kernels"(%5, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1>}> ({
      "acc.loop"(%0, %1, %0) <{inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg2: index):
        %6 = "arith.index_cast"(%arg2) : (index) -> i32
        "memref.store"(%6, %2) : (i32, memref<i32>) -> ()
        %7 = "memref.load"(%5) : (memref<i32>) -> i32
        "memref.store"(%7, %4, %arg2) : (i32, memref<32xi32>, index) -> ()
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<i32>, memref<32xi32>) -> ()
    "acc.copyout"(%4, %arg1) <{dataClause = #acc<data_clause acc_copy>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "a", operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<32xi32>, memref<32xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernels_cover_7 {
            input: r#"// Test acc.kernels with private and firstprivate operands, similar to acc.serial.

acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  %0 = memref.alloc() : memref<10xf32>
  acc.yield %0 : memref<10xf32>
} destroy {
^bb0(%arg0: memref<10xf32>):
  memref.dealloc %arg0 : memref<10xf32>
  acc.terminator
}

acc.private.recipe @privatization_memref_10_10_f32 : memref<10x10xf32> init {
^bb0(%arg0: memref<10x10xf32>):
  %1 = memref.alloc() : memref<10x10xf32>
  acc.yield %1 : memref<10x10xf32>
} destroy {
^bb0(%arg0: memref<10x10xf32>):
  memref.dealloc %arg0 : memref<10x10xf32>
  acc.terminator
}

acc.firstprivate.recipe @firstprivatization_memref_10xf32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  %2 = memref.alloca() : memref<10xf32>
  acc.yield %2 : memref<10xf32>
} copy {
^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>):
  memref.copy %arg0, %arg1 : memref<10xf32> to memref<10xf32>
  acc.terminator
} destroy {
^bb0(%arg0: memref<10xf32>):
  acc.terminator
}

func.func @testkernelspriv(%a: memref<10xf32>, %b: memref<10xf32>, %c: memref<10x10xf32>) -> () {
  %priv_a = acc.private varPtr(%a : memref<10xf32>) recipe(@privatization_memref_10_f32) -> memref<10xf32>
  %priv_c = acc.private varPtr(%c : memref<10x10xf32>) recipe(@privatization_memref_10_10_f32) -> memref<10x10xf32>
  %firstp = acc.firstprivate varPtr(%b : memref<10xf32>) varType(tensor<10xf32>) recipe(@firstprivatization_memref_10xf32) -> memref<10xf32>
  acc.kernels firstprivate(%firstp : memref<10xf32>) private(%priv_a, %priv_c : memref<10xf32>, memref<10x10xf32>) {
  }
  return
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloc = memref.alloc() : memref<10xf32>
    acc.yield %alloc : memref<10xf32>
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    memref.dealloc %arg0 : memref<10xf32>
    acc.terminator
  }
  acc.private.recipe @privatization_memref_10_10_f32 : memref<10x10xf32> init {
  ^bb0(%arg0: memref<10x10xf32>):
    %alloc = memref.alloc() : memref<10x10xf32>
    acc.yield %alloc : memref<10x10xf32>
  } destroy {
  ^bb0(%arg0: memref<10x10xf32>):
    memref.dealloc %arg0 : memref<10x10xf32>
    acc.terminator
  }
  acc.firstprivate.recipe @firstprivatization_memref_10xf32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloca = memref.alloca() : memref<10xf32>
    acc.yield %alloca : memref<10xf32>
  } copy {
  ^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>):
    memref.copy %arg0, %arg1 : memref<10xf32> to memref<10xf32>
    acc.terminator
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    acc.terminator
  }
  func.func @testkernelspriv(%arg0: memref<10xf32>, %arg1: memref<10xf32>, %arg2: memref<10x10xf32>) {
    %0 = acc.private varPtr(%arg0 : memref<10xf32>) recipe(@privatization_memref_10_f32) -> memref<10xf32>
    %1 = acc.private varPtr(%arg2 : memref<10x10xf32>) recipe(@privatization_memref_10_10_f32) -> memref<10x10xf32>
    %2 = acc.firstprivate varPtr(%arg1 : memref<10xf32>) varType(tensor<10xf32>) recipe(@firstprivatization_memref_10xf32) -> memref<10xf32>
    acc.kernels firstprivate(%2 : memref<10xf32>) private(%0, %1 : memref<10xf32>, memref<10x10xf32>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg10: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg9: memref<10xf32>):
    "memref.dealloc"(%arg9) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_10_f32", type = memref<10x10xf32>}> ({
  ^bb0(%arg8: memref<10x10xf32>):
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10x10xf32>
    "acc.yield"(%4) : (memref<10x10xf32>) -> ()
  }, {
  ^bb0(%arg7: memref<10x10xf32>):
    "memref.dealloc"(%arg7) : (memref<10x10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.firstprivate.recipe"() <{sym_name = "firstprivatization_memref_10xf32", type = memref<10xf32>}> ({
  ^bb0(%arg6: memref<10xf32>):
    %3 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%3) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg4: memref<10xf32>, %arg5: memref<10xf32>):
    "memref.copy"(%arg4, %arg5) : (memref<10xf32>, memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  ^bb0(%arg3: memref<10xf32>):
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>, memref<10xf32>, memref<10x10xf32>) -> (), sym_name = "testkernelspriv"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>, %arg2: memref<10x10xf32>):
    %0 = "acc.private"(%arg0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10_f32, structured = true, varType = f32}> : (memref<10xf32>) -> memref<10xf32>
    %1 = "acc.private"(%arg2) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10_10_f32, structured = true, varType = f32}> : (memref<10x10xf32>) -> memref<10x10xf32>
    %2 = "acc.firstprivate"(%arg1) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @firstprivatization_memref_10xf32, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.kernels"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 2, 1, 0>}> ({
    }) : (memref<10xf32>, memref<10x10xf32>, memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept kernels_cover_8 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<5xi32>, i1) -> (), sym_name = "test_kernels_if"}> ({
  ^bb0(%arg0: memref<5xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 5 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<5xi32>) -> memref<5xi32>
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<5xi32>) -> memref<5xi32>
    "acc.kernels"(%arg1, %arg1, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 2>}> ({
      "scf.for"(%1, %2, %1) ({
      ^bb0(%arg2: index):
        "memref.store"(%0, %arg0, %arg2) : (i32, memref<5xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : (i1, i1, memref<5xi32>, memref<5xi32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<5xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<5xi32>, memref<5xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_kernels_if(%arg0: memref<5xi32>, %arg1: i1) {
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    %c5 = arith.constant 5 : index
    %0 = acc.copyin varPtr(%arg0 : memref<5xi32>) -> memref<5xi32>
    %1 = acc.create varPtr(%arg0 : memref<5xi32>) -> memref<5xi32> {dataClause = #acc<data_clause acc_copyout>}
    acc.kernels dataOperands(%0, %1 : memref<5xi32>, memref<5xi32>) self(%arg1) if(%arg1) {
      scf.for %arg2 = %c1 to %c5 step %c1 {
        memref.store %c1_i32, %arg0[%arg2] : memref<5xi32>
      }
      acc.terminator
    }
    acc.delete accPtr(%1 : memref<5xi32>)
    acc.copyout accPtr(%0 : memref<5xi32>) to varPtr(%arg0 : memref<5xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<5xi32>, i1) -> (), sym_name = "test_kernels_if"}> ({
  ^bb0(%arg0: memref<5xi32>, %arg1: i1):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 5 : index}> : () -> index
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<5xi32>) -> memref<5xi32>
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<5xi32>) -> memref<5xi32>
    "acc.kernels"(%arg1, %arg1, %3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 2>}> ({
      "scf.for"(%1, %2, %1) ({
      ^bb0(%arg2: index):
        "memref.store"(%0, %arg0, %arg2) : (i32, memref<5xi32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : (i1, i1, memref<5xi32>, memref<5xi32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<5xi32>) -> ()
    "acc.copyout"(%3, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<5xi32>, memref<5xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
