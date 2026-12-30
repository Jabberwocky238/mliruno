//! 兼容 MLIR 的 fixture：mlir-opt 的通用格式与 custom 形式，读入再打印必须逐字节不变。
//!
//! fixture 由 `scripts/fixtures/gen_generic.py`、`gen_custom.py` 生成（mlir-opt 的不动点），
//! `generic/` 与 `custom/` 中同名文件的块一一对应。解析要求每个 op 都落到已注册的结构体，
//! 所以只跑全部 op 都属于已注册方言的块；随方言增加逐步扩大。

// 用例里有 x86 方言的块
#![cfg(feature = "dialect-x86")]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use functable::Executor;
use mlircontext::{Context, StaticSingleAssignment};
use mlirformat::dialects::{affine, arith, arm, bufferization, builtin, cf, complex, func, gpu, index, linalg, llvm, math, memref, scf, sparse_tensor, tensor, tosa, transform, ub, vector, x86};
use mlirformat::{Dialect, Dialects};

const STACK: usize = 64 << 20;

/// 已知差异：（文件，块号，原因）。修好后从这里删掉。
const KNOWN: &[(&str, usize, &str)] = &[
    ("Linalg__convert-conv2d-to-img2col.mlir", 9, "linalg 命名 op 的隐式体：complex 元素类型不同时（complex<f16> → complex<f32>）应拆成 re/im + extf + create，尚未实现"),
    ("Linalg__convert-conv2d-to-img2col.mlir", 10, "linalg 命名 op 的隐式体：complex 元素类型不同时（complex<f16> → complex<f32>）应拆成 re/im + extf + create，尚未实现"),
];

