#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.load_tile_slice`: Tile slice load and update operation
///
/// Loads a 1D tile slice from memory into a 2D SME "virtual tile". The tile
/// slice is defined by the dimension of the 2D scalable vector type pointed by
/// the index. A tile slice index describes where in the input tile the tile
/// slice is loaded to. An optional tile slice layout attribute specifies
/// whether the tile slice being loaded at the given index is horizontal
/// (default) or vertical. The updated tile is returned as the result.
///
/// The slice of memory read is defined by a base and indices and must be
/// contiguous. The memref must be either rank 1 or rank 2, have dynamic
/// dimensions since the operation is scalable, and the element type must be a
/// scalar that matches the element type of the result.
///
/// The provided `mask` is used to specify which elements of the tile slice
/// will be loaded.
///
/// Example 1: Load a vector<[16]xi8> tile slice from memory into tile horizontally (default) at given index.
/// ```mlir
/// %tile_update = arm_sme.load_tile_slice %base[%c0], %mask, %tile, %tile_slice_index : memref<?x?xi8>, vector<[16]xi1>, vector<[16]x[16]xi8>
/// ```
///
/// Example 2: Load a vector<[4]xf32> tile slice from memory into tile vertically at given index.
/// ```mlir
/// %tile_update = arm_sme.load_tile_slice %base[%c0], %mask, %tile, %tile_slice_index layout<vertical> : memref<?x?xf32>, vector<[4]xi1>, vector<[4]x[4]xf32>
/// ```
///
/// Example 3: Load a vector<[1]xi128> tile slice from memory into tile vertically at given index.
/// ```mlir
/// %tile_update = arm_sme.load_tile_slice %base[%c0], %mask, %tile, %tile_slice_index layout<vertical> : memref<?x?xi128>, vector<[1]xi1>, vector<[1]x[1]xi128>
/// ```
#[mlir::op(
    "arm_sme.load_tile_slice",
    format = "$base `[` $indices `]` `,` $mask `,` $tile `,` $tile_slice_index (`layout` `` $layout^)? attr-dict `:` type($base) `,` type($mask) `,` type($result)",
    results(result),
    effects(read(operand = 0)),
    ods("layout" = C::DialectCases(
        "arm_sme.layout",
        Pick::OneOf(&[
            "horizontal",
            "vertical"
        ])
    )),
    types(
        "base" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "mask" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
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
        "indices" = Tp::Index,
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
        "all of {tile, base} have same element type" = Same(
            What::Elem,
            &[
                "tile",
                "base"
            ]
        ),
        "all of {tile, result} have same type" = Same(
            What::Type,
            &[
                "tile",
                "result"
            ]
        ),
        "`mask` has i1 element type and the shape is a slice of `result`" = With(
            "result",
            "mask",
            Xf::DropFrontI1
        )
    )
)]
pub struct LoadTileSliceOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(result)]
    pub tile: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[attr(dialect = "arm_sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(is = index)]
    pub tile_slice_index_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept load_tile_slice_accept_0 {
            input: r#"func.func @arm_sme_load_tile_slice_hor_i16(%src : memref<?x?xi16>, %mask : vector<[8]xi1>, %tile : vector<[8]x[8]xi16>, %tile_slice_index : index) {
  %c0 = arith.constant 0 : index
  %tile_update = arm_sme.load_tile_slice %src[%c0], %mask, %tile, %tile_slice_index : memref<?x?xi16>, vector<[8]xi1>, vector<[8]x[8]xi16>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_load_tile_slice_hor_i16(%arg0: memref<?x?xi16>, %arg1: vector<[8]xi1>, %arg2: vector<[8]x[8]xi16>, %arg3: index) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.load_tile_slice %arg0[%c0], %arg1, %arg2, %arg3 : memref<?x?xi16>, vector<[8]xi1>, vector<[8]x[8]xi16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi16>, vector<[8]xi1>, vector<[8]x[8]xi16>, index) -> (), sym_name = "arm_sme_load_tile_slice_hor_i16"}> ({
  ^bb0(%arg0: memref<?x?xi16>, %arg1: vector<[8]xi1>, %arg2: vector<[8]x[8]xi16>, %arg3: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.load_tile_slice"(%arg0, %arg1, %arg2, %0, %arg3) <{layout = #arm_sme.layout<horizontal>}> : (memref<?x?xi16>, vector<[8]xi1>, vector<[8]x[8]xi16>, index, index) -> vector<[8]x[8]xi16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_tile_slice_accept_1 {
            input: r#"func.func @arm_sme_load_tile_slice_hor_i32(%src : memref<?x?xi32>, %mask : vector<[4]xi1>, %tile : vector<[4]x[4]xi32>, %tile_slice_index : index) {
  %c0 = arith.constant 0 : index
  %tile_update = arm_sme.load_tile_slice %src[%c0], %mask, %tile, %tile_slice_index : memref<?x?xi32>, vector<[4]xi1>, vector<[4]x[4]xi32>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_load_tile_slice_hor_i32(%arg0: memref<?x?xi32>, %arg1: vector<[4]xi1>, %arg2: vector<[4]x[4]xi32>, %arg3: index) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.load_tile_slice %arg0[%c0], %arg1, %arg2, %arg3 : memref<?x?xi32>, vector<[4]xi1>, vector<[4]x[4]xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi32>, vector<[4]xi1>, vector<[4]x[4]xi32>, index) -> (), sym_name = "arm_sme_load_tile_slice_hor_i32"}> ({
  ^bb0(%arg0: memref<?x?xi32>, %arg1: vector<[4]xi1>, %arg2: vector<[4]x[4]xi32>, %arg3: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.load_tile_slice"(%arg0, %arg1, %arg2, %0, %arg3) <{layout = #arm_sme.layout<horizontal>}> : (memref<?x?xi32>, vector<[4]xi1>, vector<[4]x[4]xi32>, index, index) -> vector<[4]x[4]xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_tile_slice_accept_2 {
            input: r#"func.func @arm_sme_load_tile_slice_hor_i64(%src : memref<?x?xi64>, %mask : vector<[2]xi1>, %tile : vector<[2]x[2]xi64>, %tile_slice_index : index) {
  %c0 = arith.constant 0 : index
  %tile_update = arm_sme.load_tile_slice %src[%c0], %mask, %tile, %tile_slice_index : memref<?x?xi64>, vector<[2]xi1>, vector<[2]x[2]xi64>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_load_tile_slice_hor_i64(%arg0: memref<?x?xi64>, %arg1: vector<[2]xi1>, %arg2: vector<[2]x[2]xi64>, %arg3: index) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.load_tile_slice %arg0[%c0], %arg1, %arg2, %arg3 : memref<?x?xi64>, vector<[2]xi1>, vector<[2]x[2]xi64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi64>, vector<[2]xi1>, vector<[2]x[2]xi64>, index) -> (), sym_name = "arm_sme_load_tile_slice_hor_i64"}> ({
  ^bb0(%arg0: memref<?x?xi64>, %arg1: vector<[2]xi1>, %arg2: vector<[2]x[2]xi64>, %arg3: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.load_tile_slice"(%arg0, %arg1, %arg2, %0, %arg3) <{layout = #arm_sme.layout<horizontal>}> : (memref<?x?xi64>, vector<[2]xi1>, vector<[2]x[2]xi64>, index, index) -> vector<[2]x[2]xi64>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify load_tile_slice_reject_verify_3 {
            input: r#"func.func @arm_sme_load_tile_slice__bad_mask_type(%src : memref<?x?xi8>, %mask : vector<[2]xi1>, %tile : vector<[16]x[16]xi8>, %tile_slice_index : index) {
  %c0 = arith.constant 0 : index
  %tile_update = arm_sme.load_tile_slice %src[%c0], %mask, %tile, %tile_slice_index : memref<?x?xi8>, vector<[2]xi1>, vector<[16]x[16]xi8>
  return
}
"#,
            error: r#"'arm_sme.load_tile_slice' op failed to verify that `mask` has i1 element type and the shape is a slice of `result`"#,
        }
        reject_verify load_tile_slice_reject_verify_4 {
            input: r#"func.func @arm_sme_load_tile_slice__bad_element_type(%src : memref<?x?xi32>, %mask : vector<[16]xi1>, %tile : vector<[16]x[16]xi8>, %tile_slice_index : index) {
  %c0 = arith.constant 0 : index
  %tile_update = arm_sme.load_tile_slice %src[%c0], %mask, %tile, %tile_slice_index : memref<?x?xi32>, vector<[16]xi1>, vector<[16]x[16]xi8>
  return
}
"#,
            error: r#"'arm_sme.load_tile_slice' op failed to verify that all of {tile, base} have same element type"#,
        }
        accept load_tile_slice_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi16>, vector<[8]xi1>, vector<[8]x[8]xi16>, index) -> (), sym_name = "arm_sme_load_tile_slice_hor_i16"}> ({
  ^bb0(%arg0: memref<?x?xi16>, %arg1: vector<[8]xi1>, %arg2: vector<[8]x[8]xi16>, %arg3: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.load_tile_slice"(%arg0, %arg1, %arg2, %arg3) <{layout = #arm_sme.layout<horizontal>}> : (memref<?x?xi16>, vector<[8]xi1>, vector<[8]x[8]xi16>, index) -> vector<[8]x[8]xi16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @arm_sme_load_tile_slice_hor_i16(%arg0: memref<?x?xi16>, %arg1: vector<[8]xi1>, %arg2: vector<[8]x[8]xi16>, %arg3: index) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.load_tile_slice %arg0[], %arg1, %arg2, %arg3 : memref<?x?xi16>, vector<[8]xi1>, vector<[8]x[8]xi16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi16>, vector<[8]xi1>, vector<[8]x[8]xi16>, index) -> (), sym_name = "arm_sme_load_tile_slice_hor_i16"}> ({
  ^bb0(%arg0: memref<?x?xi16>, %arg1: vector<[8]xi1>, %arg2: vector<[8]x[8]xi16>, %arg3: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.load_tile_slice"(%arg0, %arg1, %arg2, %arg3) <{layout = #arm_sme.layout<horizontal>}> : (memref<?x?xi16>, vector<[8]xi1>, vector<[8]x[8]xi16>, index) -> vector<[8]x[8]xi16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
