#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.scaled_ext_packed_matrix`: Extend a wave-wide matrix of packed floating point values
///
/// Extend matrix of microfloats (8 or 16 elements per lane) using a set of scales
/// that may be stored on other lanes.
///
/// The scales applied to the input microfloats are stored in bytes which
/// come from the `scales` input provided in a *half* of the wave identified
/// by `firstScaleLane`. The bytes used is selected by `firstScaleByte` and depends
/// on the type of `source`. The 16 vectors in consecutive lanes starting from
/// `firstScaleLane` (which we'll call the scale vectors) will be used by both
/// halves of the wave (with lane L reading from L % 16'th scale vector).
///
/// When `source` is either F4E2M1FN, F6E2M3FN, or F6E3M2FN each half of the
/// wave will use a different byte. The first one being `firstScaleByte` and
/// the second one being `firstScaleByte` + 1. When the block size is 32,
/// `firstScaleByte` can be either 0 or 2, selecting halves of the scale vectors.
/// Lanes 0-15 will read from `firstScaleByte` and lanes 16-31 will read
/// from `firstScaleByte` + 1.
///
///
/// For example:
/// ```mlir
/// // Input: 8-element vector of F8E4M3FN, converting to F32
/// // Lanes 0-15 read from byte 0, lanes 16-31 read from byte 1
/// %result = amdgpu.scaled_ext_packed_matrix %source scale(%scales)
///   blockSize(32) firstScaleLane(0) firstScaleByte(0)
///   : vector<8xf8E4M3FN>, vector<4xf8E8M0FNU> -> vector<8xf32>
///
/// // Input: 16-element vector of F6E2M3FN, converting to F16
/// // Lanes 0-15 read from byte 2, lanes 16-31 read from byte 3
/// %result = amdgpu.scaled_ext_packed_matrix %source scale(%scales)
///   blockSize(32) firstScaleLane(16) firstScaleByte(2)
///   : vector<16xf6E2M3FN>, vector<4xf8E8M0FNU> -> vector<16xf16>
/// ```
///
/// When `source` is either F4E2M1FN, F6E2M3FN, or F6E3M2FN and
/// the block size is 16, `firstScaleByte` can be 0 or 1.
/// Lanes 0-15 read from the `firstScaleByte`th element of the scale vectors,
/// while lanes 16-31 read from `firstScaleByte` + 2.
/// For example:
/// ```mlir
/// // Input: 8-element vector of F8E5M2, converting to BF16
/// // Lanes 0-15 read from byte 0, lanes 16-31 read from byte 2 (0+2)
/// %result = amdgpu.scaled_ext_packed_matrix %source scale(%scales)
///   blockSize(16) firstScaleLane(0) firstScaleByte(0)
///   : vector<8xf8E5M2>, vector<4xf8E8M0FNU> -> vector<8xbf16>
///
/// // Input: 16-element vector of F6E3M2FN, converting to F32
/// // Lanes 0-15 read from byte 1, lanes 16-31 read from byte 3 (1+2)
/// %result = amdgpu.scaled_ext_packed_matrix %source scale(%scales)
///   blockSize(16) firstScaleLane(16) firstScaleByte(1)
///   : vector<16xf6E3M2FN>, vector<4xf8E8M0FNU> -> vector<16xf32>
/// ```
///
/// Note: the layout for the scales generally mirrors how the WMMA
/// instructions use for matrix scales. These selection operands allows
/// one to choose portions of the matrix to convert.
///
/// When `source` is either F8E4M3FN or F8E5M2 and `blockSize` is 32,
/// then the same byte will be used by both halves of the wave.
/// In this case, `firstScaleByte` can be any value from 0 to 3.
///
/// When `source` is either F8E4M3FN or F8E5M2 and `blockSize` is 16,
/// following combinations are allowed:
/// * `firstScaleLane(0), firstScaleByte(0)`
/// * `firstScaleLane(16), firstScaleByte(2)`
/// all other combinations are reserved.
///
/// Available on gfx1250+.
#[mlir::op(
    "amdgpu.scaled_ext_packed_matrix",
    format = "attr-dict $source `scale` `(` $scale `)` `blockSize` `(` $blockSize `)` `firstScaleLane` `(` $firstScaleLane`)` `firstScaleByte` `(` $firstScaleByte `)` `:` type($source) `,` type($scale) `->` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Any,
        K::Vector
    ]),
    types(
        "source" = Tp::Or(&[
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F4E2M1FN))
            ]),
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F8E4M3FN))
            ]),
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F8E5M2))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F6E2M3FN))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F6E3M2FN))
            ])
        ]),
        "scale" = Tp::And(&[
            Tp::Shape(&[4]),
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F8E8M0FNU))
        ]),
        "res" = Tp::Or(&[
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F32))
            ]),
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F16))
            ]),
            Tp::And(&[
                Tp::Shape(&[8]),
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::BF16))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F32))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F16))
            ]),
            Tp::And(&[
                Tp::Shape(&[16]),
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::BF16))
            ])
        ])
    ),
    matches("all of {source, res} have same shape" = Same(
        What::Shape,
        &[
            "source",
            "res"
        ]
    ))
)]
pub struct ScaledExtPackedMatrixOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "blockSize", int = "i32")]
    pub block_size: Attribute<'a>,
    #[attr(name = "firstScaleLane", int = "i32")]
    pub first_scale_lane: Attribute<'a>,
    #[attr(name = "firstScaleByte", int = "i32")]
    pub first_scale_byte: Attribute<'a>,
    pub source_ty: Type<'a>,
    pub scale_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify scaled_ext_packed_matrix_reject_verify_0 {
            input: r#"func.func @amdgpu.scaled_ext_packed_matrix_invalid_attributes_for_f8(%v: vector<8xf8E5M2>, %scale: vector<4xf8E8M0FNU>) {
  %ret0 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(16) firstScaleLane(0) firstScaleByte(1) : vector<8xf8E5M2>, vector<4xf8E8M0FNU> -> vector<8xf16>
  func.return
}
"#,
            error: r#"'amdgpu.scaled_ext_packed_matrix' op blockSize of 16 can only have (firstScaleLane, firstScaleByte) be (0, 0) or (16, 2) for f8."#,
        }
        reject_verify scaled_ext_packed_matrix_reject_verify_1 {
            input: r#"func.func @amdgpu.scaled_ext_packed_matrix_invalid_input_output_sizes(%v: vector<8xf8E5M2>, %scale: vector<4xf8E8M0FNU>) {
  %ret0 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(16) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E5M2>, vector<4xf8E8M0FNU> -> vector<16xf16>
  func.return
}
"#,
            error: r#"'amdgpu.scaled_ext_packed_matrix' op failed to verify that all of {source, res} have same shape"#,
        }
    }
}
