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
#[mlir::op("acc.kernels", format = "( `combined` `(` `loop` `)` $combined^)? oilist( `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` | `async` `` custom<DeviceTypeOperandsWithKeywordOnly>($asyncOperands, type($asyncOperands), $asyncOperandsDeviceType, $asyncOnly) | `firstprivate` `(` $firstprivateOperands `:` type($firstprivateOperands) `)` | `num_gangs` `(` custom<NumGangs>($numGangs, type($numGangs), $numGangsDeviceType, $numGangsSegments) `)` | `num_workers` `(` custom<DeviceTypeOperands>($numWorkers, type($numWorkers), $numWorkersDeviceType) `)` | `private` `(` $privateOperands `:` type($privateOperands) `)` | `vector_length` `(` custom<DeviceTypeOperands>($vectorLength, type($vectorLength), $vectorLengthDeviceType) `)` | `wait` `` custom<WaitClause>($waitOperands, type($waitOperands), $waitOperandsDeviceType, $waitOperandsSegments, $hasWaitDevnum, $waitOnly) | `self` `(` $selfCond `)` | `if` `(` $ifCond `)` | `reduction` `(` $reductionOperands `:` type($reductionOperands) `)` ) $region attr-dict-with-keyword", traits(AttrSizedOperandSegments, AutomaticAllocationScope, HasRecursiveMemoryEffects), effects(write(op, resource = "ConstructResource"), read(op, resource = "CurrentDeviceIdResource")), ods("waitOperandsSegments" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "numGangsSegments" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "selfAttr" = C::Unit, "defaultAttr" = C::DialectCases("acc.defaultvalue", Pick::OneOf(&["present", "none"])), "combined" = C::Unit))]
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
    }
}
