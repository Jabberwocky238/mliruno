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
#[mlir::op(
    "acc.serial",
    format = "(`combined` `(` `loop` `)` $combined^)? oilist(`dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` | `async` `` custom<DeviceTypeOperandsWithKeywordOnly>($asyncOperands, type($asyncOperands), $asyncOperandsDeviceType, $asyncOnly) | `firstprivate` `(` $firstprivateOperands `:` type($firstprivateOperands) `)` | `private` `(` $privateOperands `:` type($privateOperands) `)` | `wait` `` custom<WaitClause>($waitOperands, type($waitOperands), $waitOperandsDeviceType, $waitOperandsSegments, $hasWaitDevnum, $waitOnly) | `self` `(` $selfCond `)` | `if` `(` $ifCond `)` | `reduction` `(` $reductionOperands `:` type($reductionOperands) `)`) $region attr-dict-with-keyword",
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
        accept serial_cover_0 {
            input: r#"func.func @serial_fallback_none_wait(%buf: memref<1xi32>) {
  %wait_none = arith.constant 7 : i32
  %dev = acc.copyin varPtr(%buf : memref<1xi32>) -> memref<1xi32>
  acc.serial wait({%wait_none : i32} [#acc.device_type<none>])
      dataOperands(%dev : memref<1xi32>) {
    acc.yield
  }
  acc.copyout accPtr(%dev : memref<1xi32>) to varPtr(%buf : memref<1xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @serial_fallback_none_wait(%arg0: memref<1xi32>) {
    %c7_i32 = arith.constant 7 : i32
    %0 = acc.copyin varPtr(%arg0 : memref<1xi32>) -> memref<1xi32>
    acc.serial dataOperands(%0 : memref<1xi32>) wait({%c7_i32 : i32}) {
      acc.yield
    }
    acc.copyout accPtr(%0 : memref<1xi32>) to varPtr(%arg0 : memref<1xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi32>) -> (), sym_name = "serial_fallback_none_wait"}> ({
  ^bb0(%arg0: memref<1xi32>):
    %0 = "arith.constant"() <{value = 7 : i32}> : () -> i32
    %1 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>) -> memref<1xi32>
    "acc.serial"(%0, %1) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 1>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
      "acc.yield"() : () -> ()
    }) : (i32, memref<1xi32>) -> ()
    "acc.copyout"(%1, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>, memref<1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept serial_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "no_crash_acc_serial_empty_region"}> ({
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>, combined = unit}> ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @no_crash_acc_serial_empty_region() {
    acc.serial combined(loop) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "no_crash_acc_serial_empty_region"}> ({
    "acc.serial"() <{combined, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept serial_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "no_crash_acc_serial_empty_region"}> ({
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>, selfAttr = unit}> ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @no_crash_acc_serial_empty_region() {
    acc.serial {
    } attributes {selfAttr}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "no_crash_acc_serial_empty_region"}> ({
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>, selfAttr}> ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify serial_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi32>) -> (), sym_name = "serial_fallback_none_wait"}> ({
  ^bb0(%arg0: memref<1xi32>):
    %0 = "arith.constant"() <{value = 7 : i32}> : () -> i32
    %1 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>) -> memref<1xi32>
    "acc.serial"(%arg0, %0, %1) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 1, 1, 0, 0, 0, 0, 0, 1>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
      "acc.yield"() : () -> ()
    }) : (memref<1xi32>, i32, memref<1xi32>) -> ()
    "acc.copyout"(%1, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>, memref<1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.serial' op operand #0 must be variadic of integer or index, but got 'memref<1xi32>'"#,
        }
        reject_verify serial_cover_7 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi32>) -> (), sym_name = "serial_fallback_none_wait"}> ({
  ^bb0(%arg0: memref<1xi32>):
    %0 = "arith.constant"() <{value = 7 : i32}> : () -> i32
    %1 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>) -> memref<1xi32>
    "acc.serial"(%0, %arg0, %1) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 1, 0, 0, 0, 0, 1>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
      "acc.yield"() : () -> ()
    }) : (i32, memref<1xi32>, memref<1xi32>) -> ()
    "acc.copyout"(%1, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>, memref<1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.serial' op operand #1 must be 1-bit signless integer, but got 'memref<1xi32>'"#,
        }
        reject_verify serial_cover_10 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi32>) -> (), sym_name = "serial_fallback_none_wait"}> ({
  ^bb0(%arg0: memref<1xi32>):
    %0 = "arith.constant"() <{value = 7 : i32}> : () -> i32
    %1 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>) -> memref<1xi32>
    "acc.serial"(%0, %arg0, %1) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 1, 0, 0, 0, 1>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
      "acc.yield"() : () -> ()
    }) : (i32, memref<1xi32>, memref<1xi32>) -> ()
    "acc.copyout"(%1, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<1xi32>, memref<1xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.serial' op operand #1 must be 1-bit signless integer, but got 'memref<1xi32>'"#,
        }
        accept serial_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "no_crash_acc_serial_empty_region"}> ({
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>, asyncOnly = [#acc.device_type<none>]}> ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @no_crash_acc_serial_empty_region() {
    acc.serial async {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "no_crash_acc_serial_empty_region"}> ({
    "acc.serial"() <{asyncOnly = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept serial_cover_4 {
            input: r#"acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  acc.terminator
}
func.func @test(%a: memref<10xf32>) {
  %lb = arith.constant 0 : index
  %st = arith.constant 1 : index
  %c10 = arith.constant 10 : index
  %p1 = acc.private varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) recipe(@privatization_memref_10_f32) -> memref<10xf32>
  acc.serial private(%p1 : memref<10xf32>) {
    acc.loop control(%i : index) = (%lb : index) to (%c10 : index) step (%st : index) {
      acc.yield
    } attributes {seq = [#acc.device_type<none>]}
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    acc.terminator
  }
  func.func @test(%arg0: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %0 = acc.private varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) recipe(@privatization_memref_10_f32) -> memref<10xf32>
    acc.serial private(%0 : memref<10xf32>) {
      acc.loop control(%arg1 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        acc.yield
      } attributes {seq = [#acc.device_type<none>]}
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg2: memref<10xf32>):
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "acc.private"(%arg0) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10_f32, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      "acc.loop"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg1: index):
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept serial_cover_6 {
            input: r#"acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  %0 = memref.alloc() : memref<10xf32>
  acc.yield %0 : memref<10xf32>
} destroy {
^bb0(%arg0: memref<10xf32>):
  acc.terminator
}
acc.private.recipe @privatization_memref_10_10_f32 : memref<10x10xf32> init {
^bb0(%arg0: memref<10x10xf32>):
  acc.terminator
}
acc.firstprivate.recipe @firstprivatization_memref_20xf32 : memref<20xf32> init {
^bb0(%arg0: memref<20xf32>):
  %0 = memref.alloc() : memref<20xf32>
  acc.yield %0 : memref<20xf32>
} copy {
^bb0(%arg0: memref<20xf32>, %arg1: memref<20xf32>):
  acc.terminator
}
acc.firstprivate.recipe @firstprivatization_memref_10xf32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  %0 = memref.alloc() : memref<10xf32>
  acc.yield %0 : memref<10xf32>
} copy {
^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>):
  acc.terminator
} destroy {
^bb0(%arg0: memref<10xf32>):
  acc.terminator
}
func.func @testserialop(%a: memref<10xf32>, %b: memref<10xf32>, %c: memref<10x10xf32>) -> () {
  %i64value = arith.constant 1 : i64
  %i32value = arith.constant 1 : i32
  %idxValue = arith.constant 1 : index
  acc.serial async(%i64value: i64) {
  }
  acc.serial async(%i32value: i32) {
  }
  acc.serial async(%idxValue: index) {
  }
  acc.serial wait({%i64value: i64}) {
  }
  acc.serial async {
  }
  acc.serial wait {
  }
  acc.serial {
  } attributes {selfAttr}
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
    acc.terminator
  }
  acc.private.recipe @privatization_memref_10_10_f32 : memref<10x10xf32> init {
  ^bb0(%arg0: memref<10x10xf32>):
    acc.terminator
  }
  acc.firstprivate.recipe @firstprivatization_memref_20xf32 : memref<20xf32> init {
  ^bb0(%arg0: memref<20xf32>):
    %alloc = memref.alloc() : memref<20xf32>
    acc.yield %alloc : memref<20xf32>
  } copy {
  ^bb0(%arg0: memref<20xf32>, %arg1: memref<20xf32>):
    acc.terminator
  }
  acc.firstprivate.recipe @firstprivatization_memref_10xf32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloc = memref.alloc() : memref<10xf32>
    acc.yield %alloc : memref<10xf32>
  } copy {
  ^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>):
    acc.terminator
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    acc.terminator
  }
  func.func @testserialop(%arg0: memref<10xf32>, %arg1: memref<10xf32>, %arg2: memref<10x10xf32>) {
    %c1_i64 = arith.constant 1 : i64
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    acc.serial async(%c1_i64 : i64) {
    }
    acc.serial async(%c1_i32 : i32) {
    }
    acc.serial async(%c1 : index) {
    }
    acc.serial wait({%c1_i64 : i64}) {
    }
    acc.serial async {
    }
    acc.serial wait {
    }
    acc.serial {
    } attributes {selfAttr}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg12: memref<10xf32>):
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%5) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg11: memref<10xf32>):
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_10_f32", type = memref<10x10xf32>}> ({
  ^bb0(%arg10: memref<10x10xf32>):
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "acc.firstprivate.recipe"() <{sym_name = "firstprivatization_memref_20xf32", type = memref<20xf32>}> ({
  ^bb0(%arg9: memref<20xf32>):
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<20xf32>
    "acc.yield"(%4) : (memref<20xf32>) -> ()
  }, {
  ^bb0(%arg7: memref<20xf32>, %arg8: memref<20xf32>):
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "acc.firstprivate.recipe"() <{sym_name = "firstprivatization_memref_10xf32", type = memref<10xf32>}> ({
  ^bb0(%arg6: memref<10xf32>):
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%3) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg4: memref<10xf32>, %arg5: memref<10xf32>):
    "acc.terminator"() : () -> ()
  }, {
  ^bb0(%arg3: memref<10xf32>):
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>, memref<10xf32>, memref<10x10xf32>) -> (), sym_name = "testserialop"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>, %arg2: memref<10x10xf32>):
    %0 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    "acc.serial"(%0) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : (i64) -> ()
    "acc.serial"(%1) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : (i32) -> ()
    "acc.serial"(%2) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : (index) -> ()
    "acc.serial"(%0) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 0>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
    }) : (i64) -> ()
    "acc.serial"() <{asyncOnly = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : () -> ()
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>, waitOnly = [#acc.device_type<none>]}> ({
    }) : () -> ()
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>, selfAttr}> ({
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept serial_cover_8 {
            input: r#"acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
^bb0(%arg0: memref<i64>):
  %c0_i64 = arith.constant 0 : i64
  %alloca = memref.alloca() : memref<i64>
  acc.yield %alloca : memref<i64>
} combiner {
^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
  %0 = memref.load %arg0[] : memref<i64>
  %1 = memref.load %arg1[] : memref<i64>
  %2 = arith.addi %0, %1 : i64
  acc.yield %arg0 : memref<i64>
}
func.func @acc_reduc_test(%a : memref<i64>) -> () {
  %reduction_a = acc.reduction varPtr(%a : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
  acc.serial reduction(%reduction_a : memref<i64>) {
  }
  return
}
"#,
            custom: r#"module {
  acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
  ^bb0(%arg0: memref<i64>):
    %c0_i64 = arith.constant 0 : i64
    %alloca = memref.alloca() : memref<i64>
    acc.yield %alloca : memref<i64>
  } combiner {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    %0 = memref.load %arg0[] : memref<i64>
    %1 = memref.load %arg1[] : memref<i64>
    %2 = arith.addi %0, %1 : i64
    acc.yield %arg0 : memref<i64>
  }
  func.func @acc_reduc_test(%arg0: memref<i64>) {
    %0 = acc.reduction varPtr(%arg0 : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
    acc.serial reduction(%0 : memref<i64>) {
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
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg1: memref<i64>, %arg2: memref<i64>):
    %1 = "memref.load"(%arg1) : (memref<i64>) -> i64
    %2 = "memref.load"(%arg2) : (memref<i64>) -> i64
    %3 = "arith.addi"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "acc.yield"(%arg1) : (memref<i64>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i64>) -> (), sym_name = "acc_reduc_test"}> ({
  ^bb0(%arg0: memref<i64>):
    %0 = "acc.reduction"(%arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.serial"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept serial_cover_9 {
            input: r#"acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  %0 = memref.alloc() : memref<10xf32>
  acc.yield %0 : memref<10xf32>
} destroy {
^bb0(%arg0: memref<10xf32>):
  acc.terminator
}
acc.private.recipe @privatization_memref_10_10_f32 : memref<10x10xf32> init {
^bb0(%arg0: memref<10x10xf32>):
  %0 = memref.alloc() : memref<10x10xf32>
  acc.yield %0 : memref<10x10xf32>
} destroy {
^bb0(%arg0: memref<10x10xf32>):
  acc.terminator
}
acc.firstprivate.recipe @firstprivatization_memref_10xf32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  %0 = memref.alloc() : memref<10xf32>
  acc.yield %0 : memref<10xf32>
} copy {
^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>):
  acc.terminator
} destroy {
^bb0(%arg0: memref<10xf32>):
  acc.terminator
}
acc.reduction.recipe @reduction_add_i64 : i64 reduction_operator<add> init {
^bb0(%0: i64):
  %1 = arith.constant 0 : i64
  acc.yield %1 : i64
} combiner {
^bb0(%0: i64, %1: i64):
  %2 = arith.addi %0, %1 : i64
  acc.yield %2 : i64
}
acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator<add> init {
^bb0(%arg0: memref<i64>):
  %0 = memref.alloca() : memref<i64>
  acc.yield %0 : memref<i64>
} combiner {
^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
  %0 = memref.load %arg0[] : memref<i64>
  %1 = memref.load %arg1[] : memref<i64>
  %2 = arith.addi %0, %1 : i64
  acc.terminator
}
func.func @testserialop(%a: memref<10xf32>, %b: memref<10xf32>, %c: memref<10x10xf32>) -> () {
  %firstprivate = acc.firstprivate varPtr(%b : memref<10xf32>) recipe(@firstprivatization_memref_10xf32) -> memref<10xf32>
  %c_private = acc.private varPtr(%c : memref<10x10xf32>) recipe(@privatization_memref_10_10_f32) -> memref<10x10xf32>
  acc.serial private(%c_private : memref<10x10xf32>) firstprivate(%firstprivate : memref<10xf32>) {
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
    acc.terminator
  }
  acc.private.recipe @privatization_memref_10_10_f32 : memref<10x10xf32> init {
  ^bb0(%arg0: memref<10x10xf32>):
    %alloc = memref.alloc() : memref<10x10xf32>
    acc.yield %alloc : memref<10x10xf32>
  } destroy {
  ^bb0(%arg0: memref<10x10xf32>):
    acc.terminator
  }
  acc.firstprivate.recipe @firstprivatization_memref_10xf32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloc = memref.alloc() : memref<10xf32>
    acc.yield %alloc : memref<10xf32>
  } copy {
  ^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>):
    acc.terminator
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    acc.terminator
  }
  acc.reduction.recipe @reduction_add_i64 : i64 reduction_operator <add> init {
  ^bb0(%arg0: i64):
    %c0_i64 = arith.constant 0 : i64
    acc.yield %c0_i64 : i64
  } combiner {
  ^bb0(%arg0: i64, %arg1: i64):
    %0 = arith.addi %arg0, %arg1 : i64
    acc.yield %0 : i64
  }
  acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
  ^bb0(%arg0: memref<i64>):
    %alloca = memref.alloca() : memref<i64>
    acc.yield %alloca : memref<i64>
  } combiner {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    %0 = memref.load %arg0[] : memref<i64>
    %1 = memref.load %arg1[] : memref<i64>
    %2 = arith.addi %0, %1 : i64
    acc.terminator
  }
  func.func @testserialop(%arg0: memref<10xf32>, %arg1: memref<10xf32>, %arg2: memref<10x10xf32>) {
    %0 = acc.firstprivate varPtr(%arg1 : memref<10xf32>) recipe(@firstprivatization_memref_10xf32) -> memref<10xf32>
    %1 = acc.private varPtr(%arg2 : memref<10x10xf32>) recipe(@privatization_memref_10_10_f32) -> memref<10x10xf32>
    acc.serial firstprivate(%0 : memref<10xf32>) private(%1 : memref<10x10xf32>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg16: memref<10xf32>):
    %10 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%10) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg15: memref<10xf32>):
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_10_f32", type = memref<10x10xf32>}> ({
  ^bb0(%arg14: memref<10x10xf32>):
    %9 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10x10xf32>
    "acc.yield"(%9) : (memref<10x10xf32>) -> ()
  }, {
  ^bb0(%arg13: memref<10x10xf32>):
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.firstprivate.recipe"() <{sym_name = "firstprivatization_memref_10xf32", type = memref<10xf32>}> ({
  ^bb0(%arg12: memref<10xf32>):
    %8 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%8) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg10: memref<10xf32>, %arg11: memref<10xf32>):
    "acc.terminator"() : () -> ()
  }, {
  ^bb0(%arg9: memref<10xf32>):
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_i64", type = i64}> ({
  ^bb0(%arg8: i64):
    %7 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    "acc.yield"(%7) : (i64) -> ()
  }, {
  ^bb0(%arg6: i64, %arg7: i64):
    %6 = "arith.addi"(%arg6, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "acc.yield"(%6) : (i64) -> ()
  }, {
  }) : () -> ()
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg5: memref<i64>):
    %5 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "acc.yield"(%5) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg3: memref<i64>, %arg4: memref<i64>):
    %2 = "memref.load"(%arg3) : (memref<i64>) -> i64
    %3 = "memref.load"(%arg4) : (memref<i64>) -> i64
    %4 = "arith.addi"(%2, %3) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>, memref<10xf32>, memref<10x10xf32>) -> (), sym_name = "testserialop"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>, %arg2: memref<10x10xf32>):
    %0 = "acc.firstprivate"(%arg1) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @firstprivatization_memref_10xf32, structured = true, varType = f32}> : (memref<10xf32>) -> memref<10xf32>
    %1 = "acc.private"(%arg2) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10_10_f32, structured = true, varType = f32}> : (memref<10x10xf32>) -> memref<10x10xf32>
    "acc.serial"(%1, %0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 1, 0>}> ({
    }) : (memref<10x10xf32>, memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
