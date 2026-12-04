#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_neon.2d.sdot`: sdot op
///
/// The two input vectors `b` and `c` have a 2D shape, consisting of either 2
/// or 4 rows, each row having length 4. This operation computes the pair-wise
/// dot-products of the rows of `b` and `c` and accumulates them with the
/// corresponding entry of `a`:
///
/// ```text
/// res[i] := a[i] + dot_product(b[i, ...], c[i, ...])
/// ```
#[mlir::op(
    "arm_neon.2d.sdot",
    verifier,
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
pub struct Sdot2dOp<'a> {
    #[slot(res)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(b_ty)]
    pub c: ValueId,
    pub b_ty: Type<'a>,
    pub res: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for Sdot2dOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let ins: alloc::vec::Vec<&crate::Type<'_>> = ssa.operands(op).iter().map(|x| ssa.value_type(*x)).collect();
            let shape = |i: usize| match ins.get(i) {
                Some(crate::Type::Shaped(s)) => s.shape.clone(),
                _ => None,
            };
            let (Some(a), Some(b)) = (shape(0), shape(1)) else { return Ok(()) };
            let size = |d: &crate::Dim| match d {
                crate::Dim::Static(k) | crate::Dim::Scalable(k) => Some(*k),
                crate::Dim::Dynamic => None,
            };
            let why = if a.len() != 1 {
                "operand `a` should be 1-dimensional"
            } else if b.len() != 2 {
                "operand `b` should be 2-dimensional"
            } else if size(&b[1]) != Some(4) {
                "operand `b` should have 4 columns"
            } else if size(&b[0]) != size(&a[0]) {
                "operand `b` should have as many rows as the size of operand `a`"
            } else {
                return Ok(());
            };
            return Err(alloc::format!("failed to verify that {why}"));
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept op_2d_sdot_accept_0 {
            input: r#"func.func @arm_neon_sdot2d_4x4_i8i8(%a: vector<4xi32>, %b: vector<4x4xi8>, %c: vector<4x4xi8>) -> vector<4xi32> {
  %0 = arm_neon.2d.sdot %a, %b, %c : vector<4x4xi8>, vector<4x4xi8> to vector<4xi32>
  return %0 : vector<4xi32>
}

func.func @arm_neon_sdot2d_2x4_i8i8(%a: vector<2xi32>, %b: vector<2x4xi8>, %c: vector<2x4xi8>) -> vector<2xi32> {
  %0 = arm_neon.2d.sdot %a, %b, %c : vector<2x4xi8>, vector<2x4xi8> to vector<2xi32>
  return %0 : vector<2xi32>
}
"#,
            custom: r#"module {
  func.func @arm_neon_sdot2d_4x4_i8i8(%arg0: vector<4xi32>, %arg1: vector<4x4xi8>, %arg2: vector<4x4xi8>) -> vector<4xi32> {
    %0 = arm_neon.2d.sdot %arg0, %arg1, %arg2 : vector<4x4xi8>, vector<4x4xi8> to vector<4xi32>
    return %0 : vector<4xi32>
  }
  func.func @arm_neon_sdot2d_2x4_i8i8(%arg0: vector<2xi32>, %arg1: vector<2x4xi8>, %arg2: vector<2x4xi8>) -> vector<2xi32> {
    %0 = arm_neon.2d.sdot %arg0, %arg1, %arg2 : vector<2x4xi8>, vector<2x4xi8> to vector<2xi32>
    return %0 : vector<2xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>, vector<4x4xi8>, vector<4x4xi8>) -> vector<4xi32>, sym_name = "arm_neon_sdot2d_4x4_i8i8"}> ({
  ^bb0(%arg3: vector<4xi32>, %arg4: vector<4x4xi8>, %arg5: vector<4x4xi8>):
    %1 = "arm_neon.2d.sdot"(%arg3, %arg4, %arg5) : (vector<4xi32>, vector<4x4xi8>, vector<4x4xi8>) -> vector<4xi32>
    "func.return"(%1) : (vector<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi32>, vector<2x4xi8>, vector<2x4xi8>) -> vector<2xi32>, sym_name = "arm_neon_sdot2d_2x4_i8i8"}> ({
  ^bb0(%arg0: vector<2xi32>, %arg1: vector<2x4xi8>, %arg2: vector<2x4xi8>):
    %0 = "arm_neon.2d.sdot"(%arg0, %arg1, %arg2) : (vector<2xi32>, vector<2x4xi8>, vector<2x4xi8>) -> vector<2xi32>
    "func.return"(%0) : (vector<2xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify op_2d_sdot_reject_verify_1 {
            input: r#"func.func @b_is_3d(%a : vector<4xi32>, %b : vector<1x4x4xi8>) -> vector<4xi32> {
    %0 = arm_neon.2d.sdot %a, %b, %b : vector<1x4x4xi8>, vector<1x4x4xi8> to vector<4xi32>
    return %0 : vector<4xi32>
}
"#,
            error: r#"'arm_neon.2d.sdot' op failed to verify that operand `b` should be 2-dimensional"#,
        }
        reject_verify op_2d_sdot_reject_verify_2 {
            input: r#"func.func @a_is_2d(%a : vector<2x2xi32>, %b : vector<4x4xi8>) -> vector<2x2xi32> {
    %0 = arm_neon.2d.sdot %a, %b, %b : vector<4x4xi8>, vector<4x4xi8> to vector<2x2xi32>
    return %0 : vector<2x2xi32>
}
"#,
            error: r#"'arm_neon.2d.sdot' op failed to verify that operand `a` should be 1-dimensional"#,
        }
    }
}
