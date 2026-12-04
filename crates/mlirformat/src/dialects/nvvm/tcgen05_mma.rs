#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.mma`: Performs MMA operation on 5th-gen tensor cores
///
/// The `tcgen05.mma` operation is an asynchronous tensor core instruction that
/// performs matrix multiplication, accumulation in a single fused operation. It
/// targets 5th-generation tensor cores, providing developers with fine-grained
/// control over execution and scheduling.
///
/// ```text
/// D = A * B + (D * 2^ -scaleInputD)    // if `scaleInputD` is provided
/// D = A * B                            // if `enableInputD` is false
/// D = A * B + D                        // otherwise
/// ```
///
/// where:
/// - A is an `M x K` matrix in tensor memory or described using shared memory descriptor
/// - B is a `K x N` matrix described using shared memory descriptor
/// - D is an `M x N` accumulator matrix in tensor memory
///
/// The `shared memory descriptor` can be generated using `tcgen05.mma_smem_desc` Op
///
/// - idesc is a 32-bit value representing the [Instruction Descriptor](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-instruction-descriptor)
///
/// Optional Operands:
/// - `scaleInputD` is an Immediate value operand used for scaling D matrix by 2 ^ (-scaleInputD). The valid range is [0, 15]
///
/// - `disableOutputLane` is a vector mask for selective output
///   * vector<4 x i32> when ctaGroup is CTA_1
///   * vector<8 x i32> when ctaGroup is CTA_2
///
/// Required Attributes:
/// - `kind` is a Tcgen05MMAKind attribute
///
/// - `ctaGroup` specifies CTA group configuration
///   * cta_1: MMA will be performed on the current thread's CTA
///   * cta_2: MMA will be performed on the current thread and it's peer CTA
///
/// Default Attributes:
/// - collectorOp is a Tcgen05MMACollectorOp attribute with matrix A as the collector buffer
///
/// - `aShift` shifts the rows of the A matrix down by one row and can only be
///    applied if A is in tensor memory
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-mma-instructions-mma)
#[mlir::op(
    "nvvm.tcgen05.mma",
    format = "$matrixD `,` $matrixA `,` $matrixB `,` $idesc `,` $enableInputD (`scale` `=` $scaleInputD^)? (`mask` `=` $disableOutputLane^)? attr-dict `:` `(` type($matrixD, $matrixA, $matrixB, $idesc, $enableInputD, $scaleInputD, $disableOutputLane) `)`",
    traits(
        AttrSizedOperandSegments,
        NVVMRequiresSM = [
            1002,
            1012,
            1102
        ]
    ),
    ods(
        "kind" = C::DialectCases(
            "nvvm.tcgen05_mma_kind",
            Pick::OneOf(&[
                "f16",
                "tf32",
                "f8f6f4",
                "i8"
            ])
        ),
        "ctaGroup" = C::DialectCases(
            "nvvm.cta_group",
            Pick::OneOf(&[
                "cta_1",
                "cta_2"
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
        ),
        "aShift" = C::Unit
    ),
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
        "scaleInputD" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "disableOutputLane" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ])
    )
)]
pub struct Tcgen05MMAOp<'a> {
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
    #[slot(scale_input_d_ty, name = "scaleInputD")]
    pub scale_input_d: Vec<ValueId>,
    #[slot(disable_output_lane_ty, name = "disableOutputLane")]
    pub disable_output_lane: Vec<ValueId>,
    #[attr(dialect = "nvvm.tcgen05_mma_kind")]
    pub kind: Attribute<'a>,
    #[attr(name = "ctaGroup", dialect = "nvvm.cta_group")]
    pub cta_group: Attribute<'a>,
    #[attr(name = "collectorOp", dialect = "nvvm.tcgen05_mma_collectorop", default = "<discard>")]
    pub collector_op: Option<Attribute<'a>>,
    #[attr(name = "aShift")]
    pub a_shift: bool,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub matrix_d_ty: Type<'a>,
    pub matrix_a_ty: Type<'a>,
    #[dtype(is = i64)]
    pub matrix_b_ty: Type<'a>,
    #[dtype(is = i32)]
    pub idesc_ty: Type<'a>,
    #[dtype(is = i1)]
    pub enable_input_d_ty: Type<'a>,
    #[dtype(is = i64)]
    pub scale_input_d_ty: Type<'a>,
    pub disable_output_lane_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tcgen05_mma_upstream {
            input: r#"llvm.func @nvvm_tcgen05_mma_scale_d_imm_cta_1(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1) {

  %scale_d_imm = llvm.mlir.constant(0:i64) : i64

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_mma_scale_d_imm_cta_1(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1) {
    %0 = llvm.mlir.constant(0 : i64) : i64
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_scale_d_imm_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1):
    %0 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tcgen05_mma_cover_0 {
            input: r#"llvm.func @nvvm_tcgen05_mma_scale_d_imm_disable_output_lane_cta_1(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %disableOutputLane: vector<4 x i32>) {

  %scale_d_imm = llvm.mlir.constant(0:i64) : i64

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm mask = %disableOutputLane
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4 x i32>)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm mask = %disableOutputLane
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4 x i32>)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm mask = %disableOutputLane
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4 x i32>)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm mask = %disableOutputLane
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4 x i32>)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm mask = %disableOutputLane
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4 x i32>)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm mask = %disableOutputLane
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4 x i32>)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm mask = %disableOutputLane
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4 x i32>)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm mask = %disableOutputLane
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4 x i32>)

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_mma_scale_d_imm_disable_output_lane_cta_1(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: vector<4xi32>) {
    %0 = llvm.mlir.constant(0 : i64) : i64
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 mask = %arg6 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 mask = %arg6 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 mask = %arg6 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 mask = %arg6 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 mask = %arg6 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 mask = %arg6 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 mask = %arg6 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 mask = %arg6 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_scale_d_imm_disable_output_lane_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: vector<4xi32>):
    %0 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0, %arg6) <{collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0, %arg6) <{collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0, %arg6) <{collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0, %arg6) <{collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0, %arg6) <{collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0, %arg6) <{collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0, %arg6) <{collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0, %arg6) <{collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64, vector<4xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tcgen05_mma_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_scale_d_imm_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1):
    %0 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5) <{collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 0, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_mma_scale_d_imm_cta_1(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1) {
    %0 = llvm.mlir.constant(0 : i64) : i64
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_scale_d_imm_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1):
    %0 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5) <{collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 0, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg3, %arg4, %arg5, %0) <{collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tcgen05_mma_variant4_hand_cover_0 {
            input: r#"llvm.func @f(%d: !llvm.ptr<6>, %a: !llvm.ptr<6>, %b: i64, %idesc: i32, %en: i1) {
  nvvm.tcgen05.mma %d, %a, %b, %idesc, %en {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, aShift} : (!llvm.ptr<6>, !llvm.ptr<6>, i64, i32, i1)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @f(%arg0: !llvm.ptr<6>, %arg1: !llvm.ptr<6>, %arg2: i64, %arg3: i32, %arg4: i1) {
    nvvm.tcgen05.mma %arg0, %arg1, %arg2, %arg3, %arg4 {aShift, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, !llvm.ptr<6>, i64, i32, i1)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, ptr<6>, i64, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: !llvm.ptr<6>, %arg2: i64, %arg3: i32, %arg4: i1):
    "nvvm.tcgen05.mma"(%arg0, %arg1, %arg2, %arg3, %arg4) <{aShift, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 0, 0>}> : (!llvm.ptr<6>, !llvm.ptr<6>, i64, i32, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
