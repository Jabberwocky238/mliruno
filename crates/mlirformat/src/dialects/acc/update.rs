#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.update`: update operation
///
/// The `acc.update` operation represents the OpenACC update executable
/// directive.
/// As host and self clauses are synonyms, any operands for host and self are
/// add to $hostOperands.
///
/// Example:
///
/// ```mlir
/// acc.update device(%d1 : memref<10xf32>) attributes {async}
/// ```
///
/// `async` and `wait` operands are supported with `device_type` information.
/// They should only be accessed by the extra provided getters. If modified,
/// the corresponding `device_type` attributes must be modified as well.
#[mlir::op(
    "acc.update",
    verifier,
    format = "oilist(`if` `(` $ifCond `)` | `async` `` custom<DeviceTypeOperandsWithKeywordOnly>($asyncOperands, type($asyncOperands), $asyncOperandsDeviceType, $asyncOnly) | `wait` `` custom<WaitClause>($waitOperands, type($waitOperands), $waitOperandsDeviceType, $waitOperandsSegments, $hasWaitDevnum, $waitOnly) | `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)`) attr-dict-with-keyword",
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
        "waitOperandsSegments" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "ifPresent" = C::Unit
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
pub struct UpdateOp<'a> {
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
    #[attr(name = "ifPresent")]
    pub if_present: bool,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
    pub async_operands_ty: Vec<Type<'a>>,
    pub wait_operands_ty: Vec<Type<'a>>,
    pub data_clause_operands_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for UpdateOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if ssa.spec(op).operands.iter().position(|g| g.name == "data_clause_operands").map(|k| ssa.operand_group(op, k).len()) == Some(0) {
                return Err("at least one value must be present in dataOperands".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept update_accept_0 {
            input: r#"llvm.func @testupdateop(%arg1: !llvm.ptr) {
  %0 = acc.update_device varPtr(%arg1 : !llvm.ptr) varType(f32) -> !llvm.ptr
  acc.update dataOperands(%0 : !llvm.ptr)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @testupdateop(%arg0: !llvm.ptr) {
    %0 = acc.update_device varPtr(%arg0 : !llvm.ptr) varType(f32) -> !llvm.ptr
    acc.update dataOperands(%0 : !llvm.ptr)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "testupdateop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.update_device"(%arg0) <{dataClause = #acc<data_clause acc_update_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (!llvm.ptr) -> !llvm.ptr
    "acc.update"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept update_accept_1 {
            input: r#"func.func @testupdateop(%a: memref<f32>, %ifCond: i1) -> () {
  %0 = acc.update_device varPtr(%a : memref<f32>) -> memref<f32>
  acc.update if(%ifCond) dataOperands(%0 : memref<f32>)
  return
}
"#,
            custom: r#"module {
  func.func @testupdateop(%arg0: memref<f32>, %arg1: i1) {
    %0 = acc.update_device varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.update if(%arg1) dataOperands(%0 : memref<f32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, i1) -> (), sym_name = "testupdateop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: i1):
    %0 = "acc.update_device"(%arg0) <{dataClause = #acc<data_clause acc_update_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.update"(%arg1, %0) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> : (i1, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept update_accept_2 {
            input: r#"func.func @update_true(%arg0: memref<f32>) {
  %true = arith.constant true
  %0 = acc.update_device varPtr(%arg0 : memref<f32>) -> memref<f32>
  acc.update if(%true) dataOperands(%0 : memref<f32>)
  return
}
"#,
            custom: r#"module {
  func.func @update_true(%arg0: memref<f32>) {
    %true = arith.constant true
    %0 = acc.update_device varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.update if(%true) dataOperands(%0 : memref<f32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> (), sym_name = "update_true"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.update_device"(%arg0) <{dataClause = #acc<data_clause acc_update_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.update"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> : (i1, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept update_cover_0 {
            input: r#"func.func @testupdateop(%a: memref<f32>, %b: memref<f32>, %c: memref<f32>) -> () {
  %i64Value = arith.constant 1 : i64
  %i32Value = arith.constant 1 : i32
  %idxValue = arith.constant 1 : index
  %ifCond = arith.constant true
  %0 = acc.update_device varPtr(%a : memref<f32>) -> memref<f32>
  %1 = acc.update_device varPtr(%b : memref<f32>) -> memref<f32>
  %2 = acc.update_device varPtr(%c : memref<f32>) -> memref<f32>
  
  acc.update async(%i64Value: i64) dataOperands(%0: memref<f32>)
  acc.update async(%i32Value: i32) dataOperands(%0: memref<f32>)
  acc.update async(%i32Value: i32) dataOperands(%0: memref<f32>)
  acc.update async(%idxValue: index) dataOperands(%0: memref<f32>)
  acc.update wait({devnum: %i64Value: i64, %i32Value : i32, %idxValue : index}) dataOperands(%0: memref<f32>)
  acc.update if(%ifCond) dataOperands(%0: memref<f32>)
  acc.update dataOperands(%0: memref<f32>)
  acc.update dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
  acc.update async dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
  acc.update wait dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
  acc.update dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>) attributes {ifPresent}
  return
}
"#,
            custom: r#"module {
  func.func @testupdateop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %c1_i64 = arith.constant 1 : i64
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    %true = arith.constant true
    %0 = acc.update_device varPtr(%arg0 : memref<f32>) -> memref<f32>
    %1 = acc.update_device varPtr(%arg1 : memref<f32>) -> memref<f32>
    %2 = acc.update_device varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.update async(%c1_i64 : i64) dataOperands(%0 : memref<f32>)
    acc.update async(%c1_i32 : i32) dataOperands(%0 : memref<f32>)
    acc.update async(%c1_i32 : i32) dataOperands(%0 : memref<f32>)
    acc.update async(%c1 : index) dataOperands(%0 : memref<f32>)
    acc.update wait({devnum: %c1_i64 : i64, %c1_i32 : i32, %c1 : index}) dataOperands(%0 : memref<f32>)
    acc.update if(%true) dataOperands(%0 : memref<f32>)
    acc.update dataOperands(%0 : memref<f32>)
    acc.update dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    acc.update async dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    acc.update wait dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    acc.update dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>) attributes {ifPresent}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testupdateop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = true}> : () -> i1
    %4 = "acc.update_device"(%arg0) <{dataClause = #acc<data_clause acc_update_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.update_device"(%arg1) <{dataClause = #acc<data_clause acc_update_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.update_device"(%arg2) <{dataClause = #acc<data_clause acc_update_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.update"(%0, %4) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 1, 0, 1>}> : (i64, memref<f32>) -> ()
    "acc.update"(%1, %4) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 1, 0, 1>}> : (i32, memref<f32>) -> ()
    "acc.update"(%1, %4) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 1, 0, 1>}> : (i32, memref<f32>) -> ()
    "acc.update"(%2, %4) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 1, 0, 1>}> : (index, memref<f32>) -> ()
    "acc.update"(%0, %1, %2, %4) <{hasWaitDevnum = [true], operandSegmentSizes = array<i32: 0, 0, 3, 1>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 3>}> : (i64, i32, index, memref<f32>) -> ()
    "acc.update"(%3, %4) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> : (i1, memref<f32>) -> ()
    "acc.update"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> : (memref<f32>) -> ()
    "acc.update"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.update"(%4, %5, %6) <{asyncOnly = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.update"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>, waitOnly = [#acc.device_type<none>]}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.update"(%4, %5, %6) <{ifPresent, operandSegmentSizes = array<i32: 0, 0, 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify update_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "testupdateop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "acc.update_device"(%arg0) <{dataClause = #acc<data_clause acc_update_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (!llvm.ptr) -> !llvm.ptr
    "acc.update"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"at least one value must be present in dataOperands"#,
        }
    }
}
