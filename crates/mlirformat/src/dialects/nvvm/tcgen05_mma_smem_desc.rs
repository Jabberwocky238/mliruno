#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.mma_smem_desc`: Constructs a Shared Memory descriptor for MMA Operands A or B
///
/// The `nvvm.tcgen05_mma_smem_desc` constructs a Shared Memory descriptor
/// for tcgen05.mma. This descriptor is a 64-bit value which describes the
/// properties of multiplicand matrix in shared memory including its location
/// in the shared memory of the current CTA.
///
/// ```text
/// +-----------+------+------------------------------------------------------+
/// | Bit-field | Size | Description                                          |
/// +-----------+------+------------------------------------------------------+
/// | 0-13      | 14   | Matrix start address                                 |
/// | 14-15     | 2    | Reserved                                             |
/// | 16-29     | 14   | Leading dim relative-offset (or) absolute-address    |
/// | 30-31     | 2    | Reserved                                             |
/// | 32-45     | 14   | Stride dimension byte offset                         |
/// | 46-48     | 3    | Fixed constant value of 0b001                        |
/// | 49-51     | 3    | Matrix base offset                                   |
/// | 52        | 1    | Leading dimension stride mode:                       |
/// |           |      |   0: byte offset relative                            |
/// |           |      |   1: byte address absolute                           |
/// | 53-60     | 8    | Fixed constant value of 0xb00000000                  |
/// | 61-63     | 3    | Swizzling mode:                                      |
/// |           |      |   0: No swizzling                                    |
/// |           |      |   1: 128-Byte with 32B atomic swizzling              |
/// |           |      |   2: 128-Byte swizzling                              |
/// |           |      |   4: 64-Byte swizzling                               |
/// |           |      |   6: 32-Byte swizzling                               |
/// |           |      |   (Values 3, 5 and 7 are invalid)                    |
/// +-----------+------+------------------------------------------------------+
/// ```
///
/// Example:
/// ```mlir
///   %desc = nvvm.tcgen05.mma_smem_desc (%startAddr, %leadingDimOffset, %strideDimOffset,
///                                       %baseOffset, %leadingDimMode, %swizzleMode) : (i32, i32, i32, i8, i1, i8) -> i64
/// ```
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-shared-memory-descriptor)
#[mlir::op(
    "nvvm.tcgen05.mma_smem_desc",
    format = "`(` $startAddr `,` $leadingDimOffset `,` $strideDimOffset `,` $baseOffset `,` $leadingDimMode `,` $swizzleMode `)` attr-dict `:` `(` qualified(type($startAddr)) `,` qualified(type($leadingDimOffset)) `,` qualified(type($strideDimOffset)) `,` qualified(type($baseOffset)) `,` qualified(type($leadingDimMode)) `,` qualified(type($swizzleMode)) `)` `->` type($res)",
    results(res),
    kinds(
        operands = [
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    ),
    types(
        "startAddr" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "leadingDimOffset" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "strideDimOffset" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "baseOffset" = Tp::Int(
            Some(8),
            Some(Sign::Signless)
        ),
        "leadingDimMode" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "swizzleMode" = Tp::Int(
            Some(8),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct Tcgen05MmaSmemDescOp<'a> {
    #[slot(start_addr_ty, name = "startAddr")]
    pub start_addr: ValueId,
    #[slot(leading_dim_offset_ty, name = "leadingDimOffset")]
    pub leading_dim_offset: ValueId,
    #[slot(stride_dim_offset_ty, name = "strideDimOffset")]
    pub stride_dim_offset: ValueId,
    #[slot(base_offset_ty, name = "baseOffset")]
    pub base_offset: ValueId,
    #[slot(leading_dim_mode_ty, name = "leadingDimMode")]
    pub leading_dim_mode: ValueId,
    #[slot(swizzle_mode_ty, name = "swizzleMode")]
    pub swizzle_mode: ValueId,
    #[dtype(is = i32)]
    pub start_addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub leading_dim_offset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub stride_dim_offset_ty: Type<'a>,
    #[dtype(is = i8)]
    pub base_offset_ty: Type<'a>,
    #[dtype(is = i1)]
    pub leading_dim_mode_ty: Type<'a>,
    #[dtype(is = i8)]
    pub swizzle_mode_ty: Type<'a>,
    #[dtype(is = i64)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tcgen05_mma_smem_desc_accept_0 {
            input: r#"llvm.func @tcgen05_mma_smem_desc_test(%startAddr: i32, %leadingDimOffset: i32, %strideDimOffset: i32,
                                      %baseOffset: i8, %leadingDimMode: i1, %swizzleMode: i8) -> i64 {
  %desc = nvvm.tcgen05.mma_smem_desc (%startAddr, %leadingDimOffset, %strideDimOffset, %baseOffset, %leadingDimMode, %swizzleMode) : (i32, i32, i32, i8, i1, i8) -> i64
  llvm.return %desc : i64
}
"#,
            custom: r#"module {
  llvm.func @tcgen05_mma_smem_desc_test(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i8, %arg4: i1, %arg5: i8) -> i64 {
    %0 = nvvm.tcgen05.mma_smem_desc(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (i32, i32, i32, i8, i1, i8) -> i64
    llvm.return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 (i32, i32, i32, i8, i1, i8)>, linkage = #llvm.linkage<external>, sym_name = "tcgen05_mma_smem_desc_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i8, %arg4: i1, %arg5: i8):
    %0 = "nvvm.tcgen05.mma_smem_desc"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (i32, i32, i32, i8, i1, i8) -> i64
    "llvm.return"(%0) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
