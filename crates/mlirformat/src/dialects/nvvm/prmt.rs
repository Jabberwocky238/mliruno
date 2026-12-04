#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.prmt`: Permute bytes from two 32-bit registers
///
/// The `nvvm.prmt` operation constructs a permutation of the
/// bytes of the first one or two operands, selecting based on
/// the 2 least significant bits of the final operand.
///
/// The bytes in the first one or two source operands are numbered.
/// The first source operand (%lo) is numbered {b3, b2, b1, b0},
/// in the case of the '``default``', '``f4e``' and '``b4e``' variants,
/// the second source operand (%hi) is numbered {b7, b6, b5, b4}.
///
/// Modes:
/// - `default`: Index mode         - each nibble in `selector` selects a byte from the 8-byte pool
/// - `f4e`    : Forward 4 extract  - extracts 4 contiguous bytes starting from position in `selector`
/// - `b4e`    : Backward 4 extract - extracts 4 contiguous bytes in reverse order
/// - `rc8`    : Replicate 8        - replicates the lower 8 bits across the 32-bit result
/// - `ecl`    : Edge clamp left    - clamps out-of-range indices to the leftmost valid byte
/// - `ecr`    : Edge clamp right   - clamps out-of-range indices to the rightmost valid byte
/// - `rc16`   : Replicate 16       - replicates the lower 16 bits across the 32-bit result
///
/// Depending on the 2 least significant bits of the %selector operand, the result
/// of the permutation is defined as follows:
///
/// +------------+----------------+--------------+
/// |    Mode    | %selector[1:0] |    Output    |
/// +------------+----------------+--------------+
/// | '``f4e``'  | 0              | {3, 2, 1, 0} |
/// |            +----------------+--------------+
/// |            | 1              | {4, 3, 2, 1} |
/// |            +----------------+--------------+
/// |            | 2              | {5, 4, 3, 2} |
/// |            +----------------+--------------+
/// |            | 3              | {6, 5, 4, 3} |
/// +------------+----------------+--------------+
/// | '``b4e``'  | 0              | {5, 6, 7, 0} |
/// |            +----------------+--------------+
/// |            | 1              | {6, 7, 0, 1} |
/// |            +----------------+--------------+
/// |            | 2              | {7, 0, 1, 2} |
/// |            +----------------+--------------+
/// |            | 3              | {0, 1, 2, 3} |
/// +------------+----------------+--------------+
/// | '``rc8``'  | 0              | {0, 0, 0, 0} |
/// |            +----------------+--------------+
/// |            | 1              | {1, 1, 1, 1} |
/// |            +----------------+--------------+
/// |            | 2              | {2, 2, 2, 2} |
/// |            +----------------+--------------+
/// |            | 3              | {3, 3, 3, 3} |
/// +------------+----------------+--------------+
/// | '``ecl``'  | 0              | {3, 2, 1, 0} |
/// |            +----------------+--------------+
/// |            | 1              | {3, 2, 1, 1} |
/// |            +----------------+--------------+
/// |            | 2              | {3, 2, 2, 2} |
/// |            +----------------+--------------+
/// |            | 3              | {3, 3, 3, 3} |
/// +------------+----------------+--------------+
/// | '``ecr``'  | 0              | {0, 0, 0, 0} |
/// |            +----------------+--------------+
/// |            | 1              | {1, 1, 1, 0} |
/// |            +----------------+--------------+
/// |            | 2              | {2, 2, 1, 0} |
/// |            +----------------+--------------+
/// |            | 3              | {3, 2, 1, 0} |
/// +------------+----------------+--------------+
/// | '``rc16``' | 0              | {1, 0, 1, 0} |
/// |            +----------------+--------------+
/// |            | 1              | {3, 2, 3, 2} |
/// |            +----------------+--------------+
/// |            | 2              | {1, 0, 1, 0} |
/// |            +----------------+--------------+
/// |            | 3              | {3, 2, 3, 2} |
/// +------------+----------------+--------------+
///
/// [For more information, see PTX ISA]
/// (https://docs.nvidia.com/cuda/parallel-thread-execution/#data-movement-and-conversion-instructions-prmt)
#[mlir::op("nvvm.prmt", format = "$mode $selector `,` $lo (`,` $hi^)? attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("mode" = C::DialectCases("nvvm.permute_mode", Pick::OneOf(&["default", "f4e", "b4e", "rc8", "ecl", "ecr", "rc16"]))), kinds(results = [K::Integer]))]
pub struct PermuteOp<'a> {
    #[slot(lo_ty)]
    pub lo: ValueId,
    #[slot(hi_ty)]
    pub hi: Vec<ValueId>,
    #[slot(selector_ty)]
    pub selector: ValueId,
    #[attr(dialect = "nvvm.permute_mode")]
    pub mode: Attribute<'a>,
    #[dtype(is = i32)]
    pub lo_ty: Type<'a>,
    #[dtype(is = i32)]
    pub hi_ty: Type<'a>,
    #[dtype(is = i32)]
    pub selector_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
