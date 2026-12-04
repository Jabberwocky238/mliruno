#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.zero`: Creates a zero-initialized value of SME virtual tile type
///
/// Creates a new SME "virtual tile" value within a function. The contents of
/// the tile returned from this operation are zero-initialized.
///
/// Example 1: Zero an 8-bit element ZA tile.
///
/// ```mlir
/// %0 = arm_sme.zero : vector<[16]x[16]xi8>
/// ```
///
/// Example 2: Zero a 64-bit element ZA tile.
///
/// ```mlir
/// %0 = arm_sme.zero : vector<[2]x[2]xi64>
/// ```
#[mlir::op(
    "arm_sme.zero",
    format = "attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("res" = Tp::Or(&[
        Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                2
            ),
            Tp::AllScalable,
            Tp::Shape(&[
                16,
                16
            ]),
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ))
        ]),
        Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                2
            ),
            Tp::AllScalable,
            Tp::Shape(&[
                8,
                8
            ]),
            Tp::Elem(&Tp::Int(
                Some(16),
                Some(Sign::Signless)
            ))
        ]),
        Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                2
            ),
            Tp::AllScalable,
            Tp::Shape(&[
                4,
                4
            ]),
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ))
        ]),
        Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                2
            ),
            Tp::AllScalable,
            Tp::Shape(&[
                2,
                2
            ]),
            Tp::Elem(&Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ))
        ]),
        Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                2
            ),
            Tp::AllScalable,
            Tp::Shape(&[
                1,
                1
            ]),
            Tp::Elem(&Tp::Int(
                Some(128),
                Some(Sign::Signless)
            ))
        ]),
        Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                2
            ),
            Tp::AllScalable,
            Tp::Shape(&[
                8,
                8
            ]),
            Tp::Elem(&Tp::Float(FloatKind::F16))
        ]),
        Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                2
            ),
            Tp::AllScalable,
            Tp::Shape(&[
                8,
                8
            ]),
            Tp::Elem(&Tp::Float(FloatKind::BF16))
        ]),
        Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                2
            ),
            Tp::AllScalable,
            Tp::Shape(&[
                4,
                4
            ]),
            Tp::Elem(&Tp::Float(FloatKind::F32))
        ]),
        Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                2
            ),
            Tp::AllScalable,
            Tp::Shape(&[
                2,
                2
            ]),
            Tp::Elem(&Tp::Float(FloatKind::F64))
        ])
    ]))
)]
pub struct ZeroOp<'a> {
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept zero_accept_0 {
            input: r#"func.func @arm_sme_zero_i8() {
  %0 = arm_sme.zero : vector<[16]x[16]xi8>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_zero_i8() {
    %0 = arm_sme.zero : vector<[16]x[16]xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "arm_sme_zero_i8"}> ({
    %0 = "arm_sme.zero"() : () -> vector<[16]x[16]xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept zero_accept_1 {
            input: r#"func.func @arm_sme_zero_i16() {
  %0 = arm_sme.zero : vector<[8]x[8]xi16>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_zero_i16() {
    %0 = arm_sme.zero : vector<[8]x[8]xi16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "arm_sme_zero_i16"}> ({
    %0 = "arm_sme.zero"() : () -> vector<[8]x[8]xi16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept zero_accept_2 {
            input: r#"func.func @arm_sme_zero_i32() {
  %0 = arm_sme.zero : vector<[4]x[4]xi32>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_zero_i32() {
    %0 = arm_sme.zero : vector<[4]x[4]xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "arm_sme_zero_i32"}> ({
    %0 = "arm_sme.zero"() : () -> vector<[4]x[4]xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
