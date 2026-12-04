use alloc::vec;
use crate::{LlvmAttrs, LlvmTarget};
use alloc::vec::Vec;
use mlirformat::{arith, cf, gpu, math};

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, Type};

use crate::{AllReduceOp, BarrierScope, ShuffleMode};
use super::index::{IndexKind, IndexLowering};
use crate::{Fmf, LibFns};
use crate::patterns;
use crate::{ConversionRewriter, LlvmOptions, OpId, ValueId};
use crate::prelude::*;
use mlirformat::{llvm, nvvm};

const FULL_WARP_MASK: i64 = -1;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const WARP: i64 = 32;

const NAMED_BARRIER_ID: &str = "__named_barrier_id";
const FIRST_NAMED_BARRIER: i64 = 1;
const LAST_NAMED_BARRIER: i64 = 15;

const THREAD_ID: IndexLowering = IndexLowering { axes: crate::index_axes!(nvvm::ThreadIdXOp, nvvm::ThreadIdYOp, nvvm::ThreadIdZOp), kind: IndexKind::Block, dim: false };
const BLOCK_DIM: IndexLowering = IndexLowering { axes: crate::index_axes!(nvvm::BlockDimXOp, nvvm::BlockDimYOp, nvvm::BlockDimZOp), kind: IndexKind::Block, dim: true };
const CLUSTER_ID: IndexLowering = IndexLowering { axes: crate::index_axes!(nvvm::ClusterIdXOp, nvvm::ClusterIdYOp, nvvm::ClusterIdZOp), kind: IndexKind::Other, dim: false };
const CLUSTER_DIM: IndexLowering = IndexLowering { axes: crate::index_axes!(nvvm::ClusterDimXOp, nvvm::ClusterDimYOp, nvvm::ClusterDimZOp), kind: IndexKind::Other, dim: true };
const CLUSTER_BLOCK_ID: IndexLowering = IndexLowering { axes: crate::index_axes!(nvvm::BlockInClusterIdXOp, nvvm::BlockInClusterIdYOp, nvvm::BlockInClusterIdZOp), kind: IndexKind::Cluster, dim: false };
const CLUSTER_DIM_BLOCKS: IndexLowering = IndexLowering { axes: crate::index_axes!(nvvm::ClusterDimBlocksXOp, nvvm::ClusterDimBlocksYOp, nvvm::ClusterDimBlocksZOp), kind: IndexKind::Cluster, dim: true };
const BLOCK_ID: IndexLowering = IndexLowering { axes: crate::index_axes!(nvvm::BlockIdXOp, nvvm::BlockIdYOp, nvvm::BlockIdZOp), kind: IndexKind::Grid, dim: false };
const GRID_DIM: IndexLowering = IndexLowering { axes: crate::index_axes!(nvvm::GridDimXOp, nvvm::GridDimYOp, nvvm::GridDimZOp), kind: IndexKind::Grid, dim: true };

pub struct GpuToNvvm;

