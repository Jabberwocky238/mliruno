#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.extract_tile_slice`: Extract 1-D scalable vector from slice of 2-D tile
///
/// Extracts a 1-D scalable slice from a 2-D scalable tile at the given index.
/// A tile slice is a 1-D vector of horizontally or vertically contiguous
/// elements within a ZA tile.
///
/// An optional tile slice layout attribute specifies whether the tile slice is
/// horizontal (default) or vertical.
///
/// Example 1: Extract `vector<[16]xi8>` from tile horizontally at the given index.
/// ```mlir
/// %slice = arm_sme.extract_tile_slice %tile[%tile_slice_index] : vector<[16]xi8> from vector<[16]x[16]xi8>
/// ```
///
/// Example 2: Extract `vector<[2]xf64>` from tile vertically at the given index.
/// ```mlir
/// %slice = arm_sme.extract_tile_slice %tile[%tile_slice_index] layout<vertical> : vector<[2]xf64> from vector<[2]x[2]xf64>
/// ```
#[mlir::op(
    "arm_sme.extract_tile_slice",
    format = "$tile `[` $tile_slice_index `]` (`layout` `` $layout^)? attr-dict `:` type($result) `from` type($tile)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("layout" = C::DialectCases(
        "arm_sme.layout",
        Pick::OneOf(&[
            "horizontal",
            "vertical"
        ])
    )),
    kinds(
        operands = [
            K::Any,
            K::Index
        ],
        results = [K::Vector]
    ),
    types(
        "tile" = Tp::Or(&[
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
        ]),
        "tile_slice_index" = Tp::Index,
        "result" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Rank(
                Cmp::Eq,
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
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(128),
                    Some(Sign::Signless)
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64)
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    16
                ),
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
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    1
                )
            ])
        ])
    ),
    matches("type of 'result' matches type of 'tile' slice" = With(
        "tile",
        "result",
        Xf::DropFront
    ))
)]
pub struct ExtractTileSliceOp<'a> {
    #[slot(tile_ty)]
    pub tile: ValueId,
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[attr(dialect = "arm_sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'a>>,
    pub tile_ty: Type<'a>,
    #[dtype(is = index)]
    pub tile_slice_index_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extract_tile_slice_accept_0 {
            input: r#"func.func @arm_sme_extract_tile_slice_i16(%tile : vector<[8]x[8]xi16>, %tile_slice_index : index) -> vector<[8]xi16> {
  %slice = arm_sme.extract_tile_slice %tile[%tile_slice_index] : vector<[8]xi16> from vector<[8]x[8]xi16>
  return %slice : vector<[8]xi16>
}
"#,
            custom: r#"module {
  func.func @arm_sme_extract_tile_slice_i16(%arg0: vector<[8]x[8]xi16>, %arg1: index) -> vector<[8]xi16> {
    %0 = arm_sme.extract_tile_slice %arg0[%arg1] : vector<[8]xi16> from vector<[8]x[8]xi16>
    return %0 : vector<[8]xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]x[8]xi16>, index) -> vector<[8]xi16>, sym_name = "arm_sme_extract_tile_slice_i16"}> ({
  ^bb0(%arg0: vector<[8]x[8]xi16>, %arg1: index):
    %0 = "arm_sme.extract_tile_slice"(%arg0, %arg1) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]x[8]xi16>, index) -> vector<[8]xi16>
    "func.return"(%0) : (vector<[8]xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_tile_slice_accept_1 {
            input: r#"func.func @arm_sme_extract_tile_slice_i32(%tile : vector<[4]x[4]xi32>, %tile_slice_index : index) -> vector<[4]xi32> {
  %slice = arm_sme.extract_tile_slice %tile[%tile_slice_index] : vector<[4]xi32> from vector<[4]x[4]xi32>
  return %slice : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_extract_tile_slice_i32(%arg0: vector<[4]x[4]xi32>, %arg1: index) -> vector<[4]xi32> {
    %0 = arm_sme.extract_tile_slice %arg0[%arg1] : vector<[4]xi32> from vector<[4]x[4]xi32>
    return %0 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x[4]xi32>, index) -> vector<[4]xi32>, sym_name = "arm_sme_extract_tile_slice_i32"}> ({
  ^bb0(%arg0: vector<[4]x[4]xi32>, %arg1: index):
    %0 = "arm_sme.extract_tile_slice"(%arg0, %arg1) <{layout = #arm_sme.layout<horizontal>}> : (vector<[4]x[4]xi32>, index) -> vector<[4]xi32>
    "func.return"(%0) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_tile_slice_accept_2 {
            input: r#"func.func @arm_sme_extract_tile_slice_i64(%tile : vector<[2]x[2]xi64>, %tile_slice_index : index) -> vector<[2]xi64> {
  %slice = arm_sme.extract_tile_slice %tile[%tile_slice_index] : vector<[2]xi64> from vector<[2]x[2]xi64>
  return %slice : vector<[2]xi64>
}
"#,
            custom: r#"module {
  func.func @arm_sme_extract_tile_slice_i64(%arg0: vector<[2]x[2]xi64>, %arg1: index) -> vector<[2]xi64> {
    %0 = arm_sme.extract_tile_slice %arg0[%arg1] : vector<[2]xi64> from vector<[2]x[2]xi64>
    return %0 : vector<[2]xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[2]x[2]xi64>, index) -> vector<[2]xi64>, sym_name = "arm_sme_extract_tile_slice_i64"}> ({
  ^bb0(%arg0: vector<[2]x[2]xi64>, %arg1: index):
    %0 = "arm_sme.extract_tile_slice"(%arg0, %arg1) <{layout = #arm_sme.layout<horizontal>}> : (vector<[2]x[2]xi64>, index) -> vector<[2]xi64>
    "func.return"(%0) : (vector<[2]xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify extract_tile_slice_reject_verify_3 {
            input: r#"func.func @arm_sme_extract_tile_slice__bad_result_length(%tile : vector<[4]x[4]xf32>, %tile_slice_index : index) -> vector<[2]xf32> {
  %0 = arm_sme.extract_tile_slice %tile[%tile_slice_index] : vector<[2]xf32> from vector<[4]x[4]xf32>
  return %0 : vector<[2]xf32>
}
"#,
            error: r#"'arm_sme.extract_tile_slice' op failed to verify that type of 'result' matches type of 'tile' slice"#,
        }
        reject_verify extract_tile_slice_reject_verify_4 {
            input: r#"func.func @arm_sme_extract_tile_slice__bad_result_element_type(%tile : vector<[4]x[4]xf32>, %tile_slice_index : index) -> vector<[4]xf64> {
  %0 = arm_sme.extract_tile_slice %tile[%tile_slice_index] : vector<[4]xf64> from vector<[4]x[4]xf32>
  return %0 : vector<[4]xf64>
}
"#,
            error: r#"'arm_sme.extract_tile_slice' op failed to verify that type of 'result' matches type of 'tile' slice"#,
        }
    }
}
