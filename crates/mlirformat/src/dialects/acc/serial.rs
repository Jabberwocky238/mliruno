#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.serial`: serial construct
///
/// The "acc.serial" operation represents a serial construct block. It has
/// one region to be executed in serial on the current device.
///
/// Example:
///
/// ```mlir
/// acc.serial private(%c : memref<10xf32>) {
///   // serial region
/// }
/// ```
///
/// `async` and `wait` operands are supported with `device_type` information.
/// They should only be accessed by the extra provided getters. If modified,
/// the corresponding `device_type` attributes must be modified as well.
#[mlir::op("acc.serial", format = "( `combined` `(` `loop` `)` $combined^)? oilist( `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` | `async` `` custom<DeviceTypeOperandsWithKeywordOnly>($asyncOperands, type($asyncOperands), $asyncOperandsDeviceType, $asyncOnly) | `firstprivate` `(` $firstprivateOperands `:` type($firstprivateOperands) `)` | `private` `(` $privateOperands `:` type($privateOperands) `)` | `wait` `` custom<WaitClause>($waitOperands, type($waitOperands), $waitOperandsDeviceType, $waitOperandsSegments, $hasWaitDevnum, $waitOnly) | `self` `(` $selfCond `)` | `if` `(` $ifCond `)` | `reduction` `(` $reductionOperands `:` type($reductionOperands) `)` ) $region attr-dict-with-keyword", traits(AttrSizedOperandSegments, AutomaticAllocationScope, HasRecursiveMemoryEffects), effects(write(op, resource = "ConstructResource"), read(op, resource = "CurrentDeviceIdResource")), ods("waitOperandsSegments" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "selfAttr" = C::Unit, "defaultAttr" = C::DialectCases("acc.defaultvalue", Pick::OneOf(&["present", "none"])), "combined" = C::Unit))]
pub struct SerialOp<'a> {
    #[slot(async_operands_ty, name = "asyncOperands")]
    pub async_operands: Vec<ValueId>,
    #[slot(wait_operands_ty, name = "waitOperands")]
    pub wait_operands: Vec<ValueId>,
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
    #[attr(name = "selfAttr")]
    pub self_attr: bool,
    #[attr(name = "defaultAttr", dialect = "acc<defaultvalue")]
    pub default_attr: Option<Attribute<'a>>,
    pub combined: bool,
    pub region: RegionId,
    pub async_operands_ty: Vec<Type<'a>>,
    pub wait_operands_ty: Vec<Type<'a>>,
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
        accept serial_accept_0 {
            input: r#"func.func @no_crash_acc_serial_empty_region() {
  acc.serial {
  }
  return
}
"#,
            custom: r#"module {
  func.func @no_crash_acc_serial_empty_region() {
    acc.serial {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "no_crash_acc_serial_empty_region"}> ({
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept serial_accept_1 {
            input: r#"func.func @test_scalar_in_serial() {
  %alloc = memref.alloca() : memref<i64>
  acc.serial {
    %load = memref.load %alloc[] : memref<i64>
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_scalar_in_serial() {
    %alloca = memref.alloca() : memref<i64>
    acc.serial {
      %0 = memref.load %alloca[] : memref<i64>
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_scalar_in_serial"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.load"(%0) : (memref<i64>) -> i64
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept serial_accept_2 {
            input: r#"module {
  func.func @test_indirect_in_serial(%callee: () -> ()) {
    acc.serial {
      func.call_indirect %callee() : () -> ()
      acc.yield
    }
    return
  }
}
"#,
            custom: r#"module {
  func.func @test_indirect_in_serial(%arg0: () -> ()) {
    acc.serial {
      func.call_indirect %arg0() : () -> ()
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (() -> ()) -> (), sym_name = "test_indirect_in_serial"}> ({
  ^bb0(%arg0: () -> ()):
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "func.call_indirect"(%arg0) : (() -> ()) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
