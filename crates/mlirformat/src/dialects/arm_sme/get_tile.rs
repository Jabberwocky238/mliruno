#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.get_tile`: Creates an undefined value of SME virtual tile type
///
/// Creates a new SME "virtual tile" value within a function. The contents of
/// the tile returned from this operation are undefined.
///
/// Example 1:
///
/// ```mlir
/// // Create an 8-bit element "virtual tile" value:
/// %za0_b = arm_sme.get_tile: vector<[16]x[16]xi8>
/// ```
///
/// Example 2:
///
/// ```mlir
/// // Create two 16-bit element "virtual tiles" values:
/// %za0_h = arm_sme.get_tile : vector<[8]x[8]xi16>
/// %za1_h = arm_sme.get_tile : vector<[8]x[8]xi16>
/// ```
///
/// Example 3:
/// ```mlir
/// // Create an 128-bit element "virtual tile" value:
/// %za0_q = arm_sme.get_tile : vector<[1]x[1]xi128>
/// ```
#[mlir::op(
    "arm_sme.get_tile",
    format = "attr-dict `:` type($tile)",
    results(tile),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("tile" = Tp::Or(&[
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
pub struct GetTileOp<'a> {
    pub tile: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_tile_accept_0 {
            input: r#"func.func @arm_sme_get_tile_i8() {
  %0 = arm_sme.get_tile : vector<[16]x[16]xi8>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_get_tile_i8() {
    %0 = arm_sme.get_tile : vector<[16]x[16]xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "arm_sme_get_tile_i8"}> ({
    %0 = "arm_sme.get_tile"() : () -> vector<[16]x[16]xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept get_tile_accept_1 {
            input: r#"func.func @arm_sme_get_tile_i16() {
  %0 = arm_sme.get_tile : vector<[8]x[8]xi16>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_get_tile_i16() {
    %0 = arm_sme.get_tile : vector<[8]x[8]xi16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "arm_sme_get_tile_i16"}> ({
    %0 = "arm_sme.get_tile"() : () -> vector<[8]x[8]xi16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept get_tile_accept_2 {
            input: r#"func.func @arm_sme_get_tile_i32() {
  %0 = arm_sme.get_tile : vector<[4]x[4]xi32>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_get_tile_i32() {
    %0 = arm_sme.get_tile : vector<[4]x[4]xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "arm_sme_get_tile_i32"}> ({
    %0 = "arm_sme.get_tile"() : () -> vector<[4]x[4]xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify get_tile_reject_verify_3 {
            input: r#"func.func @arm_sme_get_tile__bad_vector_type_rank_1() -> vector<[16]xi8> {
  %0 = arm_sme.get_tile : vector<[16]xi8>
  return %0 : vector<[16]xi8>
}
"#,
            error: r#"'arm_sme.get_tile' op result #0 must be a vector type that fits into a SME tile, but got 'vector<[16]xi8>'"#,
        }
        reject_verify get_tile_reject_verify_4 {
            input: r#"func.func @arm_sme_get_tile__bad_vector_type_i4() -> vector<[16]x[16]xi4> {
  %0 = arm_sme.get_tile : vector<[16]x[16]xi4>
  return %0 : vector<[16]x[16]xi4>
}
"#,
            error: r#"'arm_sme.get_tile' op result #0 must be a vector type that fits into a SME tile, but got 'vector<[16]x[16]xi4>'"#,
        }
    }
}
