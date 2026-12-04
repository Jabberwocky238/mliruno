#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_neon.intr.sdot`: sdot op
///
/// Signed integer addition of dot product (vector). This instruction performs
/// the following operation on signed integer vectors: res = dot(b, c) + a,
/// where vector operands are partitioned into groups of four elements.
///
/// Source:
/// https://developer.arm.com/architectures/instruction-sets/simd-isas/neon/intrinsics
#[mlir::op(
    "arm_neon.intr.sdot",
    format = "$a `,` $b `,` $c attr-dict `:` type($b) `,` type($c) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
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
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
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
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    16
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ]),
        "c" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    16
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ]),
        "res" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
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
    matches(
        "all of {b, c} have same type" = Same(
            What::Type,
            &[
                "b",
                "c"
            ]
        ),
        "all of {a, res} have same type" = Same(
            What::Type,
            &[
                "a",
                "res"
            ]
        )
    )
)]
pub struct SdotOp<'a> {
    #[slot(res)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(b_ty)]
    pub c: ValueId,
    pub b_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_sdot_accept_0 {
            input: r#"func.func @arm_neon_sdot(%a: vector<2xi32>, %b: vector<8xi8>, %c: vector<8xi8>) -> vector<2xi32> {
  %0 = arm_neon.intr.sdot %a, %b, %c : vector<8xi8>, vector<8xi8> to vector<2xi32>
  return %0 : vector<2xi32>
}
"#,
            custom: r#"module {
  func.func @arm_neon_sdot(%arg0: vector<2xi32>, %arg1: vector<8xi8>, %arg2: vector<8xi8>) -> vector<2xi32> {
    %0 = arm_neon.intr.sdot %arg0, %arg1, %arg2 : vector<8xi8>, vector<8xi8> to vector<2xi32>
    return %0 : vector<2xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xi32>, vector<8xi8>, vector<8xi8>) -> vector<2xi32>, sym_name = "arm_neon_sdot"}> ({
  ^bb0(%arg0: vector<2xi32>, %arg1: vector<8xi8>, %arg2: vector<8xi8>):
    %0 = "arm_neon.intr.sdot"(%arg0, %arg1, %arg2) : (vector<2xi32>, vector<8xi8>, vector<8xi8>) -> vector<2xi32>
    "func.return"(%0) : (vector<2xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intr_sdot_accept_1 {
            input: r#"llvm.func @arm_neon_sdot_8_i8i8(%a: vector<2xi32>, %b: vector<8xi8>, %c: vector<8xi8>) -> vector<2xi32> {
  %0 = arm_neon.intr.sdot %a, %b, %c : vector<8xi8>, vector<8xi8> to vector<2xi32>
  llvm.return %0 : vector<2xi32>
}
"#,
            custom: r#"module {
  llvm.func @arm_neon_sdot_8_i8i8(%arg0: vector<2xi32>, %arg1: vector<8xi8>, %arg2: vector<8xi8>) -> vector<2xi32> {
    %0 = arm_neon.intr.sdot %arg0, %arg1, %arg2 : vector<8xi8>, vector<8xi8> to vector<2xi32>
    llvm.return %0 : vector<2xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi32> (vector<2xi32>, vector<8xi8>, vector<8xi8>)>, linkage = #llvm.linkage<external>, sym_name = "arm_neon_sdot_8_i8i8", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi32>, %arg1: vector<8xi8>, %arg2: vector<8xi8>):
    %0 = "arm_neon.intr.sdot"(%arg0, %arg1, %arg2) : (vector<2xi32>, vector<8xi8>, vector<8xi8>) -> vector<2xi32>
    "llvm.return"(%0) : (vector<2xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intr_sdot_accept_2 {
            input: r#"llvm.func @arm_neon_sdot_16_i8i8(%a: vector<4xi32>, %b: vector<16xi8>, %c: vector<16xi8>) -> vector<4xi32> {
  %0 = arm_neon.intr.sdot %a, %b, %c : vector<16xi8>, vector<16xi8> to vector<4xi32>
  llvm.return %0 : vector<4xi32>
}
"#,
            custom: r#"module {
  llvm.func @arm_neon_sdot_16_i8i8(%arg0: vector<4xi32>, %arg1: vector<16xi8>, %arg2: vector<16xi8>) -> vector<4xi32> {
    %0 = arm_neon.intr.sdot %arg0, %arg1, %arg2 : vector<16xi8>, vector<16xi8> to vector<4xi32>
    llvm.return %0 : vector<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xi32> (vector<4xi32>, vector<16xi8>, vector<16xi8>)>, linkage = #llvm.linkage<external>, sym_name = "arm_neon_sdot_16_i8i8", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: vector<16xi8>, %arg2: vector<16xi8>):
    %0 = "arm_neon.intr.sdot"(%arg0, %arg1, %arg2) : (vector<4xi32>, vector<16xi8>, vector<16xi8>) -> vector<4xi32>
    "llvm.return"(%0) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
