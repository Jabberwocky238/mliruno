//! transform 方言：用 IR 描述对 IR 的变换（MLIR 的 Transform dialect），含各方言的变换扩展。
//! 注册哪些 op 由使用者负责：`TransformDialect::default()` 后逐个 `register_op`。
//!
//! op 按出处分在子模块里（`base` 是 transform 本身，`structured` 是 linalg 的变换，其余以方言命名），
//! 全部从这里导出。MLIR 里用 `custom<..>` 的 op 手写读写。

#[allow(unused_imports)]
use mlircontext::{Context, Op, RegionId, StaticSingleAssignment, Ty, ValueId};

#[allow(unused_imports)]
use crate::{Cursor, IRParse, IRPrint, mlir, ParseError, Printer};

mod attrs;
pub use attrs::ParamOperand;
mod types;
pub use types::{AffineMapParamType, AnyOpType, AnyParamType, AnyValueType, NormalizedOpType, OperationType, ParamType, TypeParamType};

#[mlir::dialect(
    "transform",
    types(
        AffineMapParamType,
        AnyOpType,
        AnyParamType,
        AnyValueType,
        NormalizedOpType,
        OperationType,
        ParamType,
        TypeParamType
    ),
    attrs(
        ParamOperand
    )
)]
pub struct TransformDialect;

