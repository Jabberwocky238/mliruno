#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_neon.intr.smull`: smull roundscale op
///
/// Signed Multiply Long (vector). This instruction multiplies corresponding
/// signed integer values in the lower or upper half of the vectors of the two
/// source SIMD&FP registers, places the results in a vector, and writes the
/// vector to the destination SIMD&FP register.
///
/// Source:
/// https://developer.arm.com/architectures/instruction-sets/simd-isas/neon/intrinsics
#[mlir::op(
    "arm_neon.intr.smull",
    format = "$a `,` $b attr-dict `:` type($a) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "a" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(16),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                )
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    8
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
        ]),
        "b" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(16),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                )
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    8
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
        ]),
        "res" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(16),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Signless)
                )
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    8
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
        ])
    ),
    matches("all of {a, b} have same type" = Same(
        What::Type,
        &[
            "a",
            "b"
        ]
    ))
)]
pub struct SMullOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(a_ty)]
    pub b: ValueId,
    pub a_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_smull_accept_0 {
            input: r#"func.func @arm_neon_smull(%a: vector<8xi8>, %b: vector<8xi8>)
    -> (vector<8xi16>, vector<4xi32>, vector<2xi64>) {
  %0 = arm_neon.intr.smull %a, %b : vector<8xi8> to vector<8xi16>
  %00 = vector.extract_strided_slice %0 {offsets = [3], sizes = [4], strides = [1]}:
    vector<8xi16> to vector<4xi16>

  %1 = arm_neon.intr.smull %00, %00 : vector<4xi16> to vector<4xi32>
  %11 = vector.extract_strided_slice %1 {offsets = [1], sizes = [2], strides = [1]}:
    vector<4xi32> to vector<2xi32>

  %2 = arm_neon.intr.smull %11, %11 : vector<2xi32> to vector<2xi64>

  return %0, %1, %2 : vector<8xi16>, vector<4xi32>, vector<2xi64>
}
"#,
            custom: r#"module {
  func.func @arm_neon_smull(%arg0: vector<8xi8>, %arg1: vector<8xi8>) -> (vector<8xi16>, vector<4xi32>, vector<2xi64>) {
    %0 = arm_neon.intr.smull %arg0, %arg1 : vector<8xi8> to vector<8xi16>
    %1 = vector.extract_strided_slice %0 {offsets = [3], sizes = [4], strides = [1]} : vector<8xi16> to vector<4xi16>
    %2 = arm_neon.intr.smull %1, %1 : vector<4xi16> to vector<4xi32>
    %3 = vector.extract_strided_slice %2 {offsets = [1], sizes = [2], strides = [1]} : vector<4xi32> to vector<2xi32>
    %4 = arm_neon.intr.smull %3, %3 : vector<2xi32> to vector<2xi64>
    return %0, %2, %4 : vector<8xi16>, vector<4xi32>, vector<2xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xi8>, vector<8xi8>) -> (vector<8xi16>, vector<4xi32>, vector<2xi64>), sym_name = "arm_neon_smull"}> ({
  ^bb0(%arg0: vector<8xi8>, %arg1: vector<8xi8>):
    %0 = "arm_neon.intr.smull"(%arg0, %arg1) : (vector<8xi8>, vector<8xi8>) -> vector<8xi16>
    %1 = "vector.extract_strided_slice"(%0) <{offsets = [3], sizes = [4], strides = [1]}> : (vector<8xi16>) -> vector<4xi16>
    %2 = "arm_neon.intr.smull"(%1, %1) : (vector<4xi16>, vector<4xi16>) -> vector<4xi32>
    %3 = "vector.extract_strided_slice"(%2) <{offsets = [1], sizes = [2], strides = [1]}> : (vector<4xi32>) -> vector<2xi32>
    %4 = "arm_neon.intr.smull"(%3, %3) : (vector<2xi32>, vector<2xi32>) -> vector<2xi64>
    "func.return"(%0, %2, %4) : (vector<8xi16>, vector<4xi32>, vector<2xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intr_smull_accept_1 {
            input: r#"llvm.func @arm_neon_smull(%arg0: vector<8xi8>, %arg1: vector<8xi8>) -> !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)> {
  %0 = arm_neon.intr.smull %arg0, %arg1 : vector<8xi8> to vector<8xi16>
  %1 = llvm.shufflevector %0, %0 [3, 4, 5, 6] : vector<8xi16>

  %2 = arm_neon.intr.smull %1, %1 : vector<4xi16> to vector<4xi32>
  %3 = llvm.shufflevector %2, %2 [1, 2] : vector<4xi32>

  %4 = arm_neon.intr.smull %3, %3 : vector<2xi32> to vector<2xi64>

  %5 = llvm.mlir.undef : !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>
  %6 = llvm.insertvalue %0, %5[0] : !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>
  %7 = llvm.insertvalue %2, %6[1] : !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>
  %8 = llvm.insertvalue %4, %7[2] : !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>

  llvm.return %8 : !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>
}
"#,
            custom: r#"module {
  llvm.func @arm_neon_smull(%arg0: vector<8xi8>, %arg1: vector<8xi8>) -> !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)> {
    %0 = arm_neon.intr.smull %arg0, %arg1 : vector<8xi8> to vector<8xi16>
    %1 = llvm.shufflevector %0, %0 [3, 4, 5, 6] : vector<8xi16> 
    %2 = arm_neon.intr.smull %1, %1 : vector<4xi16> to vector<4xi32>
    %3 = llvm.shufflevector %2, %2 [1, 2] : vector<4xi32> 
    %4 = arm_neon.intr.smull %3, %3 : vector<2xi32> to vector<2xi64>
    %5 = llvm.mlir.undef : !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>
    %6 = llvm.insertvalue %0, %5[0] : !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)> 
    %7 = llvm.insertvalue %2, %6[1] : !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)> 
    %8 = llvm.insertvalue %4, %7[2] : !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)> 
    llvm.return %8 : !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)> (vector<8xi8>, vector<8xi8>)>, linkage = #llvm.linkage<external>, sym_name = "arm_neon_smull", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xi8>, %arg1: vector<8xi8>):
    %0 = "arm_neon.intr.smull"(%arg0, %arg1) : (vector<8xi8>, vector<8xi8>) -> vector<8xi16>
    %1 = "llvm.shufflevector"(%0, %0) <{mask = array<i32: 3, 4, 5, 6>}> : (vector<8xi16>, vector<8xi16>) -> vector<4xi16>
    %2 = "arm_neon.intr.smull"(%1, %1) : (vector<4xi16>, vector<4xi16>) -> vector<4xi32>
    %3 = "llvm.shufflevector"(%2, %2) <{mask = array<i32: 1, 2>}> : (vector<4xi32>, vector<4xi32>) -> vector<2xi32>
    %4 = "arm_neon.intr.smull"(%3, %3) : (vector<2xi32>, vector<2xi32>) -> vector<2xi64>
    %5 = "llvm.mlir.undef"() : () -> !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>
    %6 = "llvm.insertvalue"(%5, %0) <{position = array<i64: 0>}> : (!llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>, vector<8xi16>) -> !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>
    %7 = "llvm.insertvalue"(%6, %2) <{position = array<i64: 1>}> : (!llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>, vector<4xi32>) -> !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>
    %8 = "llvm.insertvalue"(%7, %4) <{position = array<i64: 2>}> : (!llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>, vector<2xi64>) -> !llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>
    "llvm.return"(%8) : (!llvm.struct<(vector<8xi16>, vector<4xi32>, vector<2xi64>)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
