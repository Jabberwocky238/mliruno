#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.mma.sp.block_scale`: Performs block scaled MMA operation with sparse A matrix on 5th-gen tensor cores
///
/// The `tcgen05.mma.sp.block_scale` operation is an asynchronous tensor core
/// instruction that performs matrix multiplication, accumulation with block
/// scaling, and sparse `A` matrix in a single fused operation. It targets
/// 5th-generation tensor cores, providing developers with fine-grained control
/// over execution, and scheduling.
///
/// ```text
/// D = (A * scale_a)  * (B * scale_b)      // if `enableInputD` is specified
/// D = (A * scale_a)  * (B * scale_b) + D  // otherwise
/// ```
///
/// where:
/// - A is an M x (K / 2) matrix in tensor memory or described using shared memory descriptor
/// - B is a K x N matrix described using shared memory descriptor
/// - D is an M x N accumulator matrix in tensor memory
/// - `scale_a` and `scale_b` are matrices in tensor memory used to scale `A` and `B` respectively
///
/// Other attributes and operands are similar to that of tcgen05.mma.block_scale Op
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-mma-instructions-mma-sp)
#[mlir::op(
    "nvvm.tcgen05.mma.sp.block_scale",
    format = "$matrixD `,` $matrixA `,` $matrixB `,` $idesc `,` $enableInputD `,` $sparseMetadata `,` $scaleA `,` $scaleB attr-dict `:` `(` qualified(type($matrixD)) `,` qualified(type($matrixA)) `,` qualified(type($matrixB)) `,` qualified(type($idesc)) `,` qualified(type($enableInputD)) `,` qualified(type($sparseMetadata)) `,` qualified(type($scaleA)) `,` qualified(type($scaleB)) `)`",
    traits(NVVMRequiresSM = [
        1002,
        1012,
        1102
    ]),
    ods(
        "kind" = C::DialectCases(
            "nvvm.tcgen05_mma_kind",
            Pick::OneOf(&[
                "mxf8f6f4",
                "mxf4",
                "mxf4nvf4"
            ])
        ),
        "ctaGroup" = C::DialectCases(
            "nvvm.cta_group",
            Pick::OneOf(&[
                "cta_1",
                "cta_2"
            ])
        ),
        "blockScale" = C::DialectCases(
            "nvvm.tcgen05_mma_block_scale",
            Pick::OneOf(&[
                "default",
                "block16",
                "block32"
            ])
        ),
        "collectorOp" = C::DialectCases(
            "nvvm.tcgen05_mma_collectorop",
            Pick::OneOf(&[
                "discard",
                "lastuse",
                "fill",
                "use"
            ])
        )
    ),
    kinds(operands = [
        K::Any,
        K::Any,
        K::Integer,
        K::Integer,
        K::Integer,
        K::Any,
        K::Any,
        K::Any
    ]),
    types(
        "matrixD" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(6)
        ]),
        "matrixA" = Tp::Or(&[
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(6)
            ]),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "matrixB" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "idesc" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "enableInputD" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "sparseMetadata" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(6)
        ]),
        "scaleA" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(6)
        ]),
        "scaleB" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(6)
        ])
    )
)]
pub struct Tcgen05MMASparseBlockScaleOp<'a> {
    #[slot(matrix_d_ty, name = "matrixD")]
    pub matrix_d: ValueId,
    #[slot(matrix_a_ty, name = "matrixA")]
    pub matrix_a: ValueId,
    #[slot(matrix_b_ty, name = "matrixB")]
    pub matrix_b: ValueId,
    #[slot(idesc_ty)]
    pub idesc: ValueId,
    #[slot(enable_input_d_ty, name = "enableInputD")]
    pub enable_input_d: ValueId,
    #[slot(sparse_metadata_ty, name = "sparseMetadata")]
    pub sparse_metadata: ValueId,
    #[slot(scale_a_ty, name = "scaleA")]
    pub scale_a: ValueId,
    #[slot(scale_b_ty, name = "scaleB")]
    pub scale_b: ValueId,
    #[attr(dialect = "nvvm.tcgen05_mma_kind")]
    pub kind: Attribute<'a>,
    #[attr(name = "ctaGroup", dialect = "nvvm.cta_group")]
    pub cta_group: Attribute<'a>,
    #[attr(name = "blockScale", dialect = "nvvm.tcgen05_mma_block_scale", default = "<default>")]
    pub block_scale: Option<Attribute<'a>>,
    #[attr(name = "collectorOp", dialect = "nvvm.tcgen05_mma_collectorop", default = "<discard>")]
    pub collector_op: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub matrix_d_ty: Type<'a>,
    pub matrix_a_ty: Type<'a>,
    #[dtype(is = i64)]
    pub matrix_b_ty: Type<'a>,
    #[dtype(is = i32)]
    pub idesc_ty: Type<'a>,
    #[dtype(is = i1)]
    pub enable_input_d_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub sparse_metadata_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub scale_a_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub scale_b_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tcgen05_mma_sp_block_scale_upstream {
            input: r#"llvm.func @nvvm_tcgen05_mma_sp_mxf4_block_scale_cta_1(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>, %spmetadata: !llvm.ptr<6>) {

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_mma_sp_mxf4_block_scale_cta_1(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>, %arg8: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_sp_mxf4_block_scale_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>, %arg8: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
