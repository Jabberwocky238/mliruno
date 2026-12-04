#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.insert_tile_slice`: Insert 1-D scalable vector into slice of 2-D tile
///
/// Inserts a 1-D scalable vector into a slice of a 2-D scalable vector tile at
/// the given index. The type of the 1-D scalable vector to be inserted must
/// match the type of the tile slice. A tile slice is a 1-D vector of
/// horizontally or vertically contiguous elements within a ZA tile. The updated
/// tile is returned as the result.
///
/// An optional tile slice layout attribute specifies whether the tile slice is
/// horizontal (default) or vertical.
///
/// Example 1: Insert `vector<[16]xi8>` into tile horizontally at the given index.
/// ```mlir
/// %tile_update = arm_sme.insert_tile_slice %vector, %tile[%tile_slice_index] : vector<[16]xi8> into vector<[16]x[16]xi8>
/// ```
///
/// Example 2: Insert `vector<[2]xf64>` into tile vertically at the given index.
/// ```mlir
/// %tile_update = arm_sme.insert_tile_slice %vector, %tile[%tile_slice_index] layout<vertical> : vector<[2]xf64> into vector<[2]x[2]xf64>
/// ```
#[mlir::op(
    "arm_sme.insert_tile_slice",
    format = "$vector `,` $tile `[` $tile_slice_index `]` (`layout` `` $layout^)? attr-dict `:` type($vector) `into` type($result)",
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
    kinds(operands = [
        K::Vector,
        K::Any,
        K::Index
    ]),
    types(
        "vector" = Tp::And(&[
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
        ]),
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
        "result" = Tp::Or(&[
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
        ])
    ),
    matches(
        "all of {tile, result} have same type" = Same(
            What::Type,
            &[
                "tile",
                "result"
            ]
        ),
        "type of 'vector' matches type of 'tile' slice" = With(
            "tile",
            "vector",
            Xf::SliceScalable
        )
    )
)]
pub struct InsertTileSliceOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(result)]
    pub tile: ValueId,
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[attr(dialect = "arm_sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'a>>,
    pub vector_ty: Type<'a>,
    #[dtype(is = index)]
    pub tile_slice_index_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept insert_tile_slice_accept_0 {
            input: r#"func.func @arm_sme_insert_tile_slice_i16(%vector : vector<[8]xi16>, %tile : vector<[8]x[8]xi16>, %tile_slice_index : index) -> () {
  %c0 = arith.constant 0 : index
  arm_sme.insert_tile_slice %vector, %tile[%tile_slice_index] : vector<[8]xi16> into vector<[8]x[8]xi16>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_insert_tile_slice_i16(%arg0: vector<[8]xi16>, %arg1: vector<[8]x[8]xi16>, %arg2: index) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.insert_tile_slice %arg0, %arg1[%arg2] : vector<[8]xi16> into vector<[8]x[8]xi16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]x[8]xi16>, index) -> (), sym_name = "arm_sme_insert_tile_slice_i16"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]x[8]xi16>, %arg2: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.insert_tile_slice"(%arg0, %arg1, %arg2) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]xi16>, vector<[8]x[8]xi16>, index) -> vector<[8]x[8]xi16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_tile_slice_accept_1 {
            input: r#"func.func @arm_sme_insert_tile_slice_i32(%vector : vector<[4]xi32>, %tile : vector<[4]x[4]xi32>, %tile_slice_index : index) -> () {
  %c0 = arith.constant 0 : index
  arm_sme.insert_tile_slice %vector, %tile[%tile_slice_index] : vector<[4]xi32> into vector<[4]x[4]xi32>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_insert_tile_slice_i32(%arg0: vector<[4]xi32>, %arg1: vector<[4]x[4]xi32>, %arg2: index) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.insert_tile_slice %arg0, %arg1[%arg2] : vector<[4]xi32> into vector<[4]x[4]xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi32>, vector<[4]x[4]xi32>, index) -> (), sym_name = "arm_sme_insert_tile_slice_i32"}> ({
  ^bb0(%arg0: vector<[4]xi32>, %arg1: vector<[4]x[4]xi32>, %arg2: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.insert_tile_slice"(%arg0, %arg1, %arg2) <{layout = #arm_sme.layout<horizontal>}> : (vector<[4]xi32>, vector<[4]x[4]xi32>, index) -> vector<[4]x[4]xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept insert_tile_slice_accept_2 {
            input: r#"func.func @arm_sme_insert_tile_slice_i64(%vector : vector<[2]xi64>, %tile : vector<[2]x[2]xi64>, %tile_slice_index : index) -> () {
  %c0 = arith.constant 0 : index
  arm_sme.insert_tile_slice %vector, %tile[%tile_slice_index] : vector<[2]xi64> into vector<[2]x[2]xi64>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_insert_tile_slice_i64(%arg0: vector<[2]xi64>, %arg1: vector<[2]x[2]xi64>, %arg2: index) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.insert_tile_slice %arg0, %arg1[%arg2] : vector<[2]xi64> into vector<[2]x[2]xi64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[2]xi64>, vector<[2]x[2]xi64>, index) -> (), sym_name = "arm_sme_insert_tile_slice_i64"}> ({
  ^bb0(%arg0: vector<[2]xi64>, %arg1: vector<[2]x[2]xi64>, %arg2: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.insert_tile_slice"(%arg0, %arg1, %arg2) <{layout = #arm_sme.layout<horizontal>}> : (vector<[2]xi64>, vector<[2]x[2]xi64>, index) -> vector<[2]x[2]xi64>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify insert_tile_slice_reject_verify_3 {
            input: r#"func.func @arm_sme_insert_tile_slice__bad_element_type(%vector : vector<[4]xf64>, %tile : vector<[4]x[4]xf32>, %tile_slice_index : index) -> vector<[4]x[4]xf32> {
  %c0 = arith.constant 0 : index
  %0 = arm_sme.insert_tile_slice %vector, %tile[%tile_slice_index] : vector<[4]xf64> into vector<[4]x[4]xf32>
  return %0 : vector<[4]x[4]xf32>
}
"#,
            error: r#"'arm_sme.insert_tile_slice' op failed to verify that type of 'vector' matches type of 'tile' slice"#,
        }
        reject_verify insert_tile_slice_reject_verify_4 {
            input: r#"func.func @arm_sme_insert_tile_slice_f32__bad_vector_length(%vector : vector<[8]xf32>, %tile : vector<[4]x[4]xf32>, %tile_slice_index : index) -> vector<[4]x[4]xf32> {
  %c0 = arith.constant 0 : index
  %0 = arm_sme.insert_tile_slice %vector, %tile[%tile_slice_index] : vector<[8]xf32> into vector<[4]x[4]xf32>
  return %0 : vector<[4]x[4]xf32>
}
"#,
            error: r#"'arm_sme.insert_tile_slice' op failed to verify that type of 'vector' matches type of 'tile' slice"#,
        }
    }
}
