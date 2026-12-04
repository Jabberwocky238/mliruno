#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.shutdown`: shutdown operation
///
/// The "acc.shutdown" operation represents the OpenACC shutdown executable
/// directive.
///
/// Example:
///
/// ```mlir
/// acc.shutdown
/// acc.shutdown device_num(%dev1 : i32)
/// ```
#[mlir::op(
    "acc.shutdown",
    format = "oilist(`device_num` `(` $deviceNum `:` type($deviceNum) `)` |`if` `(` $ifCond `)`) attr-dict-with-keyword",
    traits(AttrSizedOperandSegments),
    types(
        "deviceNum" = Tp::Or(&[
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
pub struct ShutdownOp<'a> {
    #[slot(device_num_ty, name = "deviceNum")]
    pub device_num: Vec<ValueId>,
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    pub device_types: Option<Attribute<'a>>,
    pub device_num_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shutdown_accept_0 {
            input: r#"%i64Value = arith.constant 1 : i64
%i32Value = arith.constant 1 : i32
%i32Value2 = arith.constant 2 : i32
%idxValue = arith.constant 1 : index
%ifCond = arith.constant true
acc.shutdown
acc.shutdown attributes {acc.device_types = [#acc.device_type<default>]}
acc.shutdown device_num(%i64Value : i64)
acc.shutdown device_num(%i32Value : i32)
acc.shutdown device_num(%idxValue : index)
acc.shutdown if(%ifCond)
acc.shutdown if(%ifCond) device_num(%idxValue : index)
acc.shutdown device_num(%idxValue : index) if(%ifCond)
"#,
            custom: r#"module {
  %c1_i64 = arith.constant 1 : i64
  %c1_i32 = arith.constant 1 : i32
  %c2_i32 = arith.constant 2 : i32
  %c1 = arith.constant 1 : index
  %true = arith.constant true
  acc.shutdown
  acc.shutdown attributes {acc.device_types = [#acc.device_type<default>]}
  acc.shutdown device_num(%c1_i64 : i64)
  acc.shutdown device_num(%c1_i32 : i32)
  acc.shutdown device_num(%c1 : index)
  acc.shutdown if(%true)
  acc.shutdown device_num(%c1 : index) if(%true)
  acc.shutdown device_num(%c1 : index) if(%true)
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "arith.constant"() <{value = 1 : i64}> : () -> i64
  %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
  %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
  %3 = "arith.constant"() <{value = 1 : index}> : () -> index
  %4 = "arith.constant"() <{value = true}> : () -> i1
  "acc.shutdown"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
  "acc.shutdown"() <{operandSegmentSizes = array<i32: 0, 0>}> {acc.device_types = [#acc.device_type<default>]} : () -> ()
  "acc.shutdown"(%0) <{operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
  "acc.shutdown"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> : (i32) -> ()
  "acc.shutdown"(%3) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> ()
  "acc.shutdown"(%4) <{operandSegmentSizes = array<i32: 0, 1>}> : (i1) -> ()
  "acc.shutdown"(%3, %4) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, i1) -> ()
  "acc.shutdown"(%3, %4) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, i1) -> ()
}) : () -> ()

"#,
        }
        accept shutdown_cover_0 {
            input: r#""builtin.module"() ({
  %0 = "arith.constant"() <{value = 1 : i64}> : () -> i64
  %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
  %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
  %3 = "arith.constant"() <{value = 1 : index}> : () -> index
  %4 = "arith.constant"() <{value = true}> : () -> i1
  "acc.shutdown"() <{operandSegmentSizes = array<i32: 0, 0>, device_types = []}> : () -> ()
  "acc.shutdown"() <{operandSegmentSizes = array<i32: 0, 0>}> {acc.device_types = [#acc.device_type<default>]} : () -> ()
  "acc.shutdown"(%0) <{operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
  "acc.shutdown"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> : (i32) -> ()
  "acc.shutdown"(%3) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> ()
  "acc.shutdown"(%4) <{operandSegmentSizes = array<i32: 0, 1>}> : (i1) -> ()
  "acc.shutdown"(%3, %4) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, i1) -> ()
  "acc.shutdown"(%3, %4) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, i1) -> ()
}) : () -> ()

"#,
            custom: r#"module {
  %c1_i64 = arith.constant 1 : i64
  %c1_i32 = arith.constant 1 : i32
  %c2_i32 = arith.constant 2 : i32
  %c1 = arith.constant 1 : index
  %true = arith.constant true
  acc.shutdown attributes {device_types = []}
  acc.shutdown attributes {acc.device_types = [#acc.device_type<default>]}
  acc.shutdown device_num(%c1_i64 : i64)
  acc.shutdown device_num(%c1_i32 : i32)
  acc.shutdown device_num(%c1 : index)
  acc.shutdown if(%true)
  acc.shutdown device_num(%c1 : index) if(%true)
  acc.shutdown device_num(%c1 : index) if(%true)
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "arith.constant"() <{value = 1 : i64}> : () -> i64
  %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
  %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
  %3 = "arith.constant"() <{value = 1 : index}> : () -> index
  %4 = "arith.constant"() <{value = true}> : () -> i1
  "acc.shutdown"() <{device_types = [], operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
  "acc.shutdown"() <{operandSegmentSizes = array<i32: 0, 0>}> {acc.device_types = [#acc.device_type<default>]} : () -> ()
  "acc.shutdown"(%0) <{operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
  "acc.shutdown"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> : (i32) -> ()
  "acc.shutdown"(%3) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> ()
  "acc.shutdown"(%4) <{operandSegmentSizes = array<i32: 0, 1>}> : (i1) -> ()
  "acc.shutdown"(%3, %4) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, i1) -> ()
  "acc.shutdown"(%3, %4) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, i1) -> ()
}) : () -> ()

"#,
        }
    }
}
