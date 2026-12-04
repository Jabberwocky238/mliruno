#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.tile_store`: Tile store operation
///
/// Stores a 2D SME "virtual tile" to memory defined by a base and indices,
/// with the shape defined by the 2D scalable vector type of the tile being
/// stored. An optional tile slice layout attribute specifies whether the
/// slices of the tile being stored are horizontal (default) or vertical. The
/// slice of memory must be contiguous. The memref must be either rank 1 or
/// rank 2 with dynamic dimensions, since the operation is scalable, and the
/// element type must be a scalar that matches the element type of the result.
///
/// An optional `mask` may be provided, the shape of which corresponds to the
/// `tile`, and selects which elements of the tile will be stored.
///
/// Example 1: Store an 8-bit element ZA tile with horizontal (default) layout to memory (ZA0.B).
/// ```mlir
/// arm_sme.tile_store %tile, %base[%c0, %c0] : vector<[16]x[16]xi8>, memref<?x?xi8>
/// ```
///
/// Example 2: Store a FP 32-bit element ZA tile with vertical layout to memory.
/// ```mlir
/// arm_sme.tile_store %tile, %base[%c0, %c0] layout<vertical> : vector<[4]x[4]xf32>, memref<?x?xf32>
/// ```
///
/// Example 3: Store a 128-bit element ZA tile with horizontal (default) layout to memory.
/// ```mlir
/// arm_sme.tile_store %tile, %base[%c0, %c0] layout<horizontal> : vector<[1]x[1]xi128>, memref<?x?xi128>
/// ```
///
/// Example 4: Masked store a int 32-bit element ZA tile with vertical layout to memory.
/// ```mlir
/// arm_sme.tile_store %tile, %base[%c0, %c0], %mask layout<vertical> : vector<[4]x[4]xf32>, memref<?x?xf32>
/// ```
#[mlir::op(
    "arm_sme.tile_store",
    format = "$valueToStore `,` $base `[` $indices `]` (`,` $mask^)? (`layout` `` $layout^)?attr-dict `:` type($base) `,` type($valueToStore)",
    traits(AttrSizedOperandSegments),
    effects(write(operand = 1)),
    ods("layout" = C::DialectCases(
        "arm_sme.layout",
        Pick::OneOf(&[
            "horizontal",
            "vertical"
        ])
    )),
    types(
        "valueToStore" = Tp::Or(&[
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
        "base" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token)),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                2
            )
        ]),
        "indices" = Tp::Index,
        "mask" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches(
        "all of {valueToStore, base} have same element type" = Same(
            What::Elem,
            &[
                "valueToStore",
                "base"
            ]
        ),
        "mask has i1 element type and same shape as valueToStore" = With(
            "valueToStore",
            "mask",
            Xf::I1Shape
        )
    )
)]
pub struct TileStoreOp<'a> {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(mask_ty)]
    pub mask: Vec<ValueId>,
    #[attr(dialect = "arm_sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'a>>,
    pub value_to_store_ty: Type<'a>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(i1 = value_to_store_ty)]
    pub mask_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tile_store_accept_0 {
            input: r#"func.func @arm_sme_tile_store_hor_i8(%tile : vector<[16]x[16]xi8>, %dest : memref<?x?xi8>) {
  %c0 = arith.constant 0 : index
  arm_sme.tile_store %tile, %dest[%c0, %c0] : memref<?x?xi8>, vector<[16]x[16]xi8>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_tile_store_hor_i8(%arg0: vector<[16]x[16]xi8>, %arg1: memref<?x?xi8>) {
    %c0 = arith.constant 0 : index
    arm_sme.tile_store %arg0, %arg1[%c0, %c0] : memref<?x?xi8>, vector<[16]x[16]xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]x[16]xi8>, memref<?x?xi8>) -> (), sym_name = "arm_sme_tile_store_hor_i8"}> ({
  ^bb0(%arg0: vector<[16]x[16]xi8>, %arg1: memref<?x?xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.tile_store"(%arg0, %arg1, %0, %0) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 1, 2, 0>}> : (vector<[16]x[16]xi8>, memref<?x?xi8>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tile_store_accept_1 {
            input: r#"func.func @arm_sme_tile_store_hor_i16(%tile : vector<[8]x[8]xi16>, %dest : memref<?x?xi16>) {
  %c0 = arith.constant 0 : index
  arm_sme.tile_store %tile, %dest[%c0, %c0] : memref<?x?xi16>, vector<[8]x[8]xi16>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_tile_store_hor_i16(%arg0: vector<[8]x[8]xi16>, %arg1: memref<?x?xi16>) {
    %c0 = arith.constant 0 : index
    arm_sme.tile_store %arg0, %arg1[%c0, %c0] : memref<?x?xi16>, vector<[8]x[8]xi16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]x[8]xi16>, memref<?x?xi16>) -> (), sym_name = "arm_sme_tile_store_hor_i16"}> ({
  ^bb0(%arg0: vector<[8]x[8]xi16>, %arg1: memref<?x?xi16>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.tile_store"(%arg0, %arg1, %0, %0) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 1, 2, 0>}> : (vector<[8]x[8]xi16>, memref<?x?xi16>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tile_store_accept_2 {
            input: r#"func.func @arm_sme_tile_store_hor_i32(%tile : vector<[4]x[4]xi32>, %dest : memref<?x?xi32>) {
  %c0 = arith.constant 0 : index
  arm_sme.tile_store %tile, %dest[%c0, %c0] : memref<?x?xi32>, vector<[4]x[4]xi32>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_tile_store_hor_i32(%arg0: vector<[4]x[4]xi32>, %arg1: memref<?x?xi32>) {
    %c0 = arith.constant 0 : index
    arm_sme.tile_store %arg0, %arg1[%c0, %c0] : memref<?x?xi32>, vector<[4]x[4]xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x[4]xi32>, memref<?x?xi32>) -> (), sym_name = "arm_sme_tile_store_hor_i32"}> ({
  ^bb0(%arg0: vector<[4]x[4]xi32>, %arg1: memref<?x?xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.tile_store"(%arg0, %arg1, %0, %0) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 1, 2, 0>}> : (vector<[4]x[4]xi32>, memref<?x?xi32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify tile_store_reject_verify_3 {
            input: r#"func.func @arm_sme_tile_store__bad_memref_rank(%tile : vector<[16]x[16]xi8>, %dest : memref<?xi8>) {
  %c0 = arith.constant 0 : index
  arm_sme.tile_store %tile, %dest[%c0] : memref<?xi8>, vector<[16]x[16]xi8>
  return
}
"#,
            error: r#"'arm_sme.tile_store' op operand #1 must be 2D memref of any non-token type values, but got 'memref<?xi8>'"#,
        }
        reject_verify tile_store_reject_verify_4 {
            input: r#"func.func @arm_sme_tile_store__bad_element_type(%tile : vector<[16]x[16]xi8>, %dest : memref<?x?xi32>) {
  %c0 = arith.constant 0 : index
  arm_sme.tile_store %tile, %dest[%c0, %c0] : memref<?x?xi32>, vector<[16]x[16]xi8>
  return
}
"#,
            error: r#"'arm_sme.tile_store' op failed to verify that all of {valueToStore, base} have same element type"#,
        }
        accept tile_store_cover_0 {
            input: r#"func.func @arm_sme_tile_store_with_mask_ver_f32(%tile : vector<[4]x[4]xf32>, %dest : memref<?x?xf32>, %mask : vector<[4]x[4]xi1>) {
  %c0 = arith.constant 0 : index
  arm_sme.tile_store %tile, %dest[%c0, %c0], %mask layout<vertical> : memref<?x?xf32>, vector<[4]x[4]xf32>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_tile_store_with_mask_ver_f32(%arg0: vector<[4]x[4]xf32>, %arg1: memref<?x?xf32>, %arg2: vector<[4]x[4]xi1>) {
    %c0 = arith.constant 0 : index
    arm_sme.tile_store %arg0, %arg1[%c0, %c0], %arg2 layout<vertical> : memref<?x?xf32>, vector<[4]x[4]xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x[4]xf32>, memref<?x?xf32>, vector<[4]x[4]xi1>) -> (), sym_name = "arm_sme_tile_store_with_mask_ver_f32"}> ({
  ^bb0(%arg0: vector<[4]x[4]xf32>, %arg1: memref<?x?xf32>, %arg2: vector<[4]x[4]xi1>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.tile_store"(%arg0, %arg1, %0, %0, %arg2) <{layout = #arm_sme.layout<vertical>, operandSegmentSizes = array<i32: 1, 1, 2, 1>}> : (vector<[4]x[4]xf32>, memref<?x?xf32>, index, index, vector<[4]x[4]xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tile_store_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]x[16]xi8>, memref<?x?xi8>) -> (), sym_name = "arm_sme_tile_store_hor_i8"}> ({
  ^bb0(%arg0: vector<[16]x[16]xi8>, %arg1: memref<?x?xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.tile_store"(%arg0, %arg1) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 1, 0, 0>}> : (vector<[16]x[16]xi8>, memref<?x?xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @arm_sme_tile_store_hor_i8(%arg0: vector<[16]x[16]xi8>, %arg1: memref<?x?xi8>) {
    %c0 = arith.constant 0 : index
    arm_sme.tile_store %arg0, %arg1[] : memref<?x?xi8>, vector<[16]x[16]xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]x[16]xi8>, memref<?x?xi8>) -> (), sym_name = "arm_sme_tile_store_hor_i8"}> ({
  ^bb0(%arg0: vector<[16]x[16]xi8>, %arg1: memref<?x?xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.tile_store"(%arg0, %arg1) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 1, 0, 0>}> : (vector<[16]x[16]xi8>, memref<?x?xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