#[patterns(converter, options = LlvmOptions)]
impl GpuToNvvm {
    #[convert(gpu::ThreadIdOp, benefit = 10)]
    fn thread_id<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::ThreadIdOp<'a>) -> bool {
        cr.gpu_index(op, o, &THREAD_ID, &index.dimension, index.upper_bound.as_ref())
    }

    #[convert(gpu::BlockDimOp, benefit = 10)]
    fn block_dim<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::BlockDimOp<'a>) -> bool {
        cr.gpu_index(op, o, &BLOCK_DIM, &index.dimension, index.upper_bound.as_ref())
    }

    #[convert(gpu::ClusterIdOp, benefit = 10)]
    fn cluster_id<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::ClusterIdOp<'a>) -> bool {
        cr.gpu_index(op, o, &CLUSTER_ID, &index.dimension, index.upper_bound.as_ref())
    }

    #[convert(gpu::ClusterDimOp, benefit = 10)]
    fn cluster_dim<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::ClusterDimOp<'a>) -> bool {
        cr.gpu_index(op, o, &CLUSTER_DIM, &index.dimension, index.upper_bound.as_ref())
    }

    #[convert(gpu::ClusterBlockIdOp, benefit = 10)]
    fn cluster_block_id<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::ClusterBlockIdOp<'a>) -> bool {
        cr.gpu_index(op, o, &CLUSTER_BLOCK_ID, &index.dimension, index.upper_bound.as_ref())
    }

    #[convert(gpu::ClusterDimBlocksOp, benefit = 10)]
    fn cluster_dim_blocks<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::ClusterDimBlocksOp<'a>) -> bool {
        cr.gpu_index(op, o, &CLUSTER_DIM_BLOCKS, &index.dimension, index.upper_bound.as_ref())
    }

    #[convert(gpu::BlockIdOp, benefit = 10)]
    fn block_id<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::BlockIdOp<'a>) -> bool {
        cr.gpu_index(op, o, &BLOCK_ID, &index.dimension, index.upper_bound.as_ref())
    }

    #[convert(gpu::GridDimOp, benefit = 10)]
    fn grid_dim<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, index: gpu::GridDimOp<'a>) -> bool {
        cr.gpu_index(op, o, &GRID_DIM, &index.dimension, index.upper_bound.as_ref())
    }

    #[convert(gpu::LaneIdOp, benefit = 10)]
    fn lane_id<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: LlvmOptions, lane: gpu::LaneIdOp<'a>) -> bool {
        let ub = match &lane.upper_bound {
            Some(Attribute::Int { lit, .. }) => lit.parse().unwrap_or(WARP),
            _ => WARP,
        };
        cr.rw.set_before(op);
        let r = cr.emit(nvvm::LaneIdOp { range: Some(crate::constant_range(0, ub)), res: Type::int(32), ..Default::default() });
        let r = cr.fit_index(r, o);
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(gpu::ShuffleOp, benefit = 10)]
    fn shuffle<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, shuffle: gpu::ShuffleOp<'a>) -> bool {
        let Ok(mode) = ShuffleMode::try_from(&shuffle.mode) else { return false };
        let (value, offset, width) = (operands[0][0], operands[1][0], operands[2][0]);
        let vty = cr.rw.body[value].ty.clone();
        cr.rw.set_before(op);
        let c = |cr: &mut Cr<'_, '_, '_>, v: i64| cr.llvm_constant(Attribute::i32(v), Type::int(32));
        let one = c(cr, 1);
        let minus_one = c(cr, -1);
        let thirty_two = c(cr, 32);
        /// `to` of `a` and `b`, an i32
        fn bin<'a>(cr: &mut Cr<'_, 'a, '_>, to: LlvmTarget<'a>, a: ValueId, b: ValueId) -> ValueId {
            cr.llvm_op(to, &[a, b], Type::int(32), &LlvmAttrs::default())
        }
        let inactive = bin(cr, crate::map_target!(mlirformat::llvm::SubOp), thirty_two, width);
        let active = bin(cr, crate::map_target!(mlirformat::llvm::LShrOp), minus_one, inactive);
        let clamp = if mode == ShuffleMode::Up { inactive } else { bin(cr, crate::map_target!(mlirformat::llvm::SubOp), width, one) };
        let pred_used = !cr.rw.body[cr.rw.body[op].results[1]].uses.is_empty();
        let kind = match mode {
            ShuffleMode::Xor => "bfly",
            ShuffleMode::Up => "up",
            ShuffleMode::Down => "down",
            ShuffleMode::Idx => "idx",
        };
        let res = if pred_used { LlvmType::literal(vec![vty.clone(), Type::int(1)]) } else { vty };
        let shfl = nvvm::ShflOp {
            thread_mask: active,
            val: value,
            offset,
            mask_and_clamp: clamp,
            kind: Attribute::dialect_with("nvvm", format_args!("shfl_kind {kind}")),
            return_value_and_is_valid: pred_used,
            thread_mask_ty: cr.ty(active),
            val_ty: cr.ty(value),
            offset_ty: cr.ty(offset),
            mask_and_clamp_ty: cr.ty(clamp),
            res,
            ..Default::default()
        };
        let s = cr.emit(shfl);
        if pred_used {
            let v = cr.extract(s, &[0]);
            let p = cr.extract(s, &[1]);
            cr.replace(op, vec![vec![v], vec![p]]);
        } else {
            cr.replace(op, vec![vec![s], Vec::new()]);
        }
        true
    }

    #[convert(math::SincosOp, benefit = 10)]
    fn sincos<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, sincos: math::SincosOp<'a>) -> bool {
        use mlirformat::FloatKind;
        let input = operands[0][0];
        let in_ty = cr.rw.body[input].ty.clone();
        let Some(scope) = cr.parent_function(op) else { return false };
        cr.rw.set_before(op);
        let converted = if matches!(in_ty, Type::Float(FloatKind::F16 | FloatKind::BF16)) { cr.emit(llvm::FPExtOp { arg: input, arg_ty: cr.ty(input), res: Type::Float(FloatKind::F32), ..Default::default() }) } else { input };
        let cty = cr.rw.body[converted].ty.clone();
        let name = match cty {
            Type::Float(FloatKind::F32) if crate::Fmf::from(sincos.fastmath.as_ref()).afn() => "__nv_fast_sincosf",
            Type::Float(FloatKind::F32) => "__nv_sincosf",
            Type::Float(FloatKind::F64) => "__nv_sincos",
            _ => return false,
        };
        let ptr: Type<'a> = LlvmType::ptr();
        let saved = cr.rw.ip;
        let entry = cr.rw.body[cr.rw.body[scope].regions()[0]].blocks[0];
        cr.rw.set_start(entry);
        let one = cr.llvm_constant(Attribute::i32(1), Type::int(32));
        let alloca = |cr: &mut Cr<'_, 'a, '_>| cr.emit(llvm::AllocaOp { array_size: one, elem_type: Attribute::Type(cty.clone()), array_size_ty: cr.ty(one), res: LlvmType::ptr(), ..Default::default() });
        let sin_p = alloca(cr);
        let cos_p = alloca(cr);
        cr.rw.ip = saved;
        let fty: Type<'a> = LlvmType::Func { ret: LlvmType::void().into(), params: vec![cty.clone(), ptr.clone(), ptr], vararg: false }.into();
        if cr.declare_before_function(op, name, fty).is_none() {
            return false;
        }
        cr.llvm_call(name, &[converted, sin_p, cos_p], &[]);
        let load = |cr: &mut Cr<'_, 'a, '_>, p: ValueId| cr.emit(llvm::LoadOp { addr: p, ordering: Some(llvm::AtomicOrdering::NotAtomic), addr_ty: cr.rw.body[p].ty.clone(), res: cty.clone(), ..Default::default() });
        let trunc = |cr: &mut Cr<'_, 'a, '_>, v: ValueId| if cty != in_ty { cr.emit(llvm::FPTruncOp { arg: v, arg_ty: cr.ty(v), res: in_ty.clone(), ..Default::default() }) } else { v };
        let (s, c) = (load(cr, sin_p), load(cr, cos_p));
        let (s, c) = (trunc(cr, s), trunc(cr, c));
        cr.replace(op, vec![vec![s], vec![c]]);
        true
    }

    #[convert(gpu::InitializeNamedBarrierOp)]
    fn initialize_named_barrier<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: gpu::InitializeNamedBarrierOp<'a>) -> bool {
        let Some(count) = operands.first().and_then(|v| v.first().copied()) else { return false };
        let b = &*cr.rw.body;
        let mut func = b.parent_op(op);
        while let Some(f) = func.filter(|f| !b.has(*f, mlirformat::Trait::FunctionOpInterface)) {
            func = b.parent_op(f);
        }
        let Some(table) = func.and_then(|f| b.parent_op(f)).filter(|t| b.is_symbol_table(*t)) else { return false };
        let top = b.top_block(table);
        let taken = b.ops(top).filter(|o| b[*o].typed::<llvm::GlobalOp>().is_some() && b.sym_name(*o).is_some_and(|n| n.starts_with(NAMED_BARRIER_ID))).count() as i64;
        let id = FIRST_NAMED_BARRIER + taken;
        if id > LAST_NAMED_BARRIER {
            return false;
        }
        let name = b.unique_symbol(table, NAMED_BARRIER_ID, None);
        let loc = b[op].loc().clone();
        let saved = cr.rw.ip;
        cr.rw.set_end(top);
        let initializer = cr.rw.new_region();
        cr.rw.emit(llvm::GlobalOp {
            constant: true,
            global_type: Attribute::Type(Type::int(32)),
            linkage: Attribute::dialect("llvm.linkage", "<internal>"),
            sym_name: Attribute::str(&name),
            value: Some(Attribute::i32(id)),
            addr_space: Some(Attribute::i32(0)),
            initializer,
            loc,
            ..Default::default()
        });
        cr.rw.ip = saved;
        cr.rw.set_before(op);
        let addr = cr.emit(llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![name.into()]), res: LlvmType::ptr(), ..Default::default() });
        let id = cr.emit(llvm::LoadOp { addr, ordering: Some(llvm::AtomicOrdering::NotAtomic), addr_ty: cr.rw.body[addr].ty.clone(), res: Type::int(32), ..Default::default() });
        let warp = cr.llvm_constant(Attribute::i32(WARP), Type::int(32));
        let threads = cr.emit(llvm::MulOp { lhs: count, rhs: warp, overflow_flags: Some(Attribute::i32(0)), res: Type::int(32), ..Default::default() });
        let ty = LlvmType::literal(vec![Type::int(32), Type::int(32)]);
        let mut r = cr.poison(ty.clone());
        for (i, v) in [id, threads].into_iter().enumerate() {
            r = cr.emit(llvm::InsertValueOp { container: r, value: v, position: Attribute::dense_i64(&[i as i64]), value_ty: cr.ty(v), res: ty.clone(), ..Default::default() });
        }
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(gpu::BarrierOp, benefit = 10)]
    fn barrier<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, barrier: gpu::BarrierOp<'a>) -> bool {
        if let Some(named) = operands.iter().find_map(|v| v.first().copied()) {
            cr.rw.set_before(op);
            let [id, threads] = [0i64, 1].map(|i| cr.emit(llvm::ExtractValueOp { container: named, position: Attribute::dense_i64(&[i]), container_ty: cr.ty(named), res: Type::int(32), ..Default::default() }));
            cr.replace_by(op, nvvm::BarrierOp { barrier_id: vec![id], number_of_threads: vec![threads], aligned: Some(Attribute::Bool(true)), barrier_id_ty: Type::int(32), number_of_threads_ty: Type::int(32), ..Default::default() });
            return true;
        }
        match barrier.scope.as_ref().and_then(|a| BarrierScope::try_from(a).ok()).unwrap_or(BarrierScope::Workgroup) {
            BarrierScope::Workgroup => {
                cr.replace_by(op, nvvm::BarrierOp { aligned: Some(Attribute::Bool(true)), barrier_id_ty: Type::int(32), number_of_threads_ty: Type::int(32), ..Default::default() });
                true
            }
            BarrierScope::Subgroup => {
                cr.rw.set_before(op);
                let mask = cr.llvm_constant(Attribute::i32(FULL_WARP_MASK), Type::int(32));
                cr.replace_by(op, nvvm::SyncWarpOp { mask, mask_ty: Type::int(32), ..Default::default() });
                true
            }
            BarrierScope::Cluster => false,
        }
    }

    #[convert(gpu::BallotOp)]
    fn ballot<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: gpu::BallotOp<'a>) -> bool {
        let t = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let w = match t {
            Type::Integer { width: w @ (32 | 64), .. } => w,
            _ => return false,
        };
        cr.rw.set_before(op);
        let mask = cr.llvm_constant(Attribute::i32(FULL_WARP_MASK), Type::int(32));
        let mut r = cr.emit(nvvm::VoteSyncOp { mask, pred: operands[0][0], kind: Attribute::dialect("nvvm", "<vote_sync_kind ballot>"), mask_ty: Type::int(32), pred_ty: Type::I1, res: Type::int(32), ..Default::default() });
        if w == 64 {
            r = cr.emit(llvm::ZExtOp { arg: r, arg_ty: cr.ty(r), res: t, ..Default::default() });
        }
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(mlirformat::arith::RemF, mlirformat::arith::MaxNumF, mlirformat::arith::MinNumF, mlirformat::math::AbsIOp, mlirformat::math::AbsF, mlirformat::math::AcosOp, mlirformat::math::AcoshOp, mlirformat::math::AsinOp, mlirformat::math::AsinhOp, mlirformat::math::AtanOp, mlirformat::math::Atan2Op, mlirformat::math::AtanhOp, mlirformat::math::CbrtOp, mlirformat::math::CeilOp, mlirformat::math::CopySignOp, mlirformat::math::CosOp, mlirformat::math::CoshOp, mlirformat::math::ErfOp, mlirformat::math::ErfcOp, mlirformat::math::ExpOp, mlirformat::math::Exp2Op, mlirformat::math::ExpM1Op, mlirformat::math::FloorOp, mlirformat::math::FmaOp, mlirformat::math::IsFiniteOp, mlirformat::math::IsInfOp, mlirformat::math::IsNaNOp, mlirformat::math::LogOp, mlirformat::math::Log10Op, mlirformat::math::Log1pOp, mlirformat::math::Log2Op, mlirformat::math::PowFOp, mlirformat::math::FPowIOp, mlirformat::math::RoundOp, mlirformat::math::RoundEvenOp, mlirformat::math::RsqrtOp, mlirformat::math::SinOp, mlirformat::math::SinhOp, mlirformat::math::SqrtOp, mlirformat::math::TanOp, mlirformat::math::TanhOp, benefit = 10)]
    fn scalarize_libdevice(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions) -> bool {
        let ops: Vec<ValueId> = operands.iter().flatten().copied().collect();
        cr.scalarize(op, &ops)
    }

    #[convert(arith::RemF, benefit = 10)]
    fn libdevice_remf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: arith::RemF<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_fmodf", "__nv_fmod"), x.fastmath.as_ref())
    }

    #[convert(arith::MaxNumF, benefit = 10)]
    fn libdevice_maxnumf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: arith::MaxNumF<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_fmaxf", "__nv_fmax"), x.fastmath.as_ref())
    }

    #[convert(arith::MinNumF, benefit = 10)]
    fn libdevice_minnumf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: arith::MinNumF<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_fminf", "__nv_fmin"), x.fastmath.as_ref())
    }

    #[convert(math::AbsIOp, benefit = 10)]
    fn libdevice_absi<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: math::AbsIOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::int("__nv_abs"), None)
    }

    #[convert(math::AbsF, benefit = 10)]
    fn libdevice_absf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::AbsF<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_fabsf", "__nv_fabs"), x.fastmath.as_ref())
    }

    #[convert(math::AcosOp, benefit = 10)]
    fn libdevice_acos<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::AcosOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_acosf", "__nv_acos"), x.fastmath.as_ref())
    }

    #[convert(math::AcoshOp, benefit = 10)]
    fn libdevice_acosh<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::AcoshOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_acoshf", "__nv_acosh"), x.fastmath.as_ref())
    }

    #[convert(math::AsinOp, benefit = 10)]
    fn libdevice_asin<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::AsinOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_asinf", "__nv_asin"), x.fastmath.as_ref())
    }

    #[convert(math::AsinhOp, benefit = 10)]
    fn libdevice_asinh<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::AsinhOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_asinhf", "__nv_asinh"), x.fastmath.as_ref())
    }

    #[convert(math::AtanOp, benefit = 10)]
    fn libdevice_atan<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::AtanOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_atanf", "__nv_atan"), x.fastmath.as_ref())
    }

    #[convert(math::Atan2Op, benefit = 10)]
    fn libdevice_atan2<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::Atan2Op<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_atan2f", "__nv_atan2"), x.fastmath.as_ref())
    }

    #[convert(math::AtanhOp, benefit = 10)]
    fn libdevice_atanh<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::AtanhOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_atanhf", "__nv_atanh"), x.fastmath.as_ref())
    }

    #[convert(math::CbrtOp, benefit = 10)]
    fn libdevice_cbrt<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::CbrtOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_cbrtf", "__nv_cbrt"), x.fastmath.as_ref())
    }

    #[convert(math::CeilOp, benefit = 10)]
    fn libdevice_ceil<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::CeilOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_ceilf", "__nv_ceil"), x.fastmath.as_ref())
    }

    #[convert(math::CopySignOp, benefit = 10)]
    fn libdevice_copysign<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::CopySignOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_copysignf", "__nv_copysign"), x.fastmath.as_ref())
    }

    #[convert(math::CosOp, benefit = 10)]
    fn libdevice_cos<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::CosOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::approx("__nv_cosf", "__nv_cos", "__nv_fast_cosf"), x.fastmath.as_ref())
    }

    #[convert(math::CoshOp, benefit = 10)]
    fn libdevice_cosh<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::CoshOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_coshf", "__nv_cosh"), x.fastmath.as_ref())
    }

    #[convert(math::ErfOp, benefit = 10)]
    fn libdevice_erf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::ErfOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_erff", "__nv_erf"), x.fastmath.as_ref())
    }

    #[convert(math::ErfcOp, benefit = 10)]
    fn libdevice_erfc<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::ErfcOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_erfcf", "__nv_erfc"), x.fastmath.as_ref())
    }

    #[convert(math::ExpOp, benefit = 10)]
    fn libdevice_exp<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::ExpOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::approx("__nv_expf", "__nv_exp", "__nv_fast_expf"), x.fastmath.as_ref())
    }

    #[convert(math::Exp2Op, benefit = 10)]
    fn libdevice_exp2<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::Exp2Op<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_exp2f", "__nv_exp2"), x.fastmath.as_ref())
    }

    #[convert(math::ExpM1Op, benefit = 10)]
    fn libdevice_expm1<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::ExpM1Op<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_expm1f", "__nv_expm1"), x.fastmath.as_ref())
    }

    #[convert(math::FloorOp, benefit = 10)]
    fn libdevice_floor<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::FloorOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_floorf", "__nv_floor"), x.fastmath.as_ref())
    }

    #[convert(math::FmaOp, benefit = 10)]
    fn libdevice_fma<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::FmaOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_fmaf", "__nv_fma"), x.fastmath.as_ref())
    }

    #[convert(math::IsFiniteOp, benefit = 10)]
    fn libdevice_isfinite<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::IsFiniteOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_finitef", "__nv_isfinited"), x.fastmath.as_ref())
    }

    #[convert(math::IsInfOp, benefit = 10)]
    fn libdevice_isinf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::IsInfOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_isinff", "__nv_isinfd"), x.fastmath.as_ref())
    }

    #[convert(math::IsNaNOp, benefit = 10)]
    fn libdevice_isnan<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::IsNaNOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_isnanf", "__nv_isnand"), x.fastmath.as_ref())
    }

    #[convert(math::LogOp, benefit = 10)]
    fn libdevice_log<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::LogOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::approx("__nv_logf", "__nv_log", "__nv_fast_logf"), x.fastmath.as_ref())
    }

    #[convert(math::Log10Op, benefit = 10)]
    fn libdevice_log10<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::Log10Op<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::approx("__nv_log10f", "__nv_log10", "__nv_fast_log10f"), x.fastmath.as_ref())
    }

    #[convert(math::Log1pOp, benefit = 10)]
    fn libdevice_log1p<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::Log1pOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_log1pf", "__nv_log1p"), x.fastmath.as_ref())
    }

    #[convert(math::Log2Op, benefit = 10)]
    fn libdevice_log2<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::Log2Op<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::approx("__nv_log2f", "__nv_log2", "__nv_fast_log2f"), x.fastmath.as_ref())
    }

    #[convert(math::PowFOp, benefit = 10)]
    fn libdevice_powf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::PowFOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::approx("__nv_powf", "__nv_pow", "__nv_fast_powf"), x.fastmath.as_ref())
    }

    #[convert(math::FPowIOp, benefit = 10)]
    fn libdevice_fpowi<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::FPowIOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_powif", "__nv_powi"), x.fastmath.as_ref())
    }

    #[convert(math::RoundOp, benefit = 10)]
    fn libdevice_round<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::RoundOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_roundf", "__nv_round"), x.fastmath.as_ref())
    }

    #[convert(math::RoundEvenOp, benefit = 10)]
    fn libdevice_roundeven<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::RoundEvenOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_rintf", "__nv_rint"), x.fastmath.as_ref())
    }

    #[convert(math::RsqrtOp, benefit = 10)]
    fn libdevice_rsqrt<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::RsqrtOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_rsqrtf", "__nv_rsqrt"), x.fastmath.as_ref())
    }

    #[convert(math::SinOp, benefit = 10)]
    fn libdevice_sin<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::SinOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::approx("__nv_sinf", "__nv_sin", "__nv_fast_sinf"), x.fastmath.as_ref())
    }

    #[convert(math::SinhOp, benefit = 10)]
    fn libdevice_sinh<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::SinhOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_sinhf", "__nv_sinh"), x.fastmath.as_ref())
    }

    #[convert(math::SqrtOp, benefit = 10)]
    fn libdevice_sqrt<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::SqrtOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_sqrtf", "__nv_sqrt"), x.fastmath.as_ref())
    }

    #[convert(math::TanOp, benefit = 10)]
    fn libdevice_tan<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::TanOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::approx("__nv_tanf", "__nv_tan", "__nv_fast_tanf"), x.fastmath.as_ref())
    }

    #[convert(math::TanhOp, benefit = 10)]
    fn libdevice_tanh<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, x: math::TanhOp<'a>) -> bool {
        Self::libdevice(cr, op, operands, &LibFns::float("__nv_tanhf", "__nv_tanh"), x.fastmath.as_ref())
    }

    fn libdevice(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], fns: &LibFns, fastmath: Option<&Attribute<'_>>) -> bool {
        let ops: Vec<ValueId> = operands.iter().flatten().copied().collect();
        cr.lib_call(op, &ops, fns, Fmf::from(fastmath).afn())
    }
}

