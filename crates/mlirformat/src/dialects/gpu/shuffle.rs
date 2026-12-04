#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.shuffle`: Shuffles values within a subgroup.
///
/// The "shuffle" op moves values across lanes in a subgroup (a.k.a., local
/// invocation) within the same subgroup. The `width` argument specifies the
/// number of lanes that participate in the shuffle, and must be uniform
/// across all lanes. Further, the first `width` lanes of the subgroup must
/// be active.
///
/// The intepretation of the `offset` arguments depends on the selected
/// `mode`.
///
/// Returns the `shuffleResult` and `true` if the current lane id is smaller
/// than `width`, and an unspecified value and `false` otherwise.
///
/// `xor` example:
///
/// ```mlir
/// %1, %2 = gpu.shuffle xor %0, %offset, %width : f32
/// ```
///
/// For lane `k`, returns the value `%0` from lane `k ^ offset`. Every lane
/// trades value with exactly one other lane.
///
/// `down` example:
///
/// ```mlir
/// %cst1 = arith.constant 1 : i32
/// %3, %4 = gpu.shuffle down %0, %cst1, %width : f32
/// ```
///
/// For lane `k`, returns the value from lane `(k + cst1)`. If `(k + cst1)` is
/// bigger than or equal to `width`, the value is poison and `valid` is `false`.
///
/// `up` example:
///
/// ```mlir
/// %cst1 = arith.constant 1 : i32
/// %5, %6 = gpu.shuffle up %0, %cst1, %width : f32
/// ```
///
/// For lane `k`, returns the value from lane `(k - cst1)`. If `(k - cst1)` is
/// smaller than `0`, the value is poison and `valid` is `false`.
///
/// `idx` example:
///
/// ```mlir
/// %cst0 = arith.constant 0 : i32
/// %7, %8 = gpu.shuffle idx %0, %cst0, %width : f32
/// ```
///
/// Broadcasts the value from lane 0 to all lanes.
#[mlir::op(
    "gpu.shuffle",
    format = "$mode $value `,` $offset `,` $width attr-dict `:` type($value)",
    results(
        shuffle_result,
        valid
    ),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("mode" = C::DialectCases(
        "gpu.shuffle_mode",
        Pick::OneOf(&[
            "xor",
            "up",
            "down",
            "idx"
        ])
    )),
    kinds(
        operands = [
            K::Any,
            K::Integer,
            K::Integer
        ],
        results = [
            K::Any,
            K::Integer
        ]
    ),
    types(
        "value" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat,
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ]),
        "offset" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "width" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "shuffleResult" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat,
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ]),
        "valid" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    ),
    matches("all of {value, shuffleResult} have same type" = Same(
        What::Type,
        &[
            "value",
            "shuffleResult"
        ]
    ))
)]
pub struct ShuffleOp<'a> {
    #[slot(shuffle_result)]
    pub value: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(width_ty)]
    pub width: ValueId,
    #[attr(dialect = "gpu<shuffle_mode")]
    pub mode: Attribute<'a>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub width_ty: Type<'a>,
    #[dtype(name = "shuffleResult")]
    pub shuffle_result: Type<'a>,
    #[dtype(is = i1)]
    pub valid: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shuffle_accept_0 {
            input: r#"func.func @gpu_shuffle_unsupported(%arg0 : vector<4xf16>) -> vector<4xf16> {
  %offset = arith.constant 4 : i32
  %width = arith.constant 64 : i32
  %shfl, %pred = gpu.shuffle xor %arg0, %offset, %width : vector<4xf16>
  return %shfl : vector<4xf16>
}
"#,
            custom: r#"module {
  func.func @gpu_shuffle_unsupported(%arg0: vector<4xf16>) -> vector<4xf16> {
    %c4_i32 = arith.constant 4 : i32
    %c64_i32 = arith.constant 64 : i32
    %shuffleResult, %valid = gpu.shuffle xor %arg0, %c4_i32, %c64_i32 : vector<4xf16>
    return %shuffleResult : vector<4xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>) -> vector<4xf16>, sym_name = "gpu_shuffle_unsupported"}> ({
  ^bb0(%arg0: vector<4xf16>):
    %0 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 64 : i32}> : () -> i32
    %2:2 = "gpu.shuffle"(%arg0, %0, %1) <{mode = #gpu<shuffle_mode xor>}> : (vector<4xf16>, i32, i32) -> (vector<4xf16>, i1)
    "func.return"(%2#0) : (vector<4xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shuffle_accept_1 {
            input: r#"module {
  func.func @shuffleF64(%sz : index, %value: f64, %offset: i32, %width: i32, %mem: memref<f64, 1>) {
    gpu.launch blocks(%bx, %by, %bz) in (%grid_x = %sz, %grid_y = %sz, %grid_z = %sz)
               threads(%tx, %ty, %tz) in (%block_x = %sz, %block_y = %sz, %block_z = %sz) {
      %shfl, %pred = gpu.shuffle xor %value, %offset, %width : f64
      memref.store %shfl, %mem[]  : memref<f64, 1>
      gpu.terminator
    }
    return
  }
}
"#,
            custom: r#"module {
  func.func @shuffleF64(%arg0: index, %arg1: f64, %arg2: i32, %arg3: i32, %arg4: memref<f64, 1>) {
    gpu.launch blocks(%arg5, %arg6, %arg7) in (%arg11 = %arg0, %arg12 = %arg0, %arg13 = %arg0) threads(%arg8, %arg9, %arg10) in (%arg14 = %arg0, %arg15 = %arg0, %arg16 = %arg0) {
      %shuffleResult, %valid = gpu.shuffle xor %arg1, %arg2, %arg3 : f64
      memref.store %shuffleResult, %arg4[] : memref<f64, 1>
      gpu.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, f64, i32, i32, memref<f64, 1>) -> (), sym_name = "shuffleF64"}> ({
  ^bb0(%arg0: index, %arg1: f64, %arg2: i32, %arg3: i32, %arg4: memref<f64, 1>):
    "gpu.launch"(%arg0, %arg0, %arg0, %arg0, %arg0, %arg0) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index, %arg14: index, %arg15: index, %arg16: index):
      %0:2 = "gpu.shuffle"(%arg1, %arg2, %arg3) <{mode = #gpu<shuffle_mode xor>}> : (f64, i32, i32) -> (f64, i1)
      "memref.store"(%0#0, %arg4) : (f64, memref<f64, 1>) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shuffle_accept_2 {
            input: r#"module {
  func.func @shuffleI64(%sz : index, %value: i64, %offset: i32, %width: i32, %mem: memref<i64, 1>) {
    gpu.launch blocks(%bx, %by, %bz) in (%grid_x = %sz, %grid_y = %sz, %grid_z = %sz)
               threads(%tx, %ty, %tz) in (%block_x = %sz, %block_y = %sz, %block_z = %sz) {
      %shfl, %pred = gpu.shuffle xor %value, %offset, %width : i64
      memref.store %shfl, %mem[]  : memref<i64, 1>
      gpu.terminator
    }
    return
  }
}
"#,
            custom: r#"module {
  func.func @shuffleI64(%arg0: index, %arg1: i64, %arg2: i32, %arg3: i32, %arg4: memref<i64, 1>) {
    gpu.launch blocks(%arg5, %arg6, %arg7) in (%arg11 = %arg0, %arg12 = %arg0, %arg13 = %arg0) threads(%arg8, %arg9, %arg10) in (%arg14 = %arg0, %arg15 = %arg0, %arg16 = %arg0) {
      %shuffleResult, %valid = gpu.shuffle xor %arg1, %arg2, %arg3 : i64
      memref.store %shuffleResult, %arg4[] : memref<i64, 1>
      gpu.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, i64, i32, i32, memref<i64, 1>) -> (), sym_name = "shuffleI64"}> ({
  ^bb0(%arg0: index, %arg1: i64, %arg2: i32, %arg3: i32, %arg4: memref<i64, 1>):
    "gpu.launch"(%arg0, %arg0, %arg0, %arg0, %arg0, %arg0) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index, %arg14: index, %arg15: index, %arg16: index):
      %0:2 = "gpu.shuffle"(%arg1, %arg2, %arg3) <{mode = #gpu<shuffle_mode xor>}> : (i64, i32, i32) -> (i64, i1)
      "memref.store"(%0#0, %arg4) : (i64, memref<i64, 1>) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
