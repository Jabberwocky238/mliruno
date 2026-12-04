#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.tile_load`: Tile load operation
///
/// Loads a 2D SME "virtual tile" from memory defined by a base and indices,
/// with the shape defined by the 2D scalable vector type of the result tile.
/// An optional tile slice layout attribute specifies whether the slices of the
/// tile being loaded are horizontal (default) or vertical. The slice of memory
/// must be contiguous. The memref must be either rank 1 or rank 2 with dynamic
/// dimensions, since the operation is scalable, and the element type must be a
/// scalar that matches the element type of the result.
///
/// An optional SSA value `padding` of the same elemental type as the MemRef is
/// provided to specify a fallback value in the case of masking.
///
/// An optional SSA value `mask` may be specified to mask out elements read
/// from the MemRef. The `mask` type is an `i1` vector with a shape that
/// matches how elements are read from the MemRef. Elements whose corresponding
/// mask element is `0` are masked out and replaced with `padding`.
///
/// If either `padding` or `mask` are specified, both must be specified.
///
/// Example 1: Load an 8-bit element ZA tile with horizontal layout (default) from memory (ZA0.B).
/// ```mlir
/// %tile = arm_sme.tile_load %base[%c0, %c0] : memref<?x?xi8>, vector<[16]x[16]xi8>
/// ```
///
/// Example 2: Load a FP 32-bit element ZA tile with vertical layout from memory.
/// ```mlir
/// %tile = arm_sme.tile_load %base[%c0, %c0] layout<vertical> : memref<?x?xf32>, vector<[4]x[4]xf32>
/// ```
///
/// Example 3: Load a 128-bit element ZA tile with horizontal layout (default) from memory.
/// ```mlir
/// %tile = arm_sme.tile_load %base[%c0, %c0] layout<horizontal> : memref<?x?xi128>, vector<[1]x[1]xi128>
/// ```
///
/// Example 4: Masked load of int 32-bit element ZA tile with horizontal layout (default) from memory.
/// ```mlir
/// %tile = arm_sme.tile_load %base[%c0, %c0], %pad, %mask : memref<?x?xf32>, vector<[4]x[4]xf32>
/// ```
#[mlir::op(
    "arm_sme.tile_load",
    format = "$base `[` $indices `]` (`,` $padding `,` $mask^)? (`layout` `` $layout^)?attr-dict `:` type($base) `,` type($result)",
    results(result),
    traits(AttrSizedOperandSegments),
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
            Tp::Elem(&Tp::Not(&Tp::Token)),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                2
            )
        ]),
        "indices" = Tp::Index,
        "padding" = Tp::Not(&Tp::Token),
        "mask" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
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
        "all of {result, base} have same element type" = Same(
            What::Elem,
            &[
                "result",
                "base"
            ]
        ),
        "padding type matches element type of result" = With(
            "result",
            "padding",
            Xf::Elem
        ),
        "mask has i1 element type and same shape as result" = With(
            "result",
            "mask",
            Xf::I1Shape
        )
    )
)]
pub struct TileLoadOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(padding_ty)]
    pub padding: Vec<ValueId>,
    #[slot(mask_ty)]
    pub mask: Vec<ValueId>,
    #[attr(dialect = "arm_sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(el = result)]
    pub padding_ty: Vec<Type<'a>>,
    #[dtype(i1 = result)]
    pub mask_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tile_load_accept_0 {
            input: r#"func.func @arm_sme_tile_load_hor_i8(%src : memref<?x?xi8>) {
  %c0 = arith.constant 0 : index
  %tile = arm_sme.tile_load %src[%c0, %c0] : memref<?x?xi8>, vector<[16]x[16]xi8>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_tile_load_hor_i8(%arg0: memref<?x?xi8>) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.tile_load %arg0[%c0, %c0] : memref<?x?xi8>, vector<[16]x[16]xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi8>) -> (), sym_name = "arm_sme_tile_load_hor_i8"}> ({
  ^bb0(%arg0: memref<?x?xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.tile_load"(%arg0, %0, %0) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 2, 0, 0>}> : (memref<?x?xi8>, index, index) -> vector<[16]x[16]xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tile_load_accept_1 {
            input: r#"func.func @arm_sme_tile_load_hor_i16(%src : memref<?x?xi16>) {
  %c0 = arith.constant 0 : index
  %tile = arm_sme.tile_load %src[%c0, %c0] : memref<?x?xi16>, vector<[8]x[8]xi16>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_tile_load_hor_i16(%arg0: memref<?x?xi16>) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.tile_load %arg0[%c0, %c0] : memref<?x?xi16>, vector<[8]x[8]xi16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi16>) -> (), sym_name = "arm_sme_tile_load_hor_i16"}> ({
  ^bb0(%arg0: memref<?x?xi16>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.tile_load"(%arg0, %0, %0) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 2, 0, 0>}> : (memref<?x?xi16>, index, index) -> vector<[8]x[8]xi16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tile_load_accept_2 {
            input: r#"func.func @arm_sme_tile_load_hor_i32(%src : memref<?x?xi32>) {
  %c0 = arith.constant 0 : index
  %tile = arm_sme.tile_load %src[%c0, %c0] : memref<?x?xi32>, vector<[4]x[4]xi32>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_tile_load_hor_i32(%arg0: memref<?x?xi32>) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.tile_load %arg0[%c0, %c0] : memref<?x?xi32>, vector<[4]x[4]xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi32>) -> (), sym_name = "arm_sme_tile_load_hor_i32"}> ({
  ^bb0(%arg0: memref<?x?xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.tile_load"(%arg0, %0, %0) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 2, 0, 0>}> : (memref<?x?xi32>, index, index) -> vector<[4]x[4]xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify tile_load_reject_verify_3 {
            input: r#"func.func @arm_sme_tile_load__bad_element_type(%src : memref<?x?xi32>) {
  %c0 = arith.constant 0 : index
  %tile = arm_sme.tile_load %src[%c0, %c0] : memref<?x?xi32>, vector<[16]x[16]xi8>
  return
}
"#,
            error: r#"'arm_sme.tile_load' op failed to verify that all of {result, base} have same element type"#,
        }
        reject_verify tile_load_reject_verify_4 {
            input: r#"func.func @arm_sme_tile_load__bad_memref_rank(%src : memref<?xf64>, %pad : f64) {
  %c0 = arith.constant 0 : index
  %tile = arm_sme.tile_load %src[%c0], %pad, : memref<?xf64>, vector<[2]x[2]xf64>
  return
}
"#,
            error: r#"'arm_sme.tile_load' op operand #0 must be 2D memref of any non-token type values, but got 'memref<?xf64>'"#,
        }
        accept tile_load_cover_0 {
            input: r#"func.func @arm_sme_tile_load_hor_pad_f64(%src : memref<?x?xf64>, %pad : f64, %mask : vector<[2]x[2]xi1>) {
  %c0 = arith.constant 0 : index
  %tile = arm_sme.tile_load %src[%c0, %c0], %pad, %mask : memref<?x?xf64>, vector<[2]x[2]xf64>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sme_tile_load_hor_pad_f64(%arg0: memref<?x?xf64>, %arg1: f64, %arg2: vector<[2]x[2]xi1>) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.tile_load %arg0[%c0, %c0], %arg1, %arg2 : memref<?x?xf64>, vector<[2]x[2]xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf64>, f64, vector<[2]x[2]xi1>) -> (), sym_name = "arm_sme_tile_load_hor_pad_f64"}> ({
  ^bb0(%arg0: memref<?x?xf64>, %arg1: f64, %arg2: vector<[2]x[2]xi1>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.tile_load"(%arg0, %0, %0, %arg1, %arg2) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 2, 1, 1>}> : (memref<?x?xf64>, index, index, f64, vector<[2]x[2]xi1>) -> vector<[2]x[2]xf64>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tile_load_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi8>) -> (), sym_name = "arm_sme_tile_load_hor_i8"}> ({
  ^bb0(%arg0: memref<?x?xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.tile_load"(%arg0) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 0, 0, 0>}> : (memref<?x?xi8>) -> vector<[16]x[16]xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @arm_sme_tile_load_hor_i8(%arg0: memref<?x?xi8>) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.tile_load %arg0[] : memref<?x?xi8>, vector<[16]x[16]xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi8>) -> (), sym_name = "arm_sme_tile_load_hor_i8"}> ({
  ^bb0(%arg0: memref<?x?xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.tile_load"(%arg0) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 0, 0, 0>}> : (memref<?x?xi8>) -> vector<[16]x[16]xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
