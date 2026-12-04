#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.wait`: wait operation
///
/// The "acc.wait" operation represents the OpenACC wait executable
/// directive.
///
/// Example:
///
/// ```mlir
/// acc.wait(%value1: index)
/// acc.wait() async(%async1: i32)
/// ```
///
/// acc.wait does not implement MemoryEffects interface,
/// so it affects all the resources. This is conservatively
/// correct. More precise modelling of the memory effects
/// seems to be impossible without the whole program analysis.
#[mlir::op(
    "acc.wait",
    format = "(`(` $waitOperands^ `:` type($waitOperands) `)`)? oilist(`async` `` custom<OperandWithKeywordOnly>($asyncOperand, type($asyncOperand), $async) | `wait_devnum` `(` $waitDevnum `:` type($waitDevnum) `)` | `if` `(` $ifCond `)`) attr-dict-with-keyword",
    traits(AttrSizedOperandSegments),
    ods("async" = C::Unit),
    types(
        "waitOperands" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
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
        "ifCond" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct WaitOp<'a> {
    #[slot(wait_operands_ty, name = "waitOperands")]
    pub wait_operands: Vec<ValueId>,
    #[slot(async_operand_ty, name = "asyncOperand")]
    pub async_operand: Vec<ValueId>,
    #[slot(wait_devnum_ty, name = "waitDevnum")]
    pub wait_devnum: Vec<ValueId>,
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    #[attr(name = "async")]
    pub async_: bool,
    pub wait_operands_ty: Vec<Type<'a>>,
    pub async_operand_ty: Vec<Type<'a>>,
    pub wait_devnum_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wait_accept_0 {
            input: r#"%i64Value = arith.constant 1 : i64
%i32Value = arith.constant 1 : i32
%idxValue = arith.constant 1 : index
%ifCond = arith.constant true
acc.wait
acc.wait(%i64Value: i64)
acc.wait(%i32Value: i32)
acc.wait(%idxValue: index)
acc.wait(%i32Value, %idxValue : i32, index)
acc.wait async(%i64Value: i64)
acc.wait async(%i32Value: i32)
acc.wait async(%idxValue: index)
acc.wait(%i32Value: i32) async(%idxValue: index)
acc.wait(%i64Value: i64) wait_devnum(%i32Value: i32)
acc.wait async
acc.wait(%i64Value: i64) async(%idxValue: index) wait_devnum(%i32Value: i32)
acc.wait(%i64Value: i64) wait_devnum(%i32Value: i32) async(%idxValue: index)
acc.wait if(%ifCond)
"#,
            custom: r#"module {
  %c1_i64 = arith.constant 1 : i64
  %c1_i32 = arith.constant 1 : i32
  %c1 = arith.constant 1 : index
  %true = arith.constant true
  acc.wait
  acc.wait(%c1_i64 : i64)
  acc.wait(%c1_i32 : i32)
  acc.wait(%c1 : index)
  acc.wait(%c1_i32, %c1 : i32, index)
  acc.wait async(%c1_i64 : i64)
  acc.wait async(%c1_i32 : i32)
  acc.wait async(%c1 : index)
  acc.wait(%c1_i32 : i32) async(%c1 : index)
  acc.wait(%c1_i64 : i64) wait_devnum(%c1_i32 : i32)
  acc.wait async
  acc.wait(%c1_i64 : i64) async(%c1 : index) wait_devnum(%c1_i32 : i32)
  acc.wait(%c1_i64 : i64) async(%c1 : index) wait_devnum(%c1_i32 : i32)
  acc.wait if(%true)
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "arith.constant"() <{value = 1 : i64}> : () -> i64
  %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
  %2 = "arith.constant"() <{value = 1 : index}> : () -> index
  %3 = "arith.constant"() <{value = true}> : () -> i1
  "acc.wait"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> : () -> ()
  "acc.wait"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>}> : (i64) -> ()
  "acc.wait"(%1) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>}> : (i32) -> ()
  "acc.wait"(%2) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>}> : (index) -> ()
  "acc.wait"(%1, %2) <{operandSegmentSizes = array<i32: 2, 0, 0, 0>}> : (i32, index) -> ()
  "acc.wait"(%0) <{operandSegmentSizes = array<i32: 0, 1, 0, 0>}> : (i64) -> ()
  "acc.wait"(%1) <{operandSegmentSizes = array<i32: 0, 1, 0, 0>}> : (i32) -> ()
  "acc.wait"(%2) <{operandSegmentSizes = array<i32: 0, 1, 0, 0>}> : (index) -> ()
  "acc.wait"(%1, %2) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>}> : (i32, index) -> ()
  "acc.wait"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>}> : (i64, i32) -> ()
  "acc.wait"() <{async, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> : () -> ()
  "acc.wait"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (i64, index, i32) -> ()
  "acc.wait"(%0, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (i64, index, i32) -> ()
  "acc.wait"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> : (i1) -> ()
}) : () -> ()

"#,
        }
    }
}
