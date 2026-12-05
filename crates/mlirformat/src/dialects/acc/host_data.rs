#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.host_data`: host_data construct
///
/// The "acc.host_data" operation represents the OpenACC host_data construct.
///
/// Example:
///
/// ```mlir
/// %0 = acc.use_device varPtr(%a : !llvm.ptr) -> !llvm.ptr
/// acc.host_data dataOperands(%0 : !llvm.ptr) {
///
/// }
/// ```
#[mlir::op(
    "acc.host_data",
    verifier,
    format = "oilist(`if` `(` $ifCond `)` | `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)`) $region attr-dict-with-keyword",
    traits(AttrSizedOperandSegments),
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
    ods("ifPresent" = C::Unit),
    types("ifCond" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct HostDataOp<'a> {
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    #[attr(name = "ifPresent")]
    pub if_present: bool,
    pub region: RegionId,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
    pub data_clause_operands_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for HostDataOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if ssa.spec(op).operands.iter().position(|g| g.name == "data_clause_operands").map(|k| ssa.operand_group(op, k).len()) == Some(0) {
                return Err("at least one operand must appear on the host_data operation".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept host_data_accept_0 {
            input: r#"func.func @testhostdataop(%a: memref<f32>, %ifCond: i1) -> () {
  %0 = acc.use_device varPtr(%a : memref<f32>) -> memref<f32>
  %true = arith.constant true
  acc.host_data dataOperands(%0 : memref<f32>) if(%true) {
  }
  return
}
"#,
            custom: r#"module {
  func.func @testhostdataop(%arg0: memref<f32>, %arg1: i1) {
    %0 = acc.use_device varPtr(%arg0 : memref<f32>) -> memref<f32>
    %true = arith.constant true
    acc.host_data if(%true) dataOperands(%0 : memref<f32>) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, i1) -> (), sym_name = "testhostdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: i1):
    %0 = "acc.use_device"(%arg0) <{dataClause = #acc<data_clause acc_use_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "arith.constant"() <{value = true}> : () -> i1
    "acc.host_data"(%1, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept host_data_accept_1 {
            input: r#"func.func @test(%a: memref<10xf32>) {
  %devptr = acc.use_device varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
  acc.host_data dataOperands(%devptr : memref<10xf32>) {
    func.call @foo(%a) : (memref<10xf32>) -> ()
    acc.terminator
  }
  return
}
func.func private @foo(memref<10xf32>)
"#,
            custom: r#"module {
  func.func @test(%arg0: memref<10xf32>) {
    %0 = acc.use_device varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.host_data dataOperands(%0 : memref<10xf32>) {
      func.call @foo(%arg0) : (memref<10xf32>) -> ()
      acc.terminator
    }
    return
  }
  func.func private @foo(memref<10xf32>)
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.use_device"(%arg0) <{dataClause = #acc<data_clause acc_use_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.host_data"(%0) <{operandSegmentSizes = array<i32: 0, 1>}> ({
      "func.call"(%arg0) <{callee = @foo}> : (memref<10xf32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "foo", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept host_data_accept_2 {
            input: r#"func.func @host_data_ops(%a: !llvm.ptr, %ifCond: i1) -> () {
  %0 = acc.use_device varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.host_data dataOperands(%0: !llvm.ptr) {
  }
  acc.host_data dataOperands(%0: !llvm.ptr) {
  } attributes {if_present}
  acc.host_data if(%ifCond) dataOperands(%0: !llvm.ptr) {
  }
  return
}
"#,
            custom: r#"module {
  func.func @host_data_ops(%arg0: !llvm.ptr, %arg1: i1) {
    %0 = acc.use_device varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.host_data dataOperands(%0 : !llvm.ptr) {
    }
    acc.host_data dataOperands(%0 : !llvm.ptr) {
    } attributes {if_present}
    acc.host_data if(%arg1) dataOperands(%0 : !llvm.ptr) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, i1) -> (), sym_name = "host_data_ops"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i1):
    %0 = "acc.use_device"(%arg0) <{dataClause = #acc<data_clause acc_use_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.host_data"(%0) <{operandSegmentSizes = array<i32: 0, 1>}> ({
    }) : (!llvm.ptr) -> ()
    "acc.host_data"(%0) <{operandSegmentSizes = array<i32: 0, 1>}> ({
    }) {if_present} : (!llvm.ptr) -> ()
    "acc.host_data"(%arg1, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    }) : (i1, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept host_data_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, i1) -> (), sym_name = "testhostdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: i1):
    %0 = "acc.use_device"(%arg0) <{dataClause = #acc<data_clause acc_use_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "arith.constant"() <{value = true}> : () -> i1
    "acc.host_data"(%1, %0) <{operandSegmentSizes = array<i32: 1, 1>, ifPresent = unit}> ({
    }) : (i1, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @testhostdataop(%arg0: memref<f32>, %arg1: i1) {
    %0 = acc.use_device varPtr(%arg0 : memref<f32>) -> memref<f32>
    %true = arith.constant true
    acc.host_data if(%true) dataOperands(%0 : memref<f32>) {
    } attributes {ifPresent}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, i1) -> (), sym_name = "testhostdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: i1):
    %0 = "acc.use_device"(%arg0) <{dataClause = #acc<data_clause acc_use_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "arith.constant"() <{value = true}> : () -> i1
    "acc.host_data"(%1, %0) <{ifPresent, operandSegmentSizes = array<i32: 1, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify host_data_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, i1) -> (), sym_name = "testhostdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: i1):
    %0 = "acc.use_device"(%arg0) <{dataClause = #acc<data_clause acc_use_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "arith.constant"() <{value = true}> : () -> i1
    "acc.host_data"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> ({
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"at least one operand must appear on the host_data operation"#,
        }
    }
}
