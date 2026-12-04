#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.set`: set operation
///
/// The "acc.set" operation represents the OpenACC set directive.
///
/// Example:
///
/// ```mlir
/// acc.set device_num(%dev1 : i32)
/// ```
#[mlir::op(
    "acc.set",
    format = "oilist(`default_async` `(` $defaultAsync `:` type($defaultAsync) `)` | `device_num` `(` $deviceNum `:` type($deviceNum) `)` | `if` `(` $ifCond `)`) attr-dict-with-keyword",
    traits(AttrSizedOperandSegments),
    effects(write(
        op,
        resource = "CurrentDeviceIdResource"
    )),
    ods("device_type" = C::DialectCases(
        "acc.device_type",
        Pick::OneOf(&[
            "none",
            "star",
            "default",
            "host",
            "multicore",
            "nvidia",
            "radeon"
        ])
    )),
    types(
        "defaultAsync" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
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
pub struct SetOp<'a> {
    #[slot(default_async_ty, name = "defaultAsync")]
    pub default_async: Vec<ValueId>,
    #[slot(device_num_ty, name = "deviceNum")]
    pub device_num: Vec<ValueId>,
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    #[attr(dialect = "acc.device_type")]
    pub device_type: Option<Attribute<'a>>,
    pub default_async_ty: Vec<Type<'a>>,
    pub device_num_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept set_accept_0 {
            input: r#"func.func @cse_across_acc_set(%a: memref<10xf32>, %i: index) -> (f32, f32) {
  %v1 = memref.load %a[%i] : memref<10xf32>
  %c42 = arith.constant 42 : i32
  acc.set device_num(%c42 : i32)
  %v2 = memref.load %a[%i] : memref<10xf32>
  return %v1, %v2 : f32, f32
}
"#,
            custom: r#"module {
  func.func @cse_across_acc_set(%arg0: memref<10xf32>, %arg1: index) -> (f32, f32) {
    %0 = memref.load %arg0[%arg1] : memref<10xf32>
    %c42_i32 = arith.constant 42 : i32
    acc.set device_num(%c42_i32 : i32)
    %1 = memref.load %arg0[%arg1] : memref<10xf32>
    return %0, %1 : f32, f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (f32, f32), sym_name = "cse_across_acc_set"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
    %1 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    "acc.set"(%1) <{operandSegmentSizes = array<i32: 0, 1, 0>}> : (i32) -> ()
    %2 = "memref.load"(%arg0, %arg1) : (memref<10xf32>, index) -> f32
    "func.return"(%0, %2) : (f32, f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept set_accept_1 {
            input: r#"%i64Value = arith.constant 1 : i64
%i32Value = arith.constant 1 : i32
%i32Value2 = arith.constant 2 : i32
%idxValue = arith.constant 1 : index
%ifCond = arith.constant true
acc.set attributes {device_type = #acc.device_type<nvidia>}
acc.set device_num(%i64Value : i64)
acc.set device_num(%i32Value : i32)
acc.set device_num(%idxValue : index)
acc.set device_num(%idxValue : index) if(%ifCond)
acc.set default_async(%i32Value : i32)
"#,
            custom: r#"module {
  %c1_i64 = arith.constant 1 : i64
  %c1_i32 = arith.constant 1 : i32
  %c2_i32 = arith.constant 2 : i32
  %c1 = arith.constant 1 : index
  %true = arith.constant true
  acc.set attributes {device_type = #acc.device_type<nvidia>}
  acc.set device_num(%c1_i64 : i64)
  acc.set device_num(%c1_i32 : i32)
  acc.set device_num(%c1 : index)
  acc.set device_num(%c1 : index) if(%true)
  acc.set default_async(%c1_i32 : i32)
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "arith.constant"() <{value = 1 : i64}> : () -> i64
  %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
  %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
  %3 = "arith.constant"() <{value = 1 : index}> : () -> index
  %4 = "arith.constant"() <{value = true}> : () -> i1
  "acc.set"() <{device_type = #acc.device_type<nvidia>, operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> ()
  "acc.set"(%0) <{operandSegmentSizes = array<i32: 0, 1, 0>}> : (i64) -> ()
  "acc.set"(%1) <{operandSegmentSizes = array<i32: 0, 1, 0>}> : (i32) -> ()
  "acc.set"(%3) <{operandSegmentSizes = array<i32: 0, 1, 0>}> : (index) -> ()
  "acc.set"(%3, %4) <{operandSegmentSizes = array<i32: 0, 1, 1>}> : (index, i1) -> ()
  "acc.set"(%1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
}) : () -> ()

"#,
        }
    }
}