/// 已注册的上游方言
fn registered() -> (Dialects, Vec<&'static str>) {
    let mut b = builtin::BuiltinDialect::default();
    b.register_op::<builtin::ModuleOp>();
    b.register_op::<builtin::UnrealizedConversionCast>();
    let mut f = func::FuncDialect::default();
    f.register_op::<func::FuncOp>();
    f.register_op::<func::Return>();
    f.register_op::<func::Call>();
    f.register_op::<func::CallIndirect>();
    f.register_op::<func::Constant>();
    let mut a = arith::ArithDialect::default();
    a.register_op::<arith::AddF>();
    a.register_op::<arith::AddI>();
    a.register_op::<arith::AddUIExtended>();
    a.register_op::<arith::AndI>();
    a.register_op::<arith::Bitcast>();
    a.register_op::<arith::CeilDivSI>();
    a.register_op::<arith::CeilDivUI>();
    a.register_op::<arith::CmpF>();
    a.register_op::<arith::CmpI>();
    a.register_op::<arith::Constant>();
    a.register_op::<arith::ConvertF>();
    a.register_op::<arith::DivF>();
    a.register_op::<arith::DivSI>();
    a.register_op::<arith::DivUI>();
    a.register_op::<arith::ExtF>();
    a.register_op::<arith::ExtSI>();
    a.register_op::<arith::ExtUI>();
    a.register_op::<arith::FPToSI>();
    a.register_op::<arith::FPToUI>();
    a.register_op::<arith::FloorDivSI>();
    a.register_op::<arith::FlushDenormals>();
    a.register_op::<arith::IndexCast>();
    a.register_op::<arith::IndexCastUI>();
    a.register_op::<arith::MaxNumF>();
    a.register_op::<arith::MaxSI>();
    a.register_op::<arith::MaxUI>();
    a.register_op::<arith::MaximumF>();
    a.register_op::<arith::MinNumF>();
    a.register_op::<arith::MinSI>();
    a.register_op::<arith::MinUI>();
    a.register_op::<arith::MinimumF>();
    a.register_op::<arith::MulF>();
    a.register_op::<arith::MulI>();
    a.register_op::<arith::MulSIExtended>();
    a.register_op::<arith::MulUIExtended>();
    a.register_op::<arith::NegF>();
    a.register_op::<arith::OrI>();
    a.register_op::<arith::RemF>();
    a.register_op::<arith::RemSI>();
    a.register_op::<arith::RemUI>();
    a.register_op::<arith::SIToFP>();
    a.register_op::<arith::ScalingExtF>();
    a.register_op::<arith::ScalingTruncF>();
    a.register_op::<arith::Select>();
    a.register_op::<arith::ShLI>();
    a.register_op::<arith::ShRSI>();
    a.register_op::<arith::ShRUI>();
    a.register_op::<arith::SubF>();
    a.register_op::<arith::SubI>();
    a.register_op::<arith::SubUIExtended>();
    a.register_op::<arith::TruncF>();
    a.register_op::<arith::TruncI>();
    a.register_op::<arith::UIToFP>();
    a.register_op::<arith::XOrI>();
    let mut g = gpu::GpuDialect::default();
    g.register_op::<gpu::Func>();
    g.register_op::<gpu::LaunchFunc>();
    g.register_op::<gpu::LaunchOp>();
    g.register_op::<gpu::WarpExecuteOnLane0Op>();
    g.register_op::<gpu::AllReduceOp>();
    g.register_op::<gpu::BallotOp>();
    g.register_op::<gpu::BarrierOp>();
    g.register_op::<gpu::BinaryOp>();
    g.register_op::<gpu::BlockDimOp>();
    g.register_op::<gpu::BlockIdOp>();
    g.register_op::<gpu::ClusterBlockIdOp>();
    g.register_op::<gpu::ClusterDimOp>();
    g.register_op::<gpu::ClusterDimBlocksOp>();
    g.register_op::<gpu::ClusterIdOp>();
    g.register_op::<gpu::Create2To4SpMatOp>();
    g.register_op::<gpu::CreateBsrOp>();
    g.register_op::<gpu::CreateCooOp>();
    g.register_op::<gpu::CreateCooAoSOp>();
    g.register_op::<gpu::CreateCscOp>();
    g.register_op::<gpu::CreateCsrOp>();
    g.register_op::<gpu::CreateDnTensorOp>();
    g.register_op::<gpu::DeallocOp>();
    g.register_op::<gpu::DestroyDnTensorOp>();
    g.register_op::<gpu::DestroySpMatOp>();
    g.register_op::<gpu::DynamicSharedMemoryOp>();
    g.register_op::<gpu::GlobalIdOp>();
    g.register_op::<gpu::GridDimOp>();
    g.register_op::<gpu::HostRegisterOp>();
    g.register_op::<gpu::HostUnregisterOp>();
    g.register_op::<gpu::InitializeNamedBarrierOp>();
    g.register_op::<gpu::LaneIdOp>();
    g.register_op::<gpu::MemcpyOp>();
    g.register_op::<gpu::MemsetOp>();
    g.register_op::<gpu::GPUModuleOp>();
    g.register_op::<gpu::NumSubgroupsOp>();
    g.register_op::<gpu::AllocOp>();
    g.register_op::<gpu::PrintfOp>();
    g.register_op::<gpu::ReturnOp>();
    g.register_op::<gpu::RotateOp>();
    g.register_op::<gpu::SDDMMOp>();
    g.register_op::<gpu::SDDMMBufferSizeOp>();
    g.register_op::<gpu::SetCsrPointersOp>();
    g.register_op::<gpu::SetDefaultDeviceOp>();
    g.register_op::<gpu::ShuffleOp>();
    g.register_op::<gpu::SpGEMMCopyOp>();
    g.register_op::<gpu::SpGEMMCreateDescrOp>();
    g.register_op::<gpu::SpGEMMDestroyDescrOp>();
    g.register_op::<gpu::SpGEMMWorkEstimationOrComputeOp>();
    g.register_op::<gpu::SpMatGetSizeOp>();
    g.register_op::<gpu::SpMMOp>();
    g.register_op::<gpu::SpMMBufferSizeOp>();
    g.register_op::<gpu::SpMVOp>();
    g.register_op::<gpu::SpMVBufferSizeOp>();
    g.register_op::<gpu::SubgroupBroadcastOp>();
    g.register_op::<gpu::SubgroupIdOp>();
    g.register_op::<gpu::SubgroupMmaComputeOp>();
    g.register_op::<gpu::SubgroupMmaConstantMatrixOp>();
    g.register_op::<gpu::SubgroupMmaElementwiseOp>();
    g.register_op::<gpu::SubgroupMmaExtractThreadLocalOp>();
    g.register_op::<gpu::SubgroupMmaInsertThreadLocalOp>();
    g.register_op::<gpu::SubgroupMmaLoadMatrixOp>();
    g.register_op::<gpu::SubgroupMmaStoreMatrixOp>();
    g.register_op::<gpu::SubgroupReduceOp>();
    g.register_op::<gpu::SubgroupSizeOp>();
    g.register_op::<gpu::TerminatorOp>();
    g.register_op::<gpu::ThreadIdOp>();
    g.register_op::<gpu::WaitOp>();
    g.register_op::<gpu::YieldOp>();
    let mut l = linalg::LinalgDialect::default();
    l.register_op::<linalg::Matmul>();
    l.register_op::<linalg::Fill>();
    l.register_op::<linalg::Copy>();
    l.register_op::<linalg::Yield>();
    l.register_op::<linalg::Generic>();
    l.register_op::<linalg::Contract>();
    l.register_op::<linalg::Conv1d>();
    l.register_op::<linalg::Conv1dNcwFcw>();
    l.register_op::<linalg::Conv1dNwcWcf>();
    l.register_op::<linalg::Conv2d>();
    l.register_op::<linalg::Conv2dNchwFchw>();
    l.register_op::<linalg::Conv2dNchwFchwQ>();
    l.register_op::<linalg::Conv2dNgchwFgchw>();
    l.register_op::<linalg::Conv2dNgchwGfchw>();
    l.register_op::<linalg::Conv2dNgchwGfchwQ>();
    l.register_op::<linalg::Conv2dNhwcFhwc>();
    l.register_op::<linalg::Conv2dNhwcFhwcQ>();
    l.register_op::<linalg::Conv2dNhwcHwcf>();
    l.register_op::<linalg::Conv2dNhwcHwcfQ>();
    l.register_op::<linalg::Conv2dNhwgcGfhwc>();
    l.register_op::<linalg::Conv2dNhwgcGfhwcQ>();
    l.register_op::<linalg::Conv3d>();
    l.register_op::<linalg::Conv3dNcdhwFcdhw>();
    l.register_op::<linalg::Conv3dNdhwcDhwcf>();
    l.register_op::<linalg::Conv3dNdhwcDhwcfQ>();
    l.register_op::<linalg::DepthwiseConv1dNcwCw>();
    l.register_op::<linalg::DepthwiseConv1dNwcWc>();
    l.register_op::<linalg::DepthwiseConv1dNwcWcm>();
    l.register_op::<linalg::DepthwiseConv2dNchwChw>();
    l.register_op::<linalg::DepthwiseConv2dNhwcHwc>();
    l.register_op::<linalg::DepthwiseConv2dNhwcHwcQ>();
    l.register_op::<linalg::DepthwiseConv2dNhwcHwcm>();
    l.register_op::<linalg::DepthwiseConv2dNhwcHwcmQ>();
    l.register_op::<linalg::DepthwiseConv3dNcdhwCdhw>();
    l.register_op::<linalg::DepthwiseConv3dNdhwcDhwc>();
    l.register_op::<linalg::DepthwiseConv3dNdhwcDhwcm>();
    l.register_op::<linalg::PoolingNchwMax>();
    l.register_op::<linalg::PoolingNchwSum>();
    l.register_op::<linalg::PoolingNcwMax>();
    l.register_op::<linalg::PoolingNcwSum>();
    l.register_op::<linalg::PoolingNdhwcMax>();
    l.register_op::<linalg::PoolingNdhwcMin>();
    l.register_op::<linalg::PoolingNdhwcSum>();
    l.register_op::<linalg::PoolingNhwcMax>();
    l.register_op::<linalg::PoolingNhwcMaxUnsigned>();
    l.register_op::<linalg::PoolingNhwcMin>();
    l.register_op::<linalg::PoolingNhwcMinUnsigned>();
    l.register_op::<linalg::PoolingNhwcSum>();
    l.register_op::<linalg::PoolingNwcMax>();
    l.register_op::<linalg::PoolingNwcMaxUnsigned>();
    l.register_op::<linalg::PoolingNwcMin>();
    l.register_op::<linalg::PoolingNwcMinUnsigned>();
    l.register_op::<linalg::PoolingNwcSum>();
    l.register_op::<linalg::Map>();
    l.register_op::<linalg::Reduce>();
    l.register_op::<linalg::PackOp>();
    l.register_op::<linalg::UnPackOp>();
    l.register_op::<linalg::Transpose>();
    l.register_op::<linalg::Broadcast>();
    l.register_op::<linalg::IndexOp>();
    l.register_op::<linalg::WinogradInputTransformOp>();
    l.register_op::<linalg::WinogradOutputTransformOp>();
    l.register_op::<linalg::WinogradFilterTransformOp>();
    l.register_op::<linalg::SoftmaxOp>();
    l.register_op::<linalg::BatchMatmul>();
    l.register_op::<linalg::BatchReduceMatmul>();
    l.register_op::<linalg::BatchMatvec>();
    l.register_op::<linalg::BatchVecmat>();
    l.register_op::<linalg::BatchMmt4D>();
    l.register_op::<linalg::Mmt4D>();
    l.register_op::<linalg::Matvec>();
    l.register_op::<linalg::Vecmat>();
    l.register_op::<linalg::Dot>();
    l.register_op::<linalg::QuantizedMatmul>();
    l.register_op::<linalg::QuantizedBatchMatmul>();
    l.register_op::<linalg::Abs>();
    l.register_op::<linalg::Add>();
    l.register_op::<linalg::Ceil>();
    l.register_op::<linalg::Div>();
    l.register_op::<linalg::DivUnsigned>();
    l.register_op::<linalg::Erf>();
    l.register_op::<linalg::Exp>();
    l.register_op::<linalg::Floor>();
    l.register_op::<linalg::Log>();
    l.register_op::<linalg::Max>();
    l.register_op::<linalg::Min>();
    l.register_op::<linalg::Mul>();
    l.register_op::<linalg::Negf>();
    l.register_op::<linalg::Powf>();
    l.register_op::<linalg::Reciprocal>();
    l.register_op::<linalg::Round>();
    l.register_op::<linalg::Rsqrt>();
    l.register_op::<linalg::Select>();
    l.register_op::<linalg::Sqrt>();
    l.register_op::<linalg::Square>();
    l.register_op::<linalg::Sub>();
    l.register_op::<linalg::Tanh>();
    let mut c = cf::CfDialect::default();
    c.register_op::<cf::Assert>();
    c.register_op::<cf::Br>();
    c.register_op::<cf::CondBr>();
    c.register_op::<cf::Switch>();
    let mut s = scf::ScfDialect::default();
    s.register_op::<scf::ConditionOp>();
    s.register_op::<scf::ExecuteRegion>();
    s.register_op::<scf::ForallOp>();
    s.register_op::<scf::InParallelOp>();
    s.register_op::<scf::For>();
    s.register_op::<scf::If>();
    s.register_op::<scf::IndexSwitch>();
    s.register_op::<scf::ParallelOp>();
    s.register_op::<scf::ReduceOp>();
    s.register_op::<scf::ReduceReturnOp>();
    s.register_op::<scf::While>();
    s.register_op::<scf::YieldOp>();
    let mut m = math::MathDialect::default();
    m.register_op::<math::AbsF>();
    m.register_op::<math::AbsIOp>();
    m.register_op::<math::AcosOp>();
    m.register_op::<math::AcoshOp>();
    m.register_op::<math::AsinOp>();
    m.register_op::<math::AsinhOp>();
    m.register_op::<math::AtanOp>();
    m.register_op::<math::Atan2Op>();
    m.register_op::<math::AtanhOp>();
    m.register_op::<math::CbrtOp>();
    m.register_op::<math::CeilOp>();
    m.register_op::<math::ClampFOp>();
    m.register_op::<math::CopySignOp>();
    m.register_op::<math::CosOp>();
    m.register_op::<math::CoshOp>();
    m.register_op::<math::CountLeadingZerosOp>();
    m.register_op::<math::CtPopOp>();
    m.register_op::<math::CountTrailingZerosOp>();
    m.register_op::<math::ErfOp>();
    m.register_op::<math::ErfcOp>();
    m.register_op::<math::ExpOp>();
    m.register_op::<math::Exp2Op>();
    m.register_op::<math::ExpM1Op>();
    m.register_op::<math::FloorOp>();
    m.register_op::<math::FmaOp>();
    m.register_op::<math::FPowIOp>();
    m.register_op::<math::IPowIOp>();
    m.register_op::<math::IsFiniteOp>();
    m.register_op::<math::IsInfOp>();
    m.register_op::<math::IsNaNOp>();
    m.register_op::<math::IsNormalOp>();
    m.register_op::<math::LogOp>();
    m.register_op::<math::Log10Op>();
    m.register_op::<math::Log1pOp>();
    m.register_op::<math::Log2Op>();
    m.register_op::<math::PowFOp>();
    m.register_op::<math::RoundOp>();
    m.register_op::<math::RoundEvenOp>();
    m.register_op::<math::RsqrtOp>();
    m.register_op::<math::SinOp>();
    m.register_op::<math::SincosOp>();
    m.register_op::<math::SinhOp>();
    m.register_op::<math::SqrtOp>();
    m.register_op::<math::TanOp>();
    m.register_op::<math::TanhOp>();
    m.register_op::<math::TruncOp>();
    let mut mr = memref::MemrefDialect::default();
    mr.register_op::<memref::AllocaScopeReturnOp>();
    mr.register_op::<memref::AssumeAlignmentOp>();
    mr.register_op::<memref::AtomicYieldOp>();
    mr.register_op::<memref::CastOp>();
    mr.register_op::<memref::CollapseShapeOp>();
    mr.register_op::<memref::CopyOp>();
    mr.register_op::<memref::DeallocOp>();
    mr.register_op::<memref::DimOp>();
    mr.register_op::<memref::DistinctObjectsOp>();
    mr.register_op::<memref::ExpandShapeOp>();
    mr.register_op::<memref::ExtractAlignedPointerAsIndexOp>();
    mr.register_op::<memref::ExtractStridedMetadataOp>();
    mr.register_op::<memref::GetGlobalOp>();
    mr.register_op::<memref::GlobalOp>();
    mr.register_op::<memref::MemorySpaceCastOp>();
    mr.register_op::<memref::RankOp>();
    mr.register_op::<memref::ReallocOp>();
    mr.register_op::<memref::ReinterpretCastOp>();
    mr.register_op::<memref::ReshapeOp>();
    mr.register_op::<memref::SubViewOp>();
    let mut ve = vector::VectorDialect::default();
    ve.register_op::<vector::BitCastOp>();
    ve.register_op::<vector::BroadcastOp>();
    ve.register_op::<vector::ConstantMaskOp>();
    ve.register_op::<vector::CreateMaskOp>();
    ve.register_op::<vector::DeinterleaveOp>();
    ve.register_op::<vector::ExtractOp>();
    ve.register_op::<vector::ExtractStridedSliceOp>();
    ve.register_op::<vector::FMAOp>();
    ve.register_op::<vector::FromElementsOp>();
    ve.register_op::<vector::InsertOp>();
    ve.register_op::<vector::InsertStridedSliceOp>();
    ve.register_op::<vector::InterleaveOp>();
    ve.register_op::<vector::MultiDimReductionOp>();
    ve.register_op::<vector::PrintOp>();
    ve.register_op::<vector::ReductionOp>();
    ve.register_op::<vector::ScanOp>();
    ve.register_op::<vector::ShapeCastOp>();
    ve.register_op::<vector::StepOp>();
    ve.register_op::<vector::ToElementsOp>();
    ve.register_op::<vector::TransposeOp>();
    ve.register_op::<vector::TypeCastOp>();
    ve.register_op::<vector::VectorScaleOp>();
    ve.register_op::<vector::YieldOp>();
    let mut te = tensor::TensorDialect::default();
    te.register_op::<tensor::BitcastOp>();
    te.register_op::<tensor::CastOp>();
    te.register_op::<tensor::CollapseShapeOp>();
    te.register_op::<tensor::ConcatOp>();
    te.register_op::<tensor::DimOp>();
    te.register_op::<tensor::EmptyOp>();
    te.register_op::<tensor::ExpandShapeOp>();
    te.register_op::<tensor::ExtractSliceOp>();
    te.register_op::<tensor::FromElementsOp>();
    te.register_op::<tensor::GenerateOp>();
    te.register_op::<tensor::InsertSliceOp>();
    te.register_op::<tensor::PadOp>();
    te.register_op::<tensor::ParallelInsertSliceOp>();
    te.register_op::<tensor::RankOp>();
    te.register_op::<tensor::ReshapeOp>();
    te.register_op::<tensor::YieldOp>();
    te.register_op::<tensor::ExtractOp>();
    te.register_op::<tensor::GatherOp>();
    te.register_op::<tensor::InsertOp>();
    te.register_op::<tensor::ScatterOp>();
    te.register_op::<tensor::SplatOp>();
    ve.register_op::<vector::TransferReadOp>();
    ve.register_op::<vector::TransferWriteOp>();
    ve.register_op::<vector::ContractionOp>();
    ve.register_op::<vector::MaskOp>();
    ve.register_op::<vector::Shuffle>();
    ve.register_op::<vector::OuterProductOp>();
    mr.register_op::<memref::AllocaScopeOp>();
    mr.register_op::<memref::DmaStartOp>();
    mr.register_op::<memref::GenericAtomicRMWOp>();
    mr.register_op::<memref::PrefetchOp>();
    mr.register_op::<memref::TransposeOp>();
    let mut cx = complex::ComplexDialect::default();
    cx.register_op::<complex::AbsOp>();
    cx.register_op::<complex::AddOp>();
    cx.register_op::<complex::AngleOp>();
    cx.register_op::<complex::Atan2Op>();
    cx.register_op::<complex::BitcastOp>();
    cx.register_op::<complex::ConjOp>();
    cx.register_op::<complex::ConstantOp>();
    cx.register_op::<complex::CosOp>();
    cx.register_op::<complex::CreateOp>();
    cx.register_op::<complex::DivOp>();
    cx.register_op::<complex::EqualOp>();
    cx.register_op::<complex::ExpOp>();
    cx.register_op::<complex::Expm1Op>();
    cx.register_op::<complex::ImOp>();
    cx.register_op::<complex::LogOp>();
    cx.register_op::<complex::Log1pOp>();
    cx.register_op::<complex::MulOp>();
    cx.register_op::<complex::NegOp>();
    cx.register_op::<complex::NotEqualOp>();
    cx.register_op::<complex::PowOp>();
    cx.register_op::<complex::PowiOp>();
    cx.register_op::<complex::ReOp>();
    cx.register_op::<complex::RsqrtOp>();
    cx.register_op::<complex::SignOp>();
    cx.register_op::<complex::SinOp>();
    cx.register_op::<complex::SqrtOp>();
    cx.register_op::<complex::SubOp>();
    cx.register_op::<complex::TanOp>();
    cx.register_op::<complex::TanhOp>();
    let mut u = ub::UbDialect::default();
    u.register_op::<ub::PoisonOp>();
    u.register_op::<ub::UnreachableOp>();
    let mut ix = index::IndexDialect::default();
    ix.register_op::<index::AddOp>();
    ix.register_op::<index::AndOp>();
    ix.register_op::<index::BoolConstantOp>();
    ix.register_op::<index::CastSOp>();
    ix.register_op::<index::CastUOp>();
    ix.register_op::<index::CeilDivSOp>();
    ix.register_op::<index::CeilDivUOp>();
    ix.register_op::<index::CmpOp>();
    ix.register_op::<index::ConstantOp>();
    ix.register_op::<index::DivSOp>();
    ix.register_op::<index::DivUOp>();
    ix.register_op::<index::FloorDivSOp>();
    ix.register_op::<index::MaxSOp>();
    ix.register_op::<index::MaxUOp>();
    ix.register_op::<index::MinSOp>();
    ix.register_op::<index::MinUOp>();
    ix.register_op::<index::MulOp>();
    ix.register_op::<index::OrOp>();
    ix.register_op::<index::RemSOp>();
    ix.register_op::<index::RemUOp>();
    ix.register_op::<index::ShlOp>();
    ix.register_op::<index::ShrSOp>();
    ix.register_op::<index::ShrUOp>();
    ix.register_op::<index::SizeOfOp>();
    ix.register_op::<index::SubOp>();
    ix.register_op::<index::XOrOp>();
    let mut bz = bufferization::BufferizationDialect::default();
    bz.register_op::<bufferization::AllocTensorOp>();
    bz.register_op::<bufferization::CloneOp>();
    bz.register_op::<bufferization::DeallocOp>();
    bz.register_op::<bufferization::DeallocTensorOp>();
    bz.register_op::<bufferization::MaterializeInDestinationOp>();
    bz.register_op::<bufferization::ToBufferOp>();
    bz.register_op::<bufferization::ToTensorOp>();
    let mut af = affine::AffineDialect::default();
    af.register_op::<affine::ApplyOp>();
    af.register_op::<affine::DelinearizeIndexOp>();
    af.register_op::<affine::DmaStartOp>();
    af.register_op::<affine::DmaWaitOp>();
    af.register_op::<affine::ForOp>();
    af.register_op::<affine::IfOp>();
    af.register_op::<affine::LinearizeIndexOp>();
    af.register_op::<affine::LoadOp>();
    af.register_op::<affine::MaxOp>();
    af.register_op::<affine::MinOp>();
    af.register_op::<affine::ParallelOp>();
    af.register_op::<affine::PrefetchOp>();
    af.register_op::<affine::StoreOp>();
    af.register_op::<affine::VectorLoadOp>();
    af.register_op::<affine::VectorStoreOp>();
    af.register_op::<affine::YieldOp>();
    let mut to = tosa::TosaDialect::default();
    to.register_op::<tosa::AbsOp>();
    to.register_op::<tosa::AddOp>();
    to.register_op::<tosa::AddShapeOp>();
    to.register_op::<tosa::ApplyScaleOp>();
    to.register_op::<tosa::ArgmaxOp>();
    to.register_op::<tosa::ArithmeticRightShiftOp>();
    to.register_op::<tosa::AssertEqualShapeOp>();
    to.register_op::<tosa::AvgPool2dAdaptiveOp>();
    to.register_op::<tosa::AvgPool2dOp>();
    to.register_op::<tosa::BitwiseAndOp>();
    to.register_op::<tosa::BitwiseNotOp>();
    to.register_op::<tosa::BitwiseOrOp>();
    to.register_op::<tosa::BitwiseXorOp>();
    to.register_op::<tosa::CastFromBlockScaledOp>();
    to.register_op::<tosa::CastOp>();
    to.register_op::<tosa::CastToBlockScaledOp>();
    to.register_op::<tosa::CeilOp>();
    to.register_op::<tosa::ClampOp>();
    to.register_op::<tosa::ClzOp>();
    to.register_op::<tosa::ConcatOp>();
    to.register_op::<tosa::ConcatShapeOp>();
    to.register_op::<tosa::ConstOp>();
    to.register_op::<tosa::ConstShapeOp>();
    to.register_op::<tosa::Conv2dBlockScaledOp>();
    to.register_op::<tosa::Conv2dOp>();
    to.register_op::<tosa::Conv3dOp>();
    to.register_op::<tosa::CosOp>();
    to.register_op::<tosa::CustomOp>();
    to.register_op::<tosa::DepthwiseConv2dOp>();
    to.register_op::<tosa::DimOp>();
    to.register_op::<tosa::DivCeilShapeOp>();
    to.register_op::<tosa::DivFloorShapeOp>();
    to.register_op::<tosa::EqualOp>();
    to.register_op::<tosa::ErfOp>();
    to.register_op::<tosa::Exp2ShapeOp>();
    to.register_op::<tosa::ExpOp>();
    to.register_op::<tosa::Fft2dOp>();
    to.register_op::<tosa::FloorOp>();
    to.register_op::<tosa::GatherOp>();
    to.register_op::<tosa::GreaterEqualOp>();
    to.register_op::<tosa::GreaterOp>();
    to.register_op::<tosa::IdentityOp>();
    to.register_op::<tosa::IfOp>();
    to.register_op::<tosa::IntdivOp>();
    to.register_op::<tosa::Log2CeilShapeOp>();
    to.register_op::<tosa::Log2FloorShapeOp>();
    to.register_op::<tosa::LogOp>();
    to.register_op::<tosa::LogicalAndOp>();
    to.register_op::<tosa::LogicalLeftShiftOp>();
    to.register_op::<tosa::LogicalNotOp>();
    to.register_op::<tosa::LogicalOrOp>();
    to.register_op::<tosa::LogicalRightShiftOp>();
    to.register_op::<tosa::LogicalXorOp>();
    to.register_op::<tosa::MatmulOp>();
    to.register_op::<tosa::MatmulTBlockScaledOp>();
    to.register_op::<tosa::MatmulTOp>();
    to.register_op::<tosa::MaxPool2dAdaptiveOp>();
    to.register_op::<tosa::MaxPool2dOp>();
    to.register_op::<tosa::MaxShapeOp>();
    to.register_op::<tosa::MaximumOp>();
    to.register_op::<tosa::MinShapeOp>();
    to.register_op::<tosa::MinimumOp>();
    to.register_op::<tosa::ModShapeOp>();
    to.register_op::<tosa::MulOp>();
    to.register_op::<tosa::MulShapeOp>();
    to.register_op::<tosa::NegateOp>();
    to.register_op::<tosa::PadOp>();
    to.register_op::<tosa::PowOp>();
    to.register_op::<tosa::ReciprocalOp>();
    to.register_op::<tosa::ReduceAllOp>();
    to.register_op::<tosa::ReduceAnyOp>();
    to.register_op::<tosa::ReduceMaxOp>();
    to.register_op::<tosa::ReduceMinOp>();
    to.register_op::<tosa::ReduceProductOp>();
    to.register_op::<tosa::ReduceSumOp>();
    to.register_op::<tosa::RescaleOp>();
    to.register_op::<tosa::ReshapeBlockScaledOp>();
    to.register_op::<tosa::ReshapeOp>();
    to.register_op::<tosa::ResizeOp>();
    to.register_op::<tosa::ReverseOp>();
    to.register_op::<tosa::Rfft2dOp>();
    to.register_op::<tosa::RowGatherBlockScaledOp>();
    to.register_op::<tosa::RowGatherOp>();
    to.register_op::<tosa::RsqrtOp>();
    to.register_op::<tosa::ScatterOp>();
    to.register_op::<tosa::SelectOp>();
    to.register_op::<tosa::SigmoidOp>();
    to.register_op::<tosa::SinOp>();
    to.register_op::<tosa::SliceOp>();
    to.register_op::<tosa::SliceShapeOp>();
    to.register_op::<tosa::SubOp>();
    to.register_op::<tosa::SubShapeOp>();
    to.register_op::<tosa::TableOp>();
    to.register_op::<tosa::TanhOp>();
    to.register_op::<tosa::TileOp>();
    to.register_op::<tosa::TransposeConv2dOp>();
    to.register_op::<tosa::TransposeOp>();
    to.register_op::<tosa::VariableOp>();
    to.register_op::<tosa::VariableReadOp>();
    to.register_op::<tosa::VariableWriteOp>();
    to.register_op::<tosa::WhileOp>();
    to.register_op::<tosa::YieldOp>();
    let mut tr = transform::TransformDialect::default();
    tr.register_op::<transform::NamedSequenceOp>();
    tr.register_op::<transform::TuneAlternativesOp>();
    tr.register_op::<transform::GeneralizeOp>();
    tr.register_op::<transform::ScalarizeOp>();
    tr.register_op::<transform::SpecializeOp>();
    tr.register_op::<transform::PromoteOp>();
    tr.register_op::<transform::MatchStructuredRankOp>();
    tr.register_op::<transform::MatchSparseInOut>();
    tr.register_op::<transform::MatchStructuredDimOp>();
    tr.register_op::<transform::MatchStructuredInitOp>();
    tr.register_op::<transform::MatchStructuredInputOp>();
    tr.register_op::<transform::GetOperandOp>();
    tr.register_op::<transform::GetResultOp>();
    tr.register_op::<transform::MatchStructuredOp>();
    tr.register_op::<transform::ContinuousTileSizesOp>();
    tr.register_op::<transform::MultiTileSizesOp>();
    tr.register_op::<transform::FuseIntoContainingOp>();
    tr.register_op::<transform::FuseOp>();
    tr.register_op::<transform::InterchangeOp>();
    tr.register_op::<transform::PackGreedilyOp>();
    tr.register_op::<transform::PackOp>();
    tr.register_op::<transform::PadOp>();
    tr.register_op::<transform::PadTilingInterfaceOp>();
    tr.register_op::<transform::ReplaceOp>();
    tr.register_op::<transform::SplitOp>();
    tr.register_op::<transform::TileUsingForOp>();
    tr.register_op::<transform::TileUsingForallOp>();
    tr.register_op::<transform::VectorizeOp>();
    tr.register_op::<transform::ApplyRegisteredPassOp>();
    tr.register_op::<transform::ForeachMatchOp>();
    tr.register_op::<transform::SequenceOp>();
    tr.register_op::<transform::ConvertLayoutOp>();
    tr.register_op::<transform::SetAnchorLayoutOp>();
    tr.register_op::<transform::SetGPULaunchThreadsOp>();
    tr.register_op::<transform::AlternativesOp>();
    tr.register_op::<transform::AnnotateOp>();
    tr.register_op::<transform::ApplyAllocToAllocaOp>();
    tr.register_op::<transform::ApplyArmNeonContractionToBFMMLAPatternsOp>();
    tr.register_op::<transform::ApplyArmNeonContractionToI8MMPatternsOp>();
    tr.register_op::<transform::ApplyArmSVELowerContractionToBFMMLAPatternsOp>();
    tr.register_op::<transform::ApplyArmSVELowerContractionToI8MMPatternsOp>();
    tr.register_op::<transform::ApplyBubbleUpExtractSlicePatternsOp>();
    tr.register_op::<transform::ApplyCanonicalizationPatternsOp>();
    tr.register_op::<transform::ApplyCastAwayVectorLeadingOneDimPatternsOp>();
    tr.register_op::<transform::ApplyCommonSubexpressionEliminationOp>();
    tr.register_op::<transform::ApplyConversionPatternsOp>();
    tr.register_op::<transform::ApplyDataLayoutPropagationPatternsOp>();
    tr.register_op::<transform::ApplyDeadCodeEliminationOp>();
    tr.register_op::<transform::ApplyDecomposeTensorConcatPatternsOp>();
    tr.register_op::<transform::ApplyDecomposeTensorPackUnpackPatternsOp>();
    tr.register_op::<transform::ApplyDecomposeTensorPadPatternsOp>();
    tr.register_op::<transform::ApplyDropInnerMostUnitDimsFromXferOpsPatternsOp>();
    tr.register_op::<transform::ApplyDropRedundantInsertSliceRankExpansionPatternsOp>();
    tr.register_op::<transform::ApplyDropUnitDimWithShapeCastPatternsOp>();
    tr.register_op::<transform::ApplyEraseUnnecessaryInputsPatternsOp>();
    tr.register_op::<transform::ApplyExpandOpsPatternsOp>();
    tr.register_op::<transform::ApplyExpandStridedMetadataPatternsOp>();
    tr.register_op::<transform::ApplyExtractAddressComputationsPatternsOp>();
    tr.register_op::<transform::ApplyExtractSliceSinkingPatternsOp>();
    tr.register_op::<transform::ApplyFlattenVectorTransferOpsPatternsOp>();
    tr.register_op::<transform::ApplyFoldAddIntoDestPatternsOp>();
    tr.register_op::<transform::ApplyFoldArithExtensionPatternsOp>();
    tr.register_op::<transform::ApplyFoldElementwiseToVectorPatternsOp>();
    tr.register_op::<transform::ApplyFoldIntoPackAndUnpackPatternsOp>();
    tr.register_op::<transform::ApplyFoldMemrefAliasOpsPatternsOp>();
    tr.register_op::<transform::ApplyFoldPackUnpackIntoEmptyPatternsOp>();
    tr.register_op::<transform::ApplyFoldTensorEmptyPatternsOp>();
    tr.register_op::<transform::ApplyFoldTensorSubsetOpsIntoVectorTransfersPatternsOp>();
    tr.register_op::<transform::ApplyFoldTensorSubsetOpsPatternsOp>();
    tr.register_op::<transform::ApplyFoldUnitExtentDimsViaReshapesPatternsOp>();
    tr.register_op::<transform::ApplyFoldUnitExtentDimsViaSlicesPatternsOp>();
    tr.register_op::<transform::ApplyForLoopCanonicalizationPatternsOp>();
    tr.register_op::<transform::ApplyFuncToLLVMConversionPatternsOp>();
    tr.register_op::<transform::ApplyGPUPromoteShuffleToAMDGPUPatternsOp>();
    tr.register_op::<transform::ApplyGPURewritePatternsOp>();
    tr.register_op::<transform::ApplyGPUSubgroupReduceToNVVMConversionPatternsOp>();
    tr.register_op::<transform::ApplyGPUToNVVMConversionPatternsOp>();
    tr.register_op::<transform::ApplyGPUToROCDLConversionPatternsOp>();
    tr.register_op::<transform::ApplyGPUWwmaToNVVMConversionPatternsOp>();
    tr.register_op::<transform::ApplyInterleaveAndDeinterleaveToShufflePatternsOp>();
    tr.register_op::<transform::ApplyLoopInvariantCodeMotionOp>();
    tr.register_op::<transform::ApplyLowerBitCastPatternsOp>();
    tr.register_op::<transform::ApplyLowerBroadcastPatternsOp>();
    tr.register_op::<transform::ApplyLowerContractionPatternsOp>();
    tr.register_op::<transform::ApplyLowerCreateMaskPatternsOp>();
    tr.register_op::<transform::ApplyLowerGatherPatternsOp>();
    tr.register_op::<transform::ApplyLowerInterleavePatternsOp>();
    tr.register_op::<transform::ApplyLowerMaskedTransfersPatternsOp>();
    tr.register_op::<transform::ApplyLowerMasksPatternsOp>();
    tr.register_op::<transform::ApplyLowerOuterProductPatternsOp>();
    tr.register_op::<transform::ApplyLowerScanPatternsOp>();
    tr.register_op::<transform::ApplyLowerShapeCastPatternsOp>();
    tr.register_op::<transform::ApplyLowerStepPatternsOp>();
    tr.register_op::<transform::ApplyLowerTransferPatternsOp>();
    tr.register_op::<transform::ApplyLowerTransposePatternsOp>();
    tr.register_op::<transform::ApplyMaterializeMasksPatternsOp>();
    tr.register_op::<transform::ApplyMergeConsecutiveInsertExtractSlicePatternsOp>();
    tr.register_op::<transform::ApplyMultiReductionFlatteningPatternsOp>();
    tr.register_op::<transform::ApplyMultiReductionUnrollingPatternsOp>();
    tr.register_op::<transform::ApplyNVGPUToNVVMConversionPatternsOp>();
    tr.register_op::<transform::ApplyPadVectorizationPatternsOp>();
    tr.register_op::<transform::ApplyPatternsOp>();
    tr.register_op::<transform::ApplyRankReducingSubviewPatternsOp>();
    tr.register_op::<transform::ApplyReassociativeReshapeFoldingPatternsOp>();
    tr.register_op::<transform::ApplyReorderMultiReductionPatternsOp>();
    tr.register_op::<transform::ApplyResolveRankedShapedTypeResultDimsPatternsOp>();
    tr.register_op::<transform::ApplyRewriteNarrowTypePatternsOp>();
    tr.register_op::<transform::ApplyRewriteTensorOpsAsConstantPatternsOp>();
    tr.register_op::<transform::ApplySCFStructuralConversionPatternsOp>();
    tr.register_op::<transform::ApplySCFToControlFlowPatternsOp>();
    tr.register_op::<transform::ApplyShuffleVectorFMAOpsPatternsOp>();
    tr.register_op::<transform::ApplySinkVectorMemPatternsOp>();
    tr.register_op::<transform::ApplySinkVectorPatternsOp>();
    tr.register_op::<transform::ApplySinkVectorProducerOpsPatternsOp>();
    tr.register_op::<transform::ApplySplitTransferFullPartialPatternsOp>();
    tr.register_op::<transform::ApplyTilingCanonicalizationPatternsOp>();
    tr.register_op::<transform::ApplyToLLVMConversionPatternsOp>();
    tr.register_op::<transform::ApplyTransferPermutationPatternsOp>();
    tr.register_op::<transform::ApplyTransferToScfPatternsOp>();
    tr.register_op::<transform::ApplyUnrollFromElementsPatternsOp>();
    tr.register_op::<transform::ApplyUnrollToElementsPatternsOp>();
    tr.register_op::<transform::ApplyUnrollVectorsSubgroupMmaOp>();
    tr.register_op::<transform::ApplyVectorContractBF16ToFMAPatternsOp>();
    tr.register_op::<transform::ApplyVectorContractToAMXDotProductPatternsOp>();
    tr.register_op::<transform::ApplyVectorContractToFMAPatternsOp>();
    tr.register_op::<transform::ApplyVectorContractToPackedTypeDotProductPatternsOp>();
    tr.register_op::<transform::ApplyVectorReductionToContractPatternsOp>();
    tr.register_op::<transform::ApplyVectorToLLVMConversionPatternsOp>();
    tr.register_op::<transform::BufferLoopHoistingOp>();
    tr.register_op::<transform::BufferizeToAllocationOp>();
    tr.register_op::<transform::CastAndCallOp>();
    tr.register_op::<transform::CastOp>();
    tr.register_op::<transform::CollectMatchingOp>();
    tr.register_op::<transform::ConstrainParamsOp>();
    tr.register_op::<transform::ConvertConv2DToImg2ColOp>();
    tr.register_op::<transform::ConvertToLoopsOp>();
    tr.register_op::<transform::CreateAsyncGroupsOp>();
    tr.register_op::<transform::DecomposeInterfaceOp>();
    tr.register_op::<transform::DecomposeOp>();
    tr.register_op::<transform::DecomposeWinogradOp>();
    tr.register_op::<transform::DeduplicateFuncArgsOp>();
    tr.register_op::<transform::EliminateBarriersOp>();
    tr.register_op::<transform::EliminateEmptyTensorsOp>();
    tr.register_op::<transform::EliminateLinalgOpAnchoredEmptyTensorsOp>();
    tr.register_op::<transform::EmitParamAsRemarkOp>();
    tr.register_op::<transform::EmitRemarkAtOp>();
    tr.register_op::<transform::EmptyTensorToAllocTensorOp>();
    tr.register_op::<transform::FlattenElementwiseLinalgOp>();
    tr.register_op::<transform::ForallToForOp>();
    tr.register_op::<transform::ForallToParallelOp>();
    tr.register_op::<transform::ForeachOp>();
    tr.register_op::<transform::GetConsumersOfResult>();
    tr.register_op::<transform::GetDefiningOp>();
    tr.register_op::<transform::GetLoadOp>();
    tr.register_op::<transform::GetParentOp>();
    tr.register_op::<transform::GetProducerOfOperand>();
    tr.register_op::<transform::GetTypeOp>();
    tr.register_op::<transform::HoistLoopInvariantSubsetsOp>();
    tr.register_op::<transform::HoistPadBuildPackingLoopNestOp>();
    tr.register_op::<transform::HoistPadOp>();
    tr.register_op::<transform::HoistRedundantVectorBroadcastsOp>();
    tr.register_op::<transform::HoistRedundantVectorTransfersOp>();
    tr.register_op::<transform::IRDLCollectMatchingOp>();
    tr.register_op::<transform::IncludeOp>();
    tr.register_op::<transform::InsertPrefetchOp>();
    tr.register_op::<transform::InsertSliceToCopyOp>();
    tr.register_op::<transform::KnobOp>();
    tr.register_op::<transform::LinalgCopyToMemrefOp>();
    tr.register_op::<transform::LoopCoalesceNestedOp>();
    tr.register_op::<transform::LoopCoalesceOp>();
    tr.register_op::<transform::LoopFuseSiblingOp>();
    tr.register_op::<transform::LoopOutlineOp>();
    tr.register_op::<transform::LoopPeelOp>();
    tr.register_op::<transform::LoopPipelineOp>();
    tr.register_op::<transform::LoopPromoteIfOneIterationOp>();
    tr.register_op::<transform::LoopUnrollAndJamOp>();
    tr.register_op::<transform::LoopUnrollOp>();
    tr.register_op::<transform::LowerPackOp>();
    tr.register_op::<transform::LowerUnPackOp>();
    tr.register_op::<transform::MakeLoopIndependentOp>();
    tr.register_op::<transform::MapCopyToThreadsOp>();
    tr.register_op::<transform::MapForallToBlocks>();
    tr.register_op::<transform::MapNestedForallToThreads>();
    tr.register_op::<transform::MatchOp>();
    tr.register_op::<transform::MatchOperationEmptyOp>();
    tr.register_op::<transform::MatchOperationNameOp>();
    tr.register_op::<transform::MatchParamCmpIOp>();
    tr.register_op::<transform::MatchStructuredBodyOp>();
    tr.register_op::<transform::MatchStructuredClassifyContractionDimsOp>();
    tr.register_op::<transform::MatchStructuredClassifyConvolutionDimsOp>();
    tr.register_op::<transform::MatchStructuredElementalBitwidthOp>();
    tr.register_op::<transform::MatchStructuredNumInitsOp>();
    tr.register_op::<transform::MatchStructuredNumInputsOp>();
    tr.register_op::<transform::MatchStructuredResultOp>();
    tr.register_op::<transform::MatchStructuredYieldOp>();
    tr.register_op::<transform::MemRefAllocaToGlobalOp>();
    tr.register_op::<transform::MemRefEraseDeadAllocAndStoresOp>();
    tr.register_op::<transform::MemRefMakeLoopIndependentOp>();
    tr.register_op::<transform::MemRefMultiBufferOp>();
    tr.register_op::<transform::MemrefToLLVMTypeConverterOp>();
    tr.register_op::<transform::MergeHandlesOp>();
    tr.register_op::<transform::NumAssociationsOp>();
    tr.register_op::<transform::OneShotBufferizeOp>();
    tr.register_op::<transform::PDLMatchOp>();
    tr.register_op::<transform::PackTransposeOp>();
    tr.register_op::<transform::ParallelForToNestedForOps>();
    tr.register_op::<transform::ParamConstantOp>();
    tr.register_op::<transform::PayloadOp>();
    tr.register_op::<transform::PipelineSharedMemoryCopiesOp>();
    tr.register_op::<transform::PrintOp>();
    tr.register_op::<transform::PromoteTensorOp>();
    tr.register_op::<transform::QueryOp>();
    tr.register_op::<transform::ReplaceFuncSignatureOp>();
    tr.register_op::<transform::ReplicateOp>();
    tr.register_op::<transform::RewriteCopyAsTmaOp>();
    tr.register_op::<transform::RewriteInDestinationPassingStyleOp>();
    tr.register_op::<transform::RewriteMatmulAsMmaSyncOp>();
    tr.register_op::<transform::SelectOp>();
    tr.register_op::<transform::SimplifyBoundedAffineOpsOp>();
    tr.register_op::<transform::SimplifyMinMaxAffineOpsOp>();
    tr.register_op::<transform::SplitHandleOp>();
    tr.register_op::<transform::SplitReductionOp>();
    tr.register_op::<transform::SuperVectorizeOp>();
    tr.register_op::<transform::TakeAssumedBranchOp>();
    tr.register_op::<transform::TileReductionUsingForOp>();
    tr.register_op::<transform::TileReductionUsingForallOp>();
    tr.register_op::<transform::TransposeConv2DOp>();
    tr.register_op::<transform::TransposeMatmulOp>();
    tr.register_op::<transform::TypeConversionCastShapeDynamicDimsOp>();
    tr.register_op::<transform::VectorizeChildrenAndApplyPatternsOp>();
    tr.register_op::<transform::VerifyOp>();
    tr.register_op::<transform::WinogradConv2DOp>();
    tr.register_op::<transform::WithPDLPatternsOp>();
    tr.register_op::<transform::YieldOp>();
    let mut d = Dialects::new();
    d.add(tr);
    d.add(to);
    d.add(af);
    d.add(bz);
    d.add(ix);
    d.add(u);
    d.add(mlirformat::dialects::dlti::DltiDialect::all());
    d.add(cx);
    d.add(b);
    d.add(c);
    d.add(s);
    d.add(m);
    d.add(l);
    d.add(g);
    d.add(f);
    d.add(a);
    d.add(mr);
    d.add(ve);
    d.add(te);
    d.add(x86::X86::<x86::Bits64>::default());
    d.add(arm::ArmDialect::all());
    // 只带别名规则（op 尚未搬入）
    d.add(sparse_tensor::SparseTensorDialect::default());
    d.add(llvm::LlvmDialect::default());
    (d, vec!["affine", "bufferization", "builtin", "func", "arith", "cf", "complex", "gpu", "index", "linalg", "math", "memref", "scf", "tensor", "tosa", "transform", "ub", "vector", "x86", "arm"])
}

