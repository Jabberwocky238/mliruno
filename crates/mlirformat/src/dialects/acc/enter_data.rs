#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.enter_data`: enter data operation
///
/// The "acc.enter_data" operation represents the OpenACC enter data directive.
///
/// Example:
///
/// ```mlir
/// acc.enter_data create(%d1 : memref<10xf32>) attributes {async}
/// ```
#[mlir::op(
    "acc.enter_data",
    verifier,
    format = "oilist(`if` `(` $ifCond `)` | `async` `` custom<OperandWithKeywordOnly>($asyncOperand, type($asyncOperand), $async) | `wait_devnum` `(` $waitDevnum `:` type($waitDevnum) `)` | `wait` `` custom<OperandsWithKeywordOnly>($waitOperands, type($waitOperands), $wait) | `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)`) attr-dict-with-keyword",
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
    ods(
        "async" = C::Unit,
        "wait" = C::Unit
    ),
    types(
        "ifCond" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "asyncOperand" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "waitDevnum" = Tp::Or(&[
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
pub struct EnterDataOp<'a> {
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    #[slot(async_operand_ty, name = "asyncOperand")]
    pub async_operand: Vec<ValueId>,
    #[slot(wait_devnum_ty, name = "waitDevnum")]
    pub wait_devnum: Vec<ValueId>,
    #[slot(wait_operands_ty, name = "waitOperands")]
    pub wait_operands: Vec<ValueId>,
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    #[attr(name = "async")]
    pub async_: bool,
    pub wait: bool,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
    pub async_operand_ty: Vec<Type<'a>>,
    pub wait_devnum_ty: Vec<Type<'a>>,
    pub wait_operands_ty: Vec<Type<'a>>,
    pub data_clause_operands_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for EnterDataOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if ssa.spec(op).operands.iter().position(|g| g.name == "data_clause_operands").map(|k| ssa.operand_group(op, k).len()) == Some(0) {
                return Err("at least one operand must be present in dataOperands on the enter data operation".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept enter_data_accept_0 {
            input: r#"func.func @testenterdataop(%a: memref<f32>, %ifCond: i1) -> () {
  %0 = acc.create varPtr(%a : memref<f32>) -> memref<f32>
  acc.enter_data if(%ifCond) dataOperands(%0 : memref<f32>)
  return
}
"#,
            custom: r#"module {
  func.func @testenterdataop(%arg0: memref<f32>, %arg1: i1) {
    %0 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.enter_data if(%arg1) dataOperands(%0 : memref<f32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, i1) -> (), sym_name = "testenterdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: i1):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.enter_data"(%arg1, %0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept enter_data_accept_1 {
            input: r#"func.func @enter_data_true(%d1 : memref<f32>) {
  %true = arith.constant true
  %0 = acc.create varPtr(%d1 : memref<f32>) -> memref<f32>
  acc.enter_data async if(%true) dataOperands(%0 : memref<f32>)
  return
}
"#,
            custom: r#"module {
  func.func @enter_data_true(%arg0: memref<f32>) {
    %true = arith.constant true
    %0 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.enter_data if(%true) async dataOperands(%0 : memref<f32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> (), sym_name = "enter_data_true"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.enter_data"(%0, %1) <{async, operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept enter_data_accept_2 {
            input: r#"func.func @testenterdataop(%a: memref<f32>) -> () {
  %ifCond = arith.constant true
  %0 = acc.create varPtr(%a : memref<f32>) -> memref<f32>
  acc.enter_data if(%ifCond) dataOperands(%0 : memref<f32>)
  return
}
"#,
            custom: r#"module {
  func.func @testenterdataop(%arg0: memref<f32>) {
    %true = arith.constant true
    %0 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.enter_data if(%true) dataOperands(%0 : memref<f32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> (), sym_name = "testenterdataop"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.enter_data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept enter_data_cover_0 {
            input: r#"llvm.func @testenterdataop(%arg0: !llvm.ptr, %arg1 : !llvm.ptr) {
  %0 = acc.create varPtr(%arg0 : !llvm.ptr) varType(f32) -> !llvm.ptr
  %1 = acc.copyin varPtr(%arg1 : !llvm.ptr) varType(f32) -> !llvm.ptr
  acc.enter_data dataOperands(%0, %1 : !llvm.ptr, !llvm.ptr)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @testenterdataop(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = acc.create varPtr(%arg0 : !llvm.ptr) varType(f32) -> !llvm.ptr
    %1 = acc.copyin varPtr(%arg1 : !llvm.ptr) varType(f32) -> !llvm.ptr
    acc.enter_data dataOperands(%0, %1 : !llvm.ptr, !llvm.ptr)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "testenterdataop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (!llvm.ptr) -> !llvm.ptr
    "acc.enter_data"(%0, %1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 2>}> : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept enter_data_cover_1 {
            input: r#"func.func @testenterdataop(%a: !llvm.ptr, %b: !llvm.ptr, %c: !llvm.ptr) -> () {
  %ifCond = arith.constant true
  %i64Value = arith.constant 1 : i64
  %i32Value = arith.constant 1 : i32
  %idxValue = arith.constant 1 : index

  %0 = acc.copyin varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.enter_data dataOperands(%0 : !llvm.ptr)
  %1 = acc.create varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  %2 = acc.create varPtr(%b : !llvm.ptr) varType(f64) -> !llvm.ptr {dataClause = #acc<data_clause acc_create_zero>}
  %3 = acc.create varPtr(%c : !llvm.ptr) varType(f64) -> !llvm.ptr {dataClause = #acc<data_clause acc_create_zero>}
  acc.enter_data dataOperands(%1, %2, %3 : !llvm.ptr, !llvm.ptr, !llvm.ptr)
  %4 = acc.attach varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.enter_data dataOperands(%4 : !llvm.ptr)
  %5 = acc.copyin varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.enter_data async dataOperands(%5 : !llvm.ptr)
  %6 = acc.create varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.enter_data wait dataOperands(%6 : !llvm.ptr)
  %7 = acc.copyin varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.enter_data async(%i64Value : i64) dataOperands(%7 : !llvm.ptr)
  %8 = acc.copyin varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.enter_data dataOperands(%8 : !llvm.ptr) async(%i64Value : i64)
  %9 = acc.copyin varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.enter_data if(%ifCond) dataOperands(%9 : !llvm.ptr)
  %10 = acc.copyin varPtr(%a : !llvm.ptr) varType(f64) -> !llvm.ptr
  acc.enter_data wait_devnum(%i64Value: i64) wait(%i32Value, %idxValue : i32, index) dataOperands(%10 : !llvm.ptr)

  return
}
"#,
            custom: r#"module {
  func.func @testenterdataop(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    %true = arith.constant true
    %c1_i64 = arith.constant 1 : i64
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    %0 = acc.copyin varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.enter_data dataOperands(%0 : !llvm.ptr)
    %1 = acc.create varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    %2 = acc.create varPtr(%arg1 : !llvm.ptr) varType(f64) -> !llvm.ptr {dataClause = #acc<data_clause acc_create_zero>}
    %3 = acc.create varPtr(%arg2 : !llvm.ptr) varType(f64) -> !llvm.ptr {dataClause = #acc<data_clause acc_create_zero>}
    acc.enter_data dataOperands(%1, %2, %3 : !llvm.ptr, !llvm.ptr, !llvm.ptr)
    %4 = acc.attach varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.enter_data dataOperands(%4 : !llvm.ptr)
    %5 = acc.copyin varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.enter_data async dataOperands(%5 : !llvm.ptr)
    %6 = acc.create varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.enter_data wait dataOperands(%6 : !llvm.ptr)
    %7 = acc.copyin varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.enter_data async(%c1_i64 : i64) dataOperands(%7 : !llvm.ptr)
    %8 = acc.copyin varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.enter_data async(%c1_i64 : i64) dataOperands(%8 : !llvm.ptr)
    %9 = acc.copyin varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.enter_data if(%true) dataOperands(%9 : !llvm.ptr)
    %10 = acc.copyin varPtr(%arg0 : !llvm.ptr) varType(f64) -> !llvm.ptr
    acc.enter_data wait_devnum(%c1_i64 : i64) wait(%c1_i32, %c1 : i32, index) dataOperands(%10 : !llvm.ptr)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> (), sym_name = "testenterdataop"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.enter_data"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    %5 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    %6 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    %7 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.enter_data"(%5, %6, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 3>}> : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    %8 = "acc.attach"(%arg0) <{dataClause = #acc<data_clause acc_attach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.enter_data"(%8) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    %9 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.enter_data"(%9) <{async, operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    %10 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.enter_data"(%10) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>, wait}> : (!llvm.ptr) -> ()
    %11 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.enter_data"(%1, %11) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    %12 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.enter_data"(%1, %12) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 1>}> : (i64, !llvm.ptr) -> ()
    %13 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.enter_data"(%0, %13) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 1>}> : (i1, !llvm.ptr) -> ()
    %14 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f64}> : (!llvm.ptr) -> !llvm.ptr
    "acc.enter_data"(%1, %2, %3, %14) <{operandSegmentSizes = array<i32: 0, 0, 1, 2, 1>}> : (i64, i32, index, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify enter_data_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, i1) -> (), sym_name = "testenterdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: i1):
    %0 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.enter_data"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 0>}> : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"at least one operand must be present in dataOperands on the enter data operation"#,
        }
    }
}
