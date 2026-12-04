#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.store_tile_slice`: Tile slice store operation
///
/// Stores a 1D tile slice from a 2D SME "virtual tile" into memory. The tile
/// slice is defined by the dimension of the 2D scalable vector type pointed by
/// the index. A tile slice index describes where in the input tile the tile
/// slice is stored from. An optional tile slice layout attribute specifies
/// whether the tile slice being stored from the given index is horizontal
/// (default) or vertical.
///
/// The slice of memory written is defined by a base and indices and must be
/// contiguous. The memref must be either rank 1 or rank 2, have dynamic
/// dimensions since the operation is scalable, and the element type must be a
/// scalar that matches the element type of the input tile.
///
/// The provided `mask` is used to specify which elements of the tile slice
/// will be stored.
///
/// Example 1: Store vector<[16]xi8> horizontal (default) tile slice from tile at given index to memory.
/// ```mlir
/// arm_sme.store_tile_slice %tile, %tile_slice_index, %mask, %base[%c0] : vector<[16]x[16]xi8>, vector<[16]xi1>, memref<?x?xi8>
/// ```
///
/// Example 2: Store vector<[4]xf32> vertical tile slice from tile at given index to memory.
/// ```mlir
/// arm_sme.store_tile_slice %tile, %tile_slice_index, %mask, %base[%c0] layout<vertical> : vector<[4]x[4]xf32>, vector<[4]xi1>, memref<?x?xf32>
/// ```
///
/// Example 3: Store a vector<[1]xi128> vertical tile slice from tile at given index to memory.
/// ```mlir
/// arm_sme.store_tile_slice %tile, %tile_slice_index, %mask, %base[%c0] layout<vertical> : vector<[1]x[1]xi128>, vector<[1]xi1>, memref<?x?xi128>
/// ```
#[mlir::op(
    "arm_sme.store_tile_slice",
    format = "$tile `,` $tile_slice_index `,` $mask `,` $base `[` $indices `]` (`layout` `` $layout^)? attr-dict `:` type($base) `,` type($mask) `,` type($tile)",
    effects(write(operand = 3)),
    ods("layout" = C::DialectCases(
        "arm_sme.layout",
        Pick::OneOf(&[
            "horizontal",
            "vertical"
        ])
    )),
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
        "base" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index
    ),
    matches(
        "all of {tile, base} have same element type" = Same(
            What::Elem,
            &[
                "tile",
                "base"
            ]
        ),
        "`mask` has i1 element type and the shape is a slice of `tile`" = With(
            "tile",
            "mask",
            Xf::DropFrontI1
        )
    )
)]
pub struct StoreTileSliceOp<'a> {
    #[slot(tile_ty)]
    pub tile: ValueId,
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(dialect = "arm_sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'a>>,
    pub tile_ty: Type<'a>,
    #[dtype(is = index)]
    pub tile_slice_index_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept store_tile_slice_accept_0 {
            input: r#"func.func @arm_sme_store_tile_slice_hor_i16(%tile : vector<[8]x[8]xi16>, %tile_slice_index : index, %mask : vector<[8]xi1>, %dest : memref<?x?xi16>) -> () {
  %c0 = arith.constant 0 : index
  arm_sme.store_tile_slice %tile, %tile_slice_index, %mask, %dest[%c0] : memref<?x?xi16>, vector<[8]xi1>, vector<[8]x[8]xi16>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_store_tile_slice_hor_i16(%arg0: vector<[8]x[8]xi16>, %arg1: index, %arg2: vector<[8]xi1>, %arg3: memref<?x?xi16>) {
    %c0 = arith.constant 0 : index
    arm_sme.store_tile_slice %arg0, %arg1, %arg2, %arg3[%c0] : memref<?x?xi16>, vector<[8]xi1>, vector<[8]x[8]xi16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]x[8]xi16>, index, vector<[8]xi1>, memref<?x?xi16>) -> (), sym_name = "arm_sme_store_tile_slice_hor_i16"}> ({
  ^bb0(%arg0: vector<[8]x[8]xi16>, %arg1: index, %arg2: vector<[8]xi1>, %arg3: memref<?x?xi16>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.store_tile_slice"(%arg0, %arg1, %arg2, %arg3, %0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]x[8]xi16>, index, vector<[8]xi1>, memref<?x?xi16>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_tile_slice_accept_1 {
            input: r#"func.func @arm_sme_store_tile_slice_hor_i32(%tile : vector<[4]x[4]xi32>, %tile_slice_index : index, %mask : vector<[4]xi1>, %dest : memref<?x?xi32>) -> () {
  %c0 = arith.constant 0 : index
  arm_sme.store_tile_slice %tile, %tile_slice_index, %mask, %dest[%c0] : memref<?x?xi32>, vector<[4]xi1>, vector<[4]x[4]xi32>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_store_tile_slice_hor_i32(%arg0: vector<[4]x[4]xi32>, %arg1: index, %arg2: vector<[4]xi1>, %arg3: memref<?x?xi32>) {
    %c0 = arith.constant 0 : index
    arm_sme.store_tile_slice %arg0, %arg1, %arg2, %arg3[%c0] : memref<?x?xi32>, vector<[4]xi1>, vector<[4]x[4]xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]x[4]xi32>, index, vector<[4]xi1>, memref<?x?xi32>) -> (), sym_name = "arm_sme_store_tile_slice_hor_i32"}> ({
  ^bb0(%arg0: vector<[4]x[4]xi32>, %arg1: index, %arg2: vector<[4]xi1>, %arg3: memref<?x?xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.store_tile_slice"(%arg0, %arg1, %arg2, %arg3, %0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[4]x[4]xi32>, index, vector<[4]xi1>, memref<?x?xi32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_tile_slice_accept_2 {
            input: r#"func.func @arm_sme_store_tile_slice_hor_i64(%tile : vector<[2]x[2]xi64>, %tile_slice_index : index, %mask : vector<[2]xi1>, %dest : memref<?x?xi64>) -> () {
  %c0 = arith.constant 0 : index
  arm_sme.store_tile_slice %tile, %tile_slice_index, %mask, %dest[%c0] : memref<?x?xi64>, vector<[2]xi1>, vector<[2]x[2]xi64>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_store_tile_slice_hor_i64(%arg0: vector<[2]x[2]xi64>, %arg1: index, %arg2: vector<[2]xi1>, %arg3: memref<?x?xi64>) {
    %c0 = arith.constant 0 : index
    arm_sme.store_tile_slice %arg0, %arg1, %arg2, %arg3[%c0] : memref<?x?xi64>, vector<[2]xi1>, vector<[2]x[2]xi64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[2]x[2]xi64>, index, vector<[2]xi1>, memref<?x?xi64>) -> (), sym_name = "arm_sme_store_tile_slice_hor_i64"}> ({
  ^bb0(%arg0: vector<[2]x[2]xi64>, %arg1: index, %arg2: vector<[2]xi1>, %arg3: memref<?x?xi64>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.store_tile_slice"(%arg0, %arg1, %arg2, %arg3, %0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[2]x[2]xi64>, index, vector<[2]xi1>, memref<?x?xi64>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify store_tile_slice_reject_verify_3 {
            input: r#"func.func @arm_sme_store_tile_slice__bad_mask_type(%tile : vector<[16]x[16]xi8>, %tile_slice_index : index, %mask : vector<[8]xi1>, %dest : memref<?x?xi8>) -> () {
  %c0 = arith.constant 0 : index
  arm_sme.store_tile_slice %tile, %tile_slice_index, %mask, %dest[%c0] : memref<?x?xi8>, vector<[8]xi1>, vector<[16]x[16]xi8>
  return
}
"#,
            error: r#"'arm_sme.store_tile_slice' op failed to verify that `mask` has i1 element type and the shape is a slice of `tile`"#,
        }
        reject_verify store_tile_slice_reject_verify_4 {
            input: r#"func.func @arm_sme_store_tile_slice__bad_element_type(%tile : vector<[16]x[16]xi8>, %tile_slice_index : index, %mask : vector<[16]xi1>, %dest : memref<?x?xi32>) -> () {
  %c0 = arith.constant 0 : index
  arm_sme.store_tile_slice %tile, %tile_slice_index, %mask, %dest[%c0, %c0] : memref<?x?xi32>, vector<[16]xi1>, vector<[16]x[16]xi8>
  return
}
"#,
            error: r#"'arm_sme.store_tile_slice' op failed to verify that all of {tile, base} have same element type"#,
        }
        accept store_tile_slice_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]x[8]xi16>, index, vector<[8]xi1>, memref<?x?xi16>) -> (), sym_name = "arm_sme_store_tile_slice_hor_i16"}> ({
  ^bb0(%arg0: vector<[8]x[8]xi16>, %arg1: index, %arg2: vector<[8]xi1>, %arg3: memref<?x?xi16>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.store_tile_slice"(%arg0, %arg1, %arg2, %arg3) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]x[8]xi16>, index, vector<[8]xi1>, memref<?x?xi16>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @arm_sme_store_tile_slice_hor_i16(%arg0: vector<[8]x[8]xi16>, %arg1: index, %arg2: vector<[8]xi1>, %arg3: memref<?x?xi16>) {
    %c0 = arith.constant 0 : index
    arm_sme.store_tile_slice %arg0, %arg1, %arg2, %arg3[] : memref<?x?xi16>, vector<[8]xi1>, vector<[8]x[8]xi16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]x[8]xi16>, index, vector<[8]xi1>, memref<?x?xi16>) -> (), sym_name = "arm_sme_store_tile_slice_hor_i16"}> ({
  ^bb0(%arg0: vector<[8]x[8]xi16>, %arg1: index, %arg2: vector<[8]xi1>, %arg3: memref<?x?xi16>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.store_tile_slice"(%arg0, %arg1, %arg2, %arg3) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]x[8]xi16>, index, vector<[8]xi1>, memref<?x?xi16>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