pub struct GpuReduxToNvvm;

#[patterns(converter)]
impl GpuReduxToNvvm {
    #[convert(gpu::SubgroupReduceOp)]
    fn subgroup_reduce<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], reduce: gpu::SubgroupReduceOp<'a>) -> bool {
        let b = &*cr.rw.body;
        if reduce.cluster_size.is_some() || !reduce.uniform {
            return false;
        }
        let value = b[op].operands()[0];
        if !matches!(b[value].ty, Type::Integer { width: 32, .. }) {
            return false;
        }
        let kind = match AllReduceOp::try_from(&reduce.op).ok() {
            Some(AllReduceOp::Add) => "add",
            Some(AllReduceOp::MinSi | AllReduceOp::MinNumF) => "min",
            Some(AllReduceOp::MaxSi | AllReduceOp::MaxNumF) => "max",
            Some(AllReduceOp::And) => "and",
            Some(AllReduceOp::Or) => "or",
            Some(AllReduceOp::Xor) => "xor",
            _ => return false,
        };
        cr.rw.set_before(op);
        let offset = cr.llvm_constant(Attribute::i32(-1), Type::int(32));
        let r = cr.emit(nvvm::ReduxOp { val: value, mask_and_clamp: offset, kind: Attribute::dialect_with("nvvm", format_args!("reduction_kind {kind}")), abs: Some(Attribute::Bool(false)), nan: Some(Attribute::Bool(false)), mask_and_clamp_ty: Type::int(32), res: Type::int(32), ..Default::default() });
        cr.replace(op, vec![vec![r]]);
        true
    }
}