impl TransformDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Transform)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<ApplyNVGPUToNVVMConversionPatternsOp>();
        d.register_op::<CreateAsyncGroupsOp>();
        d.register_op::<PipelineSharedMemoryCopiesOp>();
        d.register_op::<RewriteCopyAsTmaOp>();
        d.register_op::<RewriteMatmulAsMmaSyncOp>();
        d.register_op::<MatchSparseInOut>();
        d.register_op::<ApplyGPUSubgroupReduceToNVVMConversionPatternsOp>();
        d.register_op::<ApplyGPUToNVVMConversionPatternsOp>();
        d.register_op::<ApplyGPUToROCDLConversionPatternsOp>();
        d.register_op::<ApplyGPUWwmaToNVVMConversionPatternsOp>();
        d.register_op::<EliminateBarriersOp>();
        d.register_op::<ApplyGPURewritePatternsOp>();
        d.register_op::<ApplyGPUPromoteShuffleToAMDGPUPatternsOp>();
        d.register_op::<ApplyUnrollVectorsSubgroupMmaOp>();
        d.register_op::<MapForallToBlocks>();
        d.register_op::<MapNestedForallToThreads>();
        d.register_op::<ApplyArmSVELowerContractionToBFMMLAPatternsOp>();
        d.register_op::<ApplyArmSVELowerContractionToI8MMPatternsOp>();
        d.register_op::<BufferLoopHoistingOp>();
        d.register_op::<EliminateEmptyTensorsOp>();
        d.register_op::<EmptyTensorToAllocTensorOp>();
        d.register_op::<OneShotBufferizeOp>();
        d.register_op::<ApplySCFToControlFlowPatternsOp>();
        d.register_op::<ApplySCFStructuralConversionPatternsOp>();
        d.register_op::<ApplyForLoopCanonicalizationPatternsOp>();
        d.register_op::<LoopCoalesceOp>();
        d.register_op::<LoopCoalesceNestedOp>();
        d.register_op::<ForallToForOp>();
        d.register_op::<ForallToParallelOp>();
        d.register_op::<LoopFuseSiblingOp>();
        d.register_op::<LoopOutlineOp>();
        d.register_op::<ParallelForToNestedForOps>();
        d.register_op::<LoopPeelOp>();
        d.register_op::<LoopPipelineOp>();
        d.register_op::<LoopPromoteIfOneIterationOp>();
        d.register_op::<LoopUnrollOp>();
        d.register_op::<LoopUnrollAndJamOp>();
        d.register_op::<TakeAssumedBranchOp>();
        d.register_op::<ConvertLayoutOp>();
        d.register_op::<GetLoadOp>();
        d.register_op::<InsertPrefetchOp>();
        d.register_op::<SetAnchorLayoutOp>();
        d.register_op::<SetGPULaunchThreadsOp>();
        d.register_op::<SimplifyBoundedAffineOpsOp>();
        d.register_op::<SimplifyMinMaxAffineOpsOp>();
        d.register_op::<SuperVectorizeOp>();
        d.register_op::<QueryOp>();
        d.register_op::<ApplyDataLayoutPropagationPatternsOp>();
        d.register_op::<ApplyDecomposeTensorPackUnpackPatternsOp>();
        d.register_op::<ApplyDecomposeTensorPadPatternsOp>();
        d.register_op::<ApplyEraseUnnecessaryInputsPatternsOp>();
        d.register_op::<ApplyExtractSliceSinkingPatternsOp>();
        d.register_op::<ApplyFoldAddIntoDestPatternsOp>();
        d.register_op::<ApplyFoldPackUnpackIntoEmptyPatternsOp>();
        d.register_op::<ApplyFoldUnitExtentDimsViaReshapesPatternsOp>();
        d.register_op::<ApplyFoldUnitExtentDimsViaSlicesPatternsOp>();
        d.register_op::<ApplyPadVectorizationPatternsOp>();
        d.register_op::<ApplyTilingCanonicalizationPatternsOp>();
        d.register_op::<ApplyFoldIntoPackAndUnpackPatternsOp>();
        d.register_op::<BufferizeToAllocationOp>();
        d.register_op::<ContinuousTileSizesOp>();
        d.register_op::<ConvertConv2DToImg2ColOp>();
        d.register_op::<ConvertToLoopsOp>();
        d.register_op::<DecomposeOp>();
        d.register_op::<DecomposeInterfaceOp>();
        d.register_op::<DecomposeWinogradOp>();
        d.register_op::<EliminateLinalgOpAnchoredEmptyTensorsOp>();
        d.register_op::<FlattenElementwiseLinalgOp>();
        d.register_op::<FuseOp>();
        d.register_op::<FuseIntoContainingOp>();
        d.register_op::<GeneralizeOp>();
        d.register_op::<MapCopyToThreadsOp>();
        d.register_op::<HoistPadOp>();
        d.register_op::<HoistPadBuildPackingLoopNestOp>();
        d.register_op::<HoistRedundantVectorBroadcastsOp>();
        d.register_op::<HoistRedundantVectorTransfersOp>();
        d.register_op::<InsertSliceToCopyOp>();
        d.register_op::<InterchangeOp>();
        d.register_op::<LinalgCopyToMemrefOp>();
        d.register_op::<LowerPackOp>();
        d.register_op::<LowerUnPackOp>();
        d.register_op::<MatchOp>();
        d.register_op::<MatchStructuredOp>();
        d.register_op::<MatchStructuredBodyOp>();
        d.register_op::<MatchStructuredClassifyContractionDimsOp>();
        d.register_op::<MatchStructuredClassifyConvolutionDimsOp>();
        d.register_op::<MatchStructuredDimOp>();
        d.register_op::<MatchStructuredElementalBitwidthOp>();
        d.register_op::<MatchStructuredInitOp>();
        d.register_op::<MatchStructuredInputOp>();
        d.register_op::<MatchStructuredNumInitsOp>();
        d.register_op::<MatchStructuredNumInputsOp>();
        d.register_op::<MatchStructuredRankOp>();
        d.register_op::<MatchStructuredResultOp>();
        d.register_op::<MatchStructuredYieldOp>();
        d.register_op::<MultiTileSizesOp>();
        d.register_op::<PackOp>();
        d.register_op::<PackGreedilyOp>();
        d.register_op::<PackTransposeOp>();
        d.register_op::<PadOp>();
        d.register_op::<PadTilingInterfaceOp>();
        d.register_op::<PromoteOp>();
        d.register_op::<PromoteTensorOp>();
        d.register_op::<ReplaceOp>();
        d.register_op::<RewriteInDestinationPassingStyleOp>();
        d.register_op::<ScalarizeOp>();
        d.register_op::<SpecializeOp>();
        d.register_op::<SplitOp>();
        d.register_op::<SplitReductionOp>();
        d.register_op::<TileReductionUsingForOp>();
        d.register_op::<TileReductionUsingForallOp>();
        d.register_op::<TileUsingForOp>();
        d.register_op::<TileUsingForallOp>();
        d.register_op::<TransposeConv2DOp>();
        d.register_op::<TransposeMatmulOp>();
        d.register_op::<VectorizeOp>();
        d.register_op::<VectorizeChildrenAndApplyPatternsOp>();
        d.register_op::<WinogradConv2DOp>();
        d.register_op::<ApplyShuffleVectorFMAOpsPatternsOp>();
        d.register_op::<ApplySinkVectorProducerOpsPatternsOp>();
        d.register_op::<ApplyVectorContractBF16ToFMAPatternsOp>();
        d.register_op::<ApplyVectorContractToAMXDotProductPatternsOp>();
        d.register_op::<ApplyVectorContractToFMAPatternsOp>();
        d.register_op::<ApplyVectorContractToPackedTypeDotProductPatternsOp>();
        d.register_op::<ApplyBubbleUpExtractSlicePatternsOp>();
        d.register_op::<ApplyDecomposeTensorConcatPatternsOp>();
        d.register_op::<ApplyDropRedundantInsertSliceRankExpansionPatternsOp>();
        d.register_op::<ApplyFoldTensorEmptyPatternsOp>();
        d.register_op::<ApplyFoldTensorSubsetOpsPatternsOp>();
        d.register_op::<ApplyFoldTensorSubsetOpsIntoVectorTransfersPatternsOp>();
        d.register_op::<ApplyMergeConsecutiveInsertExtractSlicePatternsOp>();
        d.register_op::<ApplyReassociativeReshapeFoldingPatternsOp>();
        d.register_op::<ApplyRewriteTensorOpsAsConstantPatternsOp>();
        d.register_op::<MakeLoopIndependentOp>();
        d.register_op::<TypeConversionCastShapeDynamicDimsOp>();
        d.register_op::<ApplyVectorToLLVMConversionPatternsOp>();
        d.register_op::<ApplyCastAwayVectorLeadingOneDimPatternsOp>();
        d.register_op::<ApplyDropInnerMostUnitDimsFromXferOpsPatternsOp>();
        d.register_op::<ApplyDropUnitDimWithShapeCastPatternsOp>();
        d.register_op::<ApplyFoldElementwiseToVectorPatternsOp>();
        d.register_op::<ApplyFlattenVectorTransferOpsPatternsOp>();
        d.register_op::<ApplyFoldArithExtensionPatternsOp>();
        d.register_op::<ApplyInterleaveAndDeinterleaveToShufflePatternsOp>();
        d.register_op::<ApplyLowerBitCastPatternsOp>();
        d.register_op::<ApplyLowerBroadcastPatternsOp>();
        d.register_op::<ApplyLowerContractionPatternsOp>();
        d.register_op::<ApplyLowerCreateMaskPatternsOp>();
        d.register_op::<ApplyLowerGatherPatternsOp>();
        d.register_op::<ApplyLowerInterleavePatternsOp>();
        d.register_op::<ApplyLowerMaskedTransfersPatternsOp>();
        d.register_op::<ApplyLowerMasksPatternsOp>();
        d.register_op::<ApplyLowerOuterProductPatternsOp>();
        d.register_op::<ApplyLowerScanPatternsOp>();
        d.register_op::<ApplyLowerShapeCastPatternsOp>();
        d.register_op::<ApplyLowerStepPatternsOp>();
        d.register_op::<ApplyLowerTransferPatternsOp>();
        d.register_op::<ApplyLowerTransposePatternsOp>();
        d.register_op::<ApplyMaterializeMasksPatternsOp>();
        d.register_op::<ApplyMultiReductionFlatteningPatternsOp>();
        d.register_op::<ApplyMultiReductionUnrollingPatternsOp>();
        d.register_op::<ApplyRankReducingSubviewPatternsOp>();
        d.register_op::<ApplyVectorReductionToContractPatternsOp>();
        d.register_op::<ApplyReorderMultiReductionPatternsOp>();
        d.register_op::<ApplyRewriteNarrowTypePatternsOp>();
        d.register_op::<ApplySinkVectorMemPatternsOp>();
        d.register_op::<ApplySinkVectorPatternsOp>();
        d.register_op::<ApplySplitTransferFullPartialPatternsOp>();
        d.register_op::<ApplyTransferPermutationPatternsOp>();
        d.register_op::<ApplyTransferToScfPatternsOp>();
        d.register_op::<ApplyUnrollFromElementsPatternsOp>();
        d.register_op::<ApplyUnrollToElementsPatternsOp>();
        d.register_op::<MemRefAllocaToGlobalOp>();
        d.register_op::<MemrefToLLVMTypeConverterOp>();
        d.register_op::<ApplyAllocToAllocaOp>();
        d.register_op::<ApplyExpandOpsPatternsOp>();
        d.register_op::<ApplyExpandStridedMetadataPatternsOp>();
        d.register_op::<ApplyExtractAddressComputationsPatternsOp>();
        d.register_op::<ApplyFoldMemrefAliasOpsPatternsOp>();
        d.register_op::<ApplyResolveRankedShapedTypeResultDimsPatternsOp>();
        d.register_op::<MemRefEraseDeadAllocAndStoresOp>();
        d.register_op::<MemRefMakeLoopIndependentOp>();
        d.register_op::<MemRefMultiBufferOp>();
        d.register_op::<AlternativesOp>();
        d.register_op::<AnnotateOp>();
        d.register_op::<ApplyConversionPatternsOp>();
        d.register_op::<ApplyToLLVMConversionPatternsOp>();
        d.register_op::<ApplyCommonSubexpressionEliminationOp>();
        d.register_op::<ApplyDeadCodeEliminationOp>();
        d.register_op::<ApplyLoopInvariantCodeMotionOp>();
        d.register_op::<ApplyPatternsOp>();
        d.register_op::<ApplyCanonicalizationPatternsOp>();
        d.register_op::<ApplyRegisteredPassOp>();
        d.register_op::<CastOp>();
        d.register_op::<CollectMatchingOp>();
        d.register_op::<EmitParamAsRemarkOp>();
        d.register_op::<EmitRemarkAtOp>();
        d.register_op::<ForeachOp>();
        d.register_op::<ForeachMatchOp>();
        d.register_op::<GetConsumersOfResult>();
        d.register_op::<GetDefiningOp>();
        d.register_op::<GetOperandOp>();
        d.register_op::<GetParentOp>();
        d.register_op::<GetProducerOfOperand>();
        d.register_op::<GetResultOp>();
        d.register_op::<GetTypeOp>();
        d.register_op::<IncludeOp>();
        d.register_op::<IRDLCollectMatchingOp>();
        d.register_op::<HoistLoopInvariantSubsetsOp>();
        d.register_op::<MatchOperationEmptyOp>();
        d.register_op::<MatchOperationNameOp>();
        d.register_op::<MatchParamCmpIOp>();
        d.register_op::<MergeHandlesOp>();
        d.register_op::<NamedSequenceOp>();
        d.register_op::<TuneAlternativesOp>();
        d.register_op::<NumAssociationsOp>();
        d.register_op::<ParamConstantOp>();
        d.register_op::<PayloadOp>();
        d.register_op::<PDLMatchOp>();
        d.register_op::<PrintOp>();
        d.register_op::<ReplicateOp>();
        d.register_op::<SelectOp>();
        d.register_op::<SequenceOp>();
        d.register_op::<ConstrainParamsOp>();
        d.register_op::<SplitHandleOp>();
        d.register_op::<KnobOp>();
        d.register_op::<VerifyOp>();
        d.register_op::<WithPDLPatternsOp>();
        d.register_op::<YieldOp>();
        d.register_op::<ApplyArmNeonContractionToBFMMLAPatternsOp>();
        d.register_op::<ApplyArmNeonContractionToI8MMPatternsOp>();
        d.register_op::<ApplyFuncToLLVMConversionPatternsOp>();
        d.register_op::<CastAndCallOp>();
        d.register_op::<DeduplicateFuncArgsOp>();
        d.register_op::<ReplaceFuncSignatureOp>();
        d
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
#[allow(non_camel_case_types)]
pub enum LayoutMapOption {
    InferLayoutMap = 0,
    IdentityLayoutMap = 1,
    FullyDynamicLayoutMap = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
#[allow(non_camel_case_types)]
pub enum FailurePropagationMode {
    #[case = "propagate"]
    Propagate = 1,
    #[case = "suppress"]
    Suppress = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
#[allow(non_camel_case_types)]
pub enum MatchInterfaceEnum {
    LinalgOp = 0,
    TilingInterface = 1,
    LoopLikeInterface = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
#[allow(non_camel_case_types)]
pub enum TransposeMatmulInput {
    lhs = 0,
    rhs = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
#[allow(non_camel_case_types)]
pub enum WinogradConv2DFmr {
    F_2_3 = 0,
    F_4_3 = 1,
    F_2_5 = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
#[allow(non_camel_case_types)]
pub enum MatchCmpIPredicate {
    eq = 0,
    ne = 1,
    lt = 2,
    le = 3,
    gt = 4,
    ge = 5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
#[allow(non_camel_case_types)]
pub enum VectorContractLowering {
    #[case = "dot"]
    Dot = 0,
    #[case = "llvmintr"]
    LLVMIntr = 1,
    #[case = "outerproduct"]
    OuterProduct = 2,
    #[case = "parallelarith"]
    ParallelArith = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
#[allow(non_camel_case_types)]
pub enum VectorTransposeLowering {
    #[case = "eltwise"]
    EltWise = 0,
    #[case = "llvmintr"]
    LLVMIntr = 1,
    #[case = "shuffle_1d"]
    Shuffle1D = 2,
    #[case = "shuffle_16x16"]
    Shuffle16x16 = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
#[allow(non_camel_case_types)]
pub enum VectorMultiReductionLowering {
    #[case = "innerparallel"]
    InnerParallel = 0,
    #[case = "innerreduction"]
    InnerReduction = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
#[allow(non_camel_case_types)]
pub enum VectorTransferSplit {
    #[case = "none"]
    None = 0,
    #[case = "vector-transfer"]
    VectorTransfer = 1,
    #[case = "linalg-copy"]
    LinalgCopy = 2,
    #[case = "force-in-bounds"]
    ForceInBounds = 3,
}

mod syntax;
use crate::traits::{ApplyRegisteredPass, BufferizeToAllocation, ForeachMatch, GridDims, HoistPadTranspose, InnerTileAlignments, Interchange, Knob, MatchDims, MatchStructuredBody, MatchStructuredDim, MatchStructuredOperand, MatchStructuredResult, MultiTileSizes, NumAssociations, OneShotBufferize, PackGreedily, PackTranspose, SameResultTypes, SimplifyBoundedAffineOps, Split, SplitHandle, SuperVectorize, TileUsingFor, TransformPad, Transform_AnyHandleOrParam, Transform_AnyHandleType, Transform_BufferizationAllocTensorOp, Transform_LinalgCopyOp, Transform_LinalgPackOp, Transform_LinalgTransposeOp, Transform_LinalgUnpackOp, Transform_TensorCollapseShapeOp, Transform_TensorEmptyOp, Transform_TensorExpandShapeOp, Transform_TensorExtractSliceOp, Transform_TensorPadOp, Vectorize};
use crate::verifys::{NamedSequence, Sequence, WithPdlPatterns};
mod affine;
mod arm_neon;
mod arm_sve;
mod base;
mod bufferization;
mod dlti;
mod func;
mod gpu;
mod memref;
mod nvgpu;
mod scf;
mod sparse_tensor;
mod structured;
mod tensor;
mod vector;
mod x86;
mod xegpu;

pub use affine::*;
pub use arm_neon::*;
pub use arm_sve::*;
pub use base::*;
pub use bufferization::*;
pub use dlti::*;
pub use func::*;
pub use gpu::*;
pub use memref::*;
pub use nvgpu::*;
pub use scf::*;
pub use sparse_tensor::*;
pub use structured::*;
pub use tensor::*;
pub use vector::*;
pub use x86::*;
pub use xegpu::*;

#[cfg(test)]
mod test_verify;