/// mliruno 把上游的 `arm_neon` / `arm_sve` / `arm_sme` 合并成 `arm` 方言（SPEC 6.5）：fixture 里的 op 名与属性名
/// `arm_neon.x` → `arm.neon.x`（`arm_sve.`、`arm_sme.` 同理）；前面是字母、数字、`_`、`.` 时不改
/// （如 `transform.apply_patterns.arm_sve.*`、函数名 `@arm_sme_..`）
fn arm_rename(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("arm_") {
        let (head, tail) = rest.split_at(i);
        out.push_str(head);
        let prev = out.chars().last();
        let joined = prev.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
        match ["neon.", "sve.", "sme."].iter().find(|k| tail[4..].starts_with(**k)) {
            Some(k) if !joined => {
                out.push_str("arm.");
                out.push_str(k);
                rest = &tail[4 + k.len()..];
            }
            _ => {
                out.push_str("arm_");
                rest = &tail[4..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn dir(kind: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(kind)
}

/// 块中所有 op 是否都已注册（按通用格式里的 `"dialect.op"(` 判断）
fn covered(generic: &str, d: &Dialects) -> bool {
    let mut any = false;
    for (i, _) in generic.match_indices("\"(") {
        let start = generic[..i].rfind('"').map_or(0, |q| q + 1);
        if d.kind_of(&generic[start..i]).is_none() {
            return false;
        }
        any = true;
    }
    any
}

/// 第一处不同的行
fn first_diff(want: &str, got: &str) -> String {
    for (i, (w, g)) in want.lines().zip(got.lines()).enumerate() {
        if w != g {
            return format!("line {}:\n  want: {w}\n  got:  {g}", i + 1);
        }
    }
    format!("length: want {} lines, got {}", want.lines().count(), got.lines().count())
}

fn check(d: &Dialects, ctx: &Context, generic: &str, custom: &str, exec: &functable::MultiThreadExecutor) -> Result<(), String> {
    let mut g = d.parse((exec, ctx), generic).map_err(|e| format!("parse generic: {e}"))?;
    let g = StaticSingleAssignment::new(&mut g);
    let out = d.print((exec, ctx), &g, true);
    if out != generic {
        return Err(format!("generic -> generic {}", first_diff(generic, &out)));
    }
    if custom.trim().is_empty() {
        return Ok(());
    }
    // mlir-opt 命令行在 custom 输出末尾多打一个空行，不属于格式本身
    let owned = match custom.strip_suffix("\n\n") {
        Some(c) => format!("{c}\n"),
        None => String::from(custom),
    };
    let custom = owned.as_str();
    let out = d.print((exec, ctx), &g, false);
    if out != custom {
        return Err(format!("generic -> custom {}", first_diff(custom, &out)));
    }
    let mut c = d.parse((exec, ctx), custom).map_err(|e| format!("parse custom: {e}"))?;
    let c = StaticSingleAssignment::new(&mut c);
    let out = d.print((exec, ctx), &c, false);
    if out != custom {
        return Err(format!("custom -> custom {}", first_diff(custom, &out)));
    }
    let out = d.print((exec, ctx), &c, true);
    if out != generic {
        return Err(format!("custom -> generic {}", first_diff(generic, &out)));
    }
    Ok(())
}

#[test]
fn round_trip() {
    let (dialects, namespaces) = registered();
    let mut ctx = Context::new();
    dialects.declare(&mut ctx);
    let mut files: Vec<PathBuf> = fs::read_dir(dir("generic")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "mlir")).collect();
    files.sort();
    let next = AtomicUsize::new(0);
    // 全程共用一个线程池：每段测例现开现关，整轮要开上百万个线程，核多的机器上又慢又会开不出来
    let exec = test_exec();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(exec.threads());
    let (total, mut failures) = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                std::thread::Builder::new()
                    .stack_size(STACK)
                    .spawn_scoped(s, || {
                        let (mut total, mut failures) = (0usize, Vec::new());
                        while let Some(path) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                            let generic = arm_rename(&fs::read_to_string(path).unwrap());
                            let custom = arm_rename(&fs::read_to_string(dir("custom").join(path.file_name().unwrap())).unwrap_or_default());
                            let customs: Vec<&str> = custom.split("// -----\n").collect();
                            for (i, chunk) in generic.split("// -----\n").enumerate() {
                                if !covered(chunk, &dialects) {
                                    continue;
                                }
                                let file = path.file_name().unwrap().to_string_lossy();
                                if KNOWN.iter().any(|(f, k, _)| *f == file && *k == i) {
                                    continue;
                                }
                                total += 1;
                                if let Err(e) = check(&dialects, &ctx, chunk, customs.get(i).copied().unwrap_or(""), &exec) {
                                    failures.push(format!("{}#{i}: {e}", path.file_name().unwrap().to_string_lossy()));
                                }
                            }
                        }
                        (total, failures)
                    })
                    .unwrap()
            })
            .collect();
        workers.into_iter().map(|w| w.join().unwrap()).fold((0, Vec::new()), |(t, mut f), (n, more)| {
            f.extend(more);
            (t + n, f)
        })
    });
    failures.sort();
    for f in &failures {
        eprintln!("{f}\n");
    }
    eprintln!("round trip ({}): {} / {total} chunks pass, {} known differences skipped", namespaces.join(", "), total - failures.len(), KNOWN.len());
    assert!(failures.is_empty(), "{} of {total} chunks fail", failures.len());
}

/// 测试统一用多线程执行器，线程数取全局默认（工作区 .cargo/config.toml 的 FUNCTABLE_THREADS）
fn test_exec() -> functable::MultiThreadExecutor {
    functable::MultiThreadExecutor::default()
}