pub struct AssertToNvvm;

#[patterns(converter)]
impl AssertToNvvm {
    fn where_from(loc: Option<&str>) -> (alloc::string::String, i64, alloc::string::String) {
        let unknown = || alloc::string::String::from("(unknown)");
        let Some(mut l) = loc.map(str::trim) else { return (unknown(), 0, unknown()) };
        while let Some(rest) = l.strip_prefix("callsite(") {
            l = rest.split(" at ").next().unwrap_or(rest).trim();
        }
        let file_line = |s: &str| -> Option<(alloc::string::String, i64)> {
            let s = s.trim().strip_prefix('"')?;
            let end = s.find('"')?;
            let line = s[end + 1..].strip_prefix(':')?.split(':').next()?.parse().ok()?;
            Some((alloc::string::String::from(&s[..end]), line))
        };
        if let Some((f, n)) = file_line(l) {
            return (f, n, unknown());
        }
        if let Some(s) = l.strip_prefix('"') {
            if let Some(end) = s.find('"') {
                let name = alloc::string::String::from(&s[..end]);
                let child = s[end + 1..].trim().strip_prefix('(').and_then(|c| c.strip_suffix(')'));
                let (f, n) = child.and_then(file_line).unwrap_or_else(|| (unknown(), 0));
                return (f, n, name);
            }
        }
        (unknown(), 0, unknown())
    }

