#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.parallel`: parallel construct
///
/// The "acc.parallel" operation represents a parallel construct block. It has
/// one region to be executed in parallel on the current device.
///
/// Example:
///
/// ```mlir
/// acc.parallel num_gangs(%c10) num_workers(%c10)
///     private(%c : memref<10xf32>) {
///   // parallel region
/// }
/// ```
///
/// `async`, `wait`, `num_gangs`, `num_workers` and `vector_length` operands are
/// supported with `device_type` information. They should only be accessed by
/// the extra provided getters. If modified, the corresponding `device_type`
/// attributes must be modified as well.
#[mlir::op("acc.parallel", format = "( `combined` `(` `loop` `)` $combined^)? oilist( `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` | `async` `` custom<DeviceTypeOperandsWithKeywordOnly>($asyncOperands, type($asyncOperands), $asyncOperandsDeviceType, $asyncOnly) | `firstprivate` `(` $firstprivateOperands `:` type($firstprivateOperands) `)` | `num_gangs` `(` custom<NumGangs>($numGangs, type($numGangs), $numGangsDeviceType, $numGangsSegments) `)` | `num_workers` `(` custom<DeviceTypeOperands>($numWorkers, type($numWorkers), $numWorkersDeviceType) `)` | `private` `(` $privateOperands `:` type($privateOperands) `)` | `vector_length` `(` custom<DeviceTypeOperands>($vectorLength, type($vectorLength), $vectorLengthDeviceType) `)` | `wait` `` custom<WaitClause>($waitOperands, type($waitOperands), $waitOperandsDeviceType, $waitOperandsSegments, $hasWaitDevnum, $waitOnly) | `self` `(` $selfCond `)` | `if` `(` $ifCond `)` | `reduction` `(` $reductionOperands `:` type($reductionOperands) `)` ) $region attr-dict-with-keyword", traits(AttrSizedOperandSegments, AutomaticAllocationScope, HasRecursiveMemoryEffects), effects(write(op, resource = "ConstructResource"), read(op, resource = "CurrentDeviceIdResource")), ods("waitOperandsSegments" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "numGangsSegments" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "selfAttr" = C::Unit, "defaultAttr" = C::DialectCases("acc.defaultvalue", Pick::OneOf(&["present", "none"])), "combined" = C::Unit), types("asyncOperands" = Tp::Or(&[Tp::Int(None, None), Tp::Index]), "waitOperands" = Tp::Or(&[Tp::Int(None, None), Tp::Index]), "numGangs" = Tp::Or(&[Tp::Int(None, None), Tp::Index]), "numWorkers" = Tp::Or(&[Tp::Int(None, None), Tp::Index]), "vectorLength" = Tp::Or(&[Tp::Int(None, None), Tp::Index]), "ifCond" = Tp::Int(Some(1), Some(Sign::Signless)), "selfCond" = Tp::Int(Some(1), Some(Sign::Signless))))]
pub struct ParallelOp<'a> {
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
        accept parallel_accept_0 {
            input: r#"func.func @test_scalar_in_parallel() {
  %alloc = memref.alloca() : memref<f32>
  acc.parallel {
    %load = memref.load %alloc[] : memref<f32>
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_scalar_in_parallel() {
    %alloca = memref.alloca() : memref<f32>
    acc.parallel {
      %0 = memref.load %alloca[] : memref<f32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_parallel"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_accept_1 {
            input: r#"func.func private @use_i32(i32) -> ()

func.func @test_parallel_region() {
  %c42 = arith.constant 42 : i32
  acc.parallel {
    func.call @use_i32(%c42) : (i32) -> ()
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func private @use_i32(i32)
  func.func @test_parallel_region() {
    %c42_i32 = arith.constant 42 : i32
    acc.parallel {
      func.call @use_i32(%c42_i32) : (i32) -> ()
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "use_i32", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_parallel_region"}> ({
    %0 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "func.call"(%0) <{callee = @use_i32}> : (i32) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_accept_2 {
            input: r#"func.func @test_array_in_parallel() {
  %alloc = memref.alloca() : memref<10xf32>
  acc.parallel {
    %c0 = arith.constant 0 : index
    %load = memref.load %alloc[%c0] : memref<10xf32>
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_array_in_parallel() {
    %alloca = memref.alloca() : memref<10xf32>
    acc.parallel {
      %c0 = arith.constant 0 : index
      %0 = memref.load %alloca[%c0] : memref<10xf32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_array_in_parallel"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "arith.constant"() <{value = 0 : index}> : () -> index
      %2 = "memref.load"(%0, %1) : (memref<10xf32>, index) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_0 {
            input: r#"func.func @acc_num_gangs() {
  %c2 = arith.constant 2 : i32
  %c1 = arith.constant 1 : i32
  acc.parallel num_gangs({%c2 : i32} [#acc.device_type<default>], {%c1 : i32, %c1 : i32, %c1 : i32} [#acc.device_type<nvidia>]) {
  }

  return
}
"#,
            custom: r#"module {
  func.func @acc_num_gangs() {
    %c2_i32 = arith.constant 2 : i32
    %c1_i32 = arith.constant 1 : i32
    acc.parallel num_gangs({%c2_i32 : i32} [#acc.device_type<default>], {%c1_i32 : i32, %c1_i32 : i32, %c1_i32 : i32} [#acc.device_type<nvidia>]) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_num_gangs"}> ({
    %0 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    "acc.parallel"(%0, %1, %1, %1) <{numGangsDeviceType = [#acc.device_type<default>, #acc.device_type<nvidia>], numGangsSegments = array<i32: 1, 3>, operandSegmentSizes = array<i32: 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : (i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_1 {
            input: r#"func.func @parallel_plain_wait_no_devnum(%buf: memref<1xi32>) {
  %wait_queue = arith.constant 1 : i32
  %dev = acc.copyin varPtr(%buf : memref<1xi32>) -> memref<1xi32>
  acc.parallel wait({%wait_queue : i32} [#acc.device_type<none>])
      dataOperands(%dev : memref<1xi32>) {
    acc.yield
  }
  acc.copyout accPtr(%dev : memref<1xi32>) to varPtr(%buf : memref<1xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @parallel_plain_wait_no_devnum(%arg0: memref<1xi32>) {
    %c1_i32 = arith.constant 1 : i32
    %0 = acc.copyin varPtr(%arg0 : memref<1xi32>) -> memref<1xi32>
    acc.parallel dataOperands(%0 : memref<1xi32>) wait({%c1_i32 : i32}) {
      acc.yield
    }
    acc.copyout accPtr(%0 : memref<1xi32>) to varPtr(%arg0 : memref<1xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi32>) -> (), sym_name = "parallel_plain_wait_no_devnum"}> ({
  ^bb0(%arg0: memref<1xi32>):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>) -> memref<1xi32>
    "acc.parallel"(%0, %1) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
      "acc.yield"() : () -> ()
    }) : (i32, memref<1xi32>) -> ()
    "acc.copyout"(%1, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>, memref<1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_2 {
            input: r#"func.func @test_parallel_if_atomic_capture(%x: memref<i32>, %v: memref<i32>, %cond: i1) {
  %c1_i32 = arith.constant 1 : i32
  acc.parallel if(%cond) {
    acc.atomic.capture {
      acc.atomic.update %x : memref<i32> {
      ^bb0(%arg: i32):
        %r = arith.addi %arg, %c1_i32 : i32
        acc.yield %r : i32
      }
      acc.atomic.read %v = %x : memref<i32>, memref<i32>, i32
    }
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_parallel_if_atomic_capture(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: i1) {
    %c1_i32 = arith.constant 1 : i32
    acc.parallel if(%arg2) {
      acc.atomic.capture {
        acc.atomic.update %arg0 : memref<i32> {
        ^bb0(%arg3: i32):
          %0 = arith.addi %arg3, %c1_i32 : i32
          acc.yield %0 : i32
        }
        acc.atomic.read %arg1 = %arg0 : memref<i32>, memref<i32>, i32
      }
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>, i1) -> (), sym_name = "test_parallel_if_atomic_capture"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    "acc.parallel"(%arg2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0>}> ({
      "acc.atomic.capture"() ({
        "acc.atomic.update"(%arg0) ({
        ^bb0(%arg3: i32):
          %1 = "arith.addi"(%arg3, %0) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
          "acc.yield"(%1) : (i32) -> ()
        }) : (memref<i32>) -> ()
        "acc.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
        "acc.terminator"() : () -> ()
      }) : () -> ()
      "acc.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_3 {
            input: r#"func.func @parallel_fallback_none_async_wait(%buf: memref<1xi32>) {
  %async_none = arith.constant 2 : i32
  %wait_none = arith.constant 1 : i32
  %dev = acc.copyin varPtr(%buf : memref<1xi32>) -> memref<1xi32>
  acc.parallel
      async(%async_none : i32 [#acc.device_type<none>])
      wait({%wait_none : i32} [#acc.device_type<none>])
      dataOperands(%dev : memref<1xi32>) {
    acc.yield
  }
  acc.copyout accPtr(%dev : memref<1xi32>) to varPtr(%buf : memref<1xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @parallel_fallback_none_async_wait(%arg0: memref<1xi32>) {
    %c2_i32 = arith.constant 2 : i32
    %c1_i32 = arith.constant 1 : i32
    %0 = acc.copyin varPtr(%arg0 : memref<1xi32>) -> memref<1xi32>
    acc.parallel dataOperands(%0 : memref<1xi32>) async(%c2_i32 : i32) wait({%c1_i32 : i32}) {
      acc.yield
    }
    acc.copyout accPtr(%0 : memref<1xi32>) to varPtr(%arg0 : memref<1xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi32>) -> (), sym_name = "parallel_fallback_none_async_wait"}> ({
  ^bb0(%arg0: memref<1xi32>):
    %0 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>) -> memref<1xi32>
    "acc.parallel"(%0, %1, %2) <{asyncOperandsDeviceType = [#acc.device_type<none>], hasWaitDevnum = [false], operandSegmentSizes = array<i32: 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
      "acc.yield"() : () -> ()
    }) : (i32, i32, memref<1xi32>) -> ()
    "acc.copyout"(%2, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>, memref<1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_parallel"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, combined = unit}> ({
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_scalar_in_parallel() {
    %alloca = memref.alloca() : memref<f32>
    acc.parallel combined(loop) {
      %0 = memref.load %alloca[] : memref<f32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_parallel"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "acc.parallel"() <{combined, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_parallel"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, selfAttr = unit}> ({
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_scalar_in_parallel() {
    %alloca = memref.alloca() : memref<f32>
    acc.parallel {
      %0 = memref.load %alloca[] : memref<f32>
      acc.yield
    } attributes {selfAttr}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_parallel"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, selfAttr}> ({
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_parallel"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, asyncOnly = []}> ({
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_scalar_in_parallel() {
    %alloca = memref.alloca() : memref<f32>
    acc.parallel async() {
      %0 = memref.load %alloca[] : memref<f32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_parallel"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "acc.parallel"() <{asyncOnly = [], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_7 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_parallel"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, numWorkersDeviceType = []}> ({
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_scalar_in_parallel() {
    %alloca = memref.alloca() : memref<f32>
    acc.parallel num_workers() {
      %0 = memref.load %alloca[] : memref<f32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_parallel"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "acc.parallel"() <{numWorkersDeviceType = [], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_8 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_parallel"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, vectorLengthDeviceType = []}> ({
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_scalar_in_parallel() {
    %alloca = memref.alloca() : memref<f32>
    acc.parallel vector_length() {
      %0 = memref.load %alloca[] : memref<f32>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_parallel"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, vectorLengthDeviceType = []}> ({
      %1 = "memref.load"(%0) : (memref<f32>) -> f32
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_9 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>, i1) -> (), sym_name = "test_parallel_if_atomic_capture"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    "acc.parallel"(%arg2, %arg2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0>}> ({
      "acc.atomic.capture"() ({
        "acc.atomic.update"(%arg0) ({
        ^bb0(%arg3: i32):
          %1 = "arith.addi"(%arg3, %0) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
          "acc.yield"(%1) : (i32) -> ()
        }) : (memref<i32>) -> ()
        "acc.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
        "acc.terminator"() : () -> ()
      }) : () -> ()
      "acc.yield"() : () -> ()
    }) : (i1, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @test_parallel_if_atomic_capture(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: i1) {
    %c1_i32 = arith.constant 1 : i32
    acc.parallel self(%arg2) if(%arg2) {
      acc.atomic.capture {
        acc.atomic.update %arg0 : memref<i32> {
        ^bb0(%arg3: i32):
          %0 = arith.addi %arg3, %c1_i32 : i32
          acc.yield %0 : i32
        }
        acc.atomic.read %arg1 = %arg0 : memref<i32>, memref<i32>, i32
      }
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>, i1) -> (), sym_name = "test_parallel_if_atomic_capture"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: i1):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    "acc.parallel"(%arg2, %arg2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0>}> ({
      "acc.atomic.capture"() ({
        "acc.atomic.update"(%arg0) ({
        ^bb0(%arg3: i32):
          %1 = "arith.addi"(%arg3, %0) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
          "acc.yield"(%1) : (i32) -> ()
        }) : (memref<i32>) -> ()
        "acc.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
        "acc.terminator"() : () -> ()
      }) : () -> ()
      "acc.yield"() : () -> ()
    }) : (i1, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify parallel_cover_10 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi32>) -> (), sym_name = "parallel_plain_wait_no_devnum"}> ({
  ^bb0(%arg0: memref<1xi32>):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>) -> memref<1xi32>
    "acc.parallel"(%0, %arg0, %1) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
      "acc.yield"() : () -> ()
    }) : (i32, memref<1xi32>, memref<1xi32>) -> ()
    "acc.copyout"(%1, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>, memref<1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"PLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x0000000104f81d74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x0000000104f7f3f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x0000000104f82850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  mlir-opt                 0x000000010810f574 llvm::LogicalResult checkPrivateOperands<mlir::acc::FirstprivateOp, mlir::acc::FirstprivateRecipeOp>(mlir::Operation*, mlir::ValueRange const&, llvm::StringRef) + 104
5  mlir-opt                 0x000000010a713608 mlir::acc::ParallelOp::verify() + 136
6  mlir-opt                 0x000000010827e920 mlir::RegisteredOperationName::Model<mlir::acc::ParallelOp>::verifyInvariants(mlir::Operation*) + 132
7  mlir-opt                 0x0000000109ad79c4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 2864
8  mlir-opt                 0x0000000109ad7bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
9  mlir-opt                 0x0000000109ad7bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
10 mlir-opt                 0x0000000109ad6e80 mlir::verify(mlir::Operation*, bool) + 68
11 mlir-opt                 0x00000001099ea518 mlir::parseAsmSourceFile(llvm::SourceMgr const&, mlir::Block*, mlir::ParserConfig const&, mlir::AsmParserState*, mlir::AsmParserCodeCompleteContext*) + 3116
12 mlir-opt                 0x00000001099beef0 mlir::parseSourceFile(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::Block*, mlir::ParserConfig const&, mlir::LocationAttr*) + 272
13 mlir-opt                 0x0000000104fe02e8 mlir::parseSourceFileForTool(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::ParserConfig const&, bool) + 100
14 mlir-opt                 0x0000000104fdf75c performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 400
15 mlir-opt                 0x0000000104fdf538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
16 mlir-opt                 0x0000000109ae4d44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
17 mlir-opt                 0x0000000104fd8ae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
18 mlir-opt                 0x0000000104fd8fc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
19 mlir-opt                 0x0000000104fd9234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
20 mlir-opt                 0x0000000104c8d970 main + 160
21 dyld                     0x00000001893944e4 start + 6992"#,
        }
        reject_verify parallel_cover_11 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi32>) -> (), sym_name = "parallel_plain_wait_no_devnum"}> ({
  ^bb0(%arg0: memref<1xi32>):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>) -> memref<1xi32>
    "acc.parallel"(%0, %arg0, %1) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 1>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
      "acc.yield"() : () -> ()
    }) : (i32, memref<1xi32>, memref<1xi32>) -> ()
    "acc.copyout"(%1, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>, memref<1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.parallel' op operand #1 must be variadic of integer or index, but got 'memref<1xi32>'"#,
        }
        reject_verify parallel_cover_12 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi32>) -> (), sym_name = "parallel_plain_wait_no_devnum"}> ({
  ^bb0(%arg0: memref<1xi32>):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>) -> memref<1xi32>
    "acc.parallel"(%0, %arg0, %1) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 0, 1, 0, 1>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
      "acc.yield"() : () -> ()
    }) : (i32, memref<1xi32>, memref<1xi32>) -> ()
    "acc.copyout"(%1, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>, memref<1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"PLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x00000001027bdd74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x00000001027bb3f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x00000001027be850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  mlir-opt                 0x000000010594b124 llvm::LogicalResult checkPrivateOperands<mlir::acc::PrivateOp, mlir::acc::PrivateRecipeOp>(mlir::Operation*, mlir::ValueRange const&, llvm::StringRef) + 104
5  mlir-opt                 0x0000000107f4f5cc mlir::acc::ParallelOp::verify() + 76
6  mlir-opt                 0x0000000105aba920 mlir::RegisteredOperationName::Model<mlir::acc::ParallelOp>::verifyInvariants(mlir::Operation*) + 132
7  mlir-opt                 0x00000001073139c4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 2864
8  mlir-opt                 0x0000000107313bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
9  mlir-opt                 0x0000000107313bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
10 mlir-opt                 0x0000000107312e80 mlir::verify(mlir::Operation*, bool) + 68
11 mlir-opt                 0x0000000107226518 mlir::parseAsmSourceFile(llvm::SourceMgr const&, mlir::Block*, mlir::ParserConfig const&, mlir::AsmParserState*, mlir::AsmParserCodeCompleteContext*) + 3116
12 mlir-opt                 0x00000001071faef0 mlir::parseSourceFile(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::Block*, mlir::ParserConfig const&, mlir::LocationAttr*) + 272
13 mlir-opt                 0x000000010281c2e8 mlir::parseSourceFileForTool(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::ParserConfig const&, bool) + 100
14 mlir-opt                 0x000000010281b75c performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 400
15 mlir-opt                 0x000000010281b538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
16 mlir-opt                 0x0000000107320d44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
17 mlir-opt                 0x0000000102814ae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
18 mlir-opt                 0x0000000102814fc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
19 mlir-opt                 0x0000000102815234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
20 mlir-opt                 0x00000001024c9970 main + 160
21 dyld                     0x00000001893944e4 start + 6992"#,
        }
        reject_verify parallel_cover_13 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi32>) -> (), sym_name = "parallel_plain_wait_no_devnum"}> ({
  ^bb0(%arg0: memref<1xi32>):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>) -> memref<1xi32>
    "acc.parallel"(%0, %arg0, %1) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
      "acc.yield"() : () -> ()
    }) : (i32, memref<1xi32>, memref<1xi32>) -> ()
    "acc.copyout"(%1, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>, memref<1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"PLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x000000010505dd74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x000000010505b3f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x000000010505e850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  mlir-opt                 0x00000001081eb9c4 llvm::LogicalResult checkPrivateOperands<mlir::acc::ReductionOp, mlir::acc::ReductionRecipeOp>(mlir::Operation*, mlir::ValueRange const&, llvm::StringRef) + 104
5  mlir-opt                 0x000000010a7ef65c mlir::acc::ParallelOp::verify() + 220
6  mlir-opt                 0x000000010835a920 mlir::RegisteredOperationName::Model<mlir::acc::ParallelOp>::verifyInvariants(mlir::Operation*) + 132
7  mlir-opt                 0x0000000109bb39c4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 2864
8  mlir-opt                 0x0000000109bb3bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
9  mlir-opt                 0x0000000109bb3bb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
10 mlir-opt                 0x0000000109bb2e80 mlir::verify(mlir::Operation*, bool) + 68
11 mlir-opt                 0x0000000109ac6518 mlir::parseAsmSourceFile(llvm::SourceMgr const&, mlir::Block*, mlir::ParserConfig const&, mlir::AsmParserState*, mlir::AsmParserCodeCompleteContext*) + 3116
12 mlir-opt                 0x0000000109a9aef0 mlir::parseSourceFile(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::Block*, mlir::ParserConfig const&, mlir::LocationAttr*) + 272
13 mlir-opt                 0x00000001050bc2e8 mlir::parseSourceFileForTool(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::ParserConfig const&, bool) + 100
14 mlir-opt                 0x00000001050bb75c performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 400
15 mlir-opt                 0x00000001050bb538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
16 mlir-opt                 0x0000000109bc0d44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
17 mlir-opt                 0x00000001050b4ae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
18 mlir-opt                 0x00000001050b4fc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
19 mlir-opt                 0x00000001050b5234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
20 mlir-opt                 0x0000000104d69970 main + 160
21 dyld                     0x00000001893944e4 start + 6992"#,
        }
        reject_verify parallel_cover_14 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi32>) -> (), sym_name = "parallel_plain_wait_no_devnum"}> ({
  ^bb0(%arg0: memref<1xi32>):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>) -> memref<1xi32>
    "acc.parallel"(%0, %arg0, %1) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
      "acc.yield"() : () -> ()
    }) : (i32, memref<1xi32>, memref<1xi32>) -> ()
    "acc.copyout"(%1, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>, memref<1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.parallel' op operand #1 must be variadic of integer or index, but got 'memref<1xi32>'"#,
        }
    }
}