    #[convert(cf::Assert, benefit = 10)]
    fn assert<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], assert: cf::Assert<'a>) -> bool {
        let b = &*cr.rw.body;
        let mut module = b.parent_op(op);
        while let Some(m) = module.filter(|m| b[*m].typed::<gpu::GPUModuleOp>().is_none()) {
            module = b.parent_op(m);
        }
        let Some(module) = module else { return false };
        let msg = crate::unescape(&assert.msg);
        let loc = b[op].loc().clone();
        let ptr: Type<'a> = LlvmType::ptr();
        let (i32t, i64t) = (Type::int(32), Type::int(64));
        let params = vec![ptr.clone(), ptr.clone(), i32t.clone(), ptr.clone(), i64t.clone()];
        let f = match cr.rw.body.lookup(module, "__assertfail") {
            Some(f) => f,
            None => match cr.llvm_func(module, "__assertfail", params, LlvmType::void(), false) {
                Some(f) => {
                    cr.rw.body[f].set_loc(loc.clone());
                    f
                }
                None => return false,
            },
        };
        cr.modify(f, |b| b[f].set("passthrough", Attribute::Array(vec![Attribute::str("noreturn")])));
        let before = cr.rw.body[op].parent.expect("in a block");
        let assert_block = cr.rw.split_block(before, op);
        let next = cr.rw.body.block_ops(assert_block).iter().position(|o| *o == op).and_then(|i| cr.rw.body.block_ops(assert_block).get(i + 1).copied());
        let after = match next {
            Some(n) => cr.rw.split_block(assert_block, n),
            None => {
                let region = cr.rw.body[assert_block].parent.expect("in a region");
                let nb = cr.rw.body.add_block(region, &[]);
                let blocks = &mut cr.rw.body[region].blocks;
                blocks.pop();
                let pos = blocks.iter().position(|x| *x == assert_block).expect("in region");
                blocks.insert(pos + 1, nb);
                nb
            }
        };
        cr.rw.set_end(before);
        let condition = operands[0][0];
        cr.rw.emit(cf::CondBr { condition, true_dest: after, false_dest: assert_block, condition_ty: Type::I1, ..Default::default() });
        cr.rw.set_end(assert_block);
        cr.rw.emit(cf::Br { dest: after, ..Default::default() });
        let (file, line, func) = Self::where_from(loc.as_deref());
        cr.rw.set_before(op);
        let global = |cr: &mut Cr<'_, 'a, '_>, prefix: &str, bytes: &[u8]| {
            let (g, arr) = crate::GpuToLlvm::string_constant(cr, module, prefix, bytes, 0, loc.clone());
            cr.rw.set_before(op);
            let addr = cr.emit(llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![mlirformat::Str::Owned(g)]), res: LlvmType::ptr(), ..Default::default() });
            cr.emit(llvm::GEPOp { base: addr, raw_constant_indices: Attribute::dense_i32(&[0, 0]), elem_type: Attribute::Type(arr), base_ty: cr.ty(addr), res: LlvmType::ptr(), ..Default::default() })
        };
        let m = global(cr, "assert_message_", &msg);
        let fi = global(cr, "assert_file_", file.as_bytes());
        let fu = global(cr, "assert_func_", func.as_bytes());
        let l = cr.llvm_constant(Attribute::of_int(line.into(), i32t.clone()), i32t);
        let one = cr.llvm_constant(Attribute::of_int(1, i64t.clone()), i64t);
        cr.llvm_call("__assertfail", &[m, fi, l, fu, one], &[]);
        cr.erase(op);
        true
    }
}
