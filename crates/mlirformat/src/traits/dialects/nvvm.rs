//! nvvm 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `NVVMDialect.cpp`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, AttrTrait, Context, FloatKind, Ty, TypeData, TypeTrait};

use crate::dialects::nvvm::{BlockScaleFormat, CTAGroupKind, CacheEvictionPriority, ClusterLaunchControlQueryType, FPRoundingMode, LdStMatrixEltType, LdStMatrixShape, LoadCacheModifierKind, MMAB1Op, MMABlockScaleKind, MMAFrag, MMAIntOverflow, MMALayout, MMAShape, MMATypes, MatchSyncKind, MemScopeKind, MmaOp, PermuteMode, PrefetchCacheLevel, ProxyKind, ReductionKind, SaturationMode, ScaleVecSize, SharedSpace, TMALoadMode, TMAStoreMode, Tcgen05CpMulticast, Tcgen05CpShape, Tcgen05LdStShape, Tcgen05MMABlockScale, Tcgen05MMACollectorOp, Tcgen05MMAKind, TensormapElemtype, TensormapField, TensormapFillMode, TensormapInterleaveLayout, TensormapSwizzleAtomicity, TensormapSwizzleMode, VoteSyncKind, WGMMAScaleIn, WGMMATypes};
use crate::{Cases, Constraint, LLVM_PointerInAddressSpace, Printer, TypeConstraint, VerifyMsg};
use crate::shaped::Shaped;
use crate::dialects::llvm::LlvmStruct;

/// 布尔属性（没写为 false）
fn flag(ctx: &Context, a: &Option<Attr>) -> bool {
    a.is_some_and(|a| matches!(ctx.attr_data(a), AttrData::Bool(true) | AttrData::Unit))
}

fn int(ctx: &Context, a: &Attr) -> Option<i64> {
    ctx.attr_data(*a).as_i64()
}

/// 指针在 `!llvm.ptr<N>` 地址空间（上游 `isPtrInAddrSpace`）
fn in_space<const N: u32>(ctx: &Context, v: Ty) -> bool {
    LLVM_PointerInAddressSpace::<N>::holds(ctx, v)
}

fn is_kind(ctx: &Context, t: Ty, k: FloatKind) -> bool {
    *ctx.ty_data(t) == TypeData::Float(k)
}

/// 上游 `cpAsyncBulkTensorCommonVerifier`
fn tensor_common(dims: usize, im2col: bool, offsets: usize) -> Result<(), crate::VerifyMsg> {
    if !(1..=5).contains(&dims) {
        return Err(VerifyMsg::plain(String::from("expects coordinates between 1 to 5 dimension")));
    }
    if im2col {
        if dims < 3 {
            return Err(VerifyMsg::plain(String::from("to use im2col mode, the tensor has to be at least 3-dimensional")));
        }
        if offsets != 0 && dims != offsets + 2 {
            return Err(VerifyMsg::plain(String::from("im2col offsets must be 2 less than number of coordinates")));
        }
    }
    Ok(())
}

/// `cp.async.bulk.tensor.global.shared.cta`（`CpAsyncBulkTensorSharedCTAToGlobalOp::verify`）
pub struct TensorStore;

impl Constraint<(&[Ty], Option<Ty>, &Option<TMAStoreMode>, Option<Ty>)> for TensorStore {
    fn check(_: &Context, (coords, hint, mode, pred): (&[Ty], Option<Ty>, &Option<TMAStoreMode>, Option<Ty>)) -> Result<(), crate::VerifyMsg> {
        let mode = mode.unwrap_or_default();
        if pred.is_some() {
            if mode != TMAStoreMode::tile {
                return Err(VerifyMsg::plain(String::from("Inline-ptx lowering supported only for Tile mode.")));
            }
            if hint.is_some() {
                return Err(VerifyMsg::plain(String::from("Inline-ptx lowering unsupported with L2 cache-hint.")));
            }
        }
        match mode {
            TMAStoreMode::tile => tensor_common(coords.len(), false, 0),
            TMAStoreMode::im2col => tensor_common(coords.len(), true, 0),
            _ if coords.len() != 5 => Err(VerifyMsg::plain(String::from("Scatter4 mode expects 5 coordinates"))),
            _ => Ok(()),
        }
    }
}

/// `cp.async.shared.global`（`CpAsyncOp::verify`）
pub struct CpAsync;

impl Constraint<(&Attr, &LoadCacheModifierKind)> for CpAsync {
    fn check(ctx: &Context, (size, modifier): (&Attr, &LoadCacheModifierKind)) -> Result<(), crate::VerifyMsg> {
        use LoadCacheModifierKind::{ca, cg};
        let size = int(ctx, size).unwrap_or(0);
        if ![ca, cg].contains(modifier) {
            return Err(VerifyMsg::plain(String::from("Only CG and CA cache modifiers are supported.")));
        }
        if ![4, 8, 16].contains(&size) {
            return Err(VerifyMsg::plain(String::from("expected byte size to be either 4, 8 or 16.")));
        }
        if *modifier == cg && size != 16 {
            return Err(VerifyMsg::plain(String::from("CG cache modifier is only support for 16 bytes copy.")));
        }
        Ok(())
    }
}

/// 上游 `verifyTMALoadParams`
fn tma_load(dims: usize, offsets: usize, mode: TMALoadMode) -> Result<(), crate::VerifyMsg> {
    if !(1..=5).contains(&dims) {
        return Err(VerifyMsg::plain(String::from("expects coordinates between 1 to 5 dimension")));
    }
    let check = |im2col: bool, want: usize| -> Result<(), crate::VerifyMsg> {
        if im2col && dims < 3 {
            return Err(VerifyMsg::plain(format!("to use {} mode, the tensor has to be at least 3-dimensional", mode.word())));
        }
        if offsets != want {
            return Err(VerifyMsg::plain(format!(" im2col offsets expected {want} (provided {offsets})")));
        }
        Ok(())
    };
    match mode {
        TMALoadMode::tile => check(false, 0),
        TMALoadMode::im2col => check(true, dims - 2),
        TMALoadMode::im2col_w | TMALoadMode::im2col_w_128 => check(true, 2),
        _ if dims == 5 => check(false, 0),
        _ => Err(VerifyMsg::plain(String::from("Gather4 mode expects 5 coordinates"))),
    }
}

/// `cp.async.bulk.tensor.prefetch`（`CpAsyncBulkTensorPrefetchOp::verify`）
pub struct TensorPrefetch;

impl Constraint<(&[Ty], &[Ty], &Option<TMALoadMode>)> for TensorPrefetch {
    fn check(_: &Context, (coords, offsets, mode): (&[Ty], &[Ty], &Option<TMALoadMode>)) -> Result<(), crate::VerifyMsg> {
        tma_load(coords.len(), offsets.len(), mode.unwrap_or_default())
    }
}

/// `cp.async.bulk.tensor.shared.cluster.global`（`CpAsyncBulkTensorGlobalToSharedClusterOp::verify`）
pub struct TensorLoad;

type TensorLoadArgs<'f> = (Ty, &'f [Ty], &'f [Ty], Option<Ty>, &'f Option<TMALoadMode>, &'f Option<Attr>, &'f Option<CTAGroupKind>, Option<Ty>);

impl Constraint<TensorLoadArgs<'_>> for TensorLoad {
    fn check(ctx: &Context, (dst, coords, offsets, multicast, mode, cta_only, group, pred): TensorLoadArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let mode = mode.unwrap_or_default();
        let cta_only = flag(ctx, cta_only);
        if pred.is_some() {
            if cta_only {
                return Err(VerifyMsg::plain(String::from("Predicate is supported only for shared::cluster mode.")));
            }
            if mode != TMALoadMode::tile && mode != TMALoadMode::im2col {
                return Err(VerifyMsg::plain(String::from("Predicate is supported only for Tile and Im2col modes.")));
            }
        } else {
            let ok = if cta_only { in_space::<3>(ctx, dst) } else { in_space::<7>(ctx, dst) };
            if !ok {
                return Err(VerifyMsg::plain(String::from(if cta_only {
                    "Shared::cta destination requires address-space 3."
                } else {
                    "Shared::cluster destination requires address-space 7."
                })));
            }
            if cta_only {
                if multicast.is_some() {
                    return Err(VerifyMsg::plain(String::from("Multicast is not supported with shared::cta mode.")));
                }
                if group.is_some() {
                    return Err(VerifyMsg::plain(String::from("CTAGroup is not supported with shared::cta mode.")));
                }
            }
        }
        tma_load(coords.len(), offsets.len(), mode)
    }
}

/// `cp.async.bulk.tensor.reduce`（`CpAsyncBulkTensorReduceOp::verify`）
pub struct TensorReduce;

impl Constraint<(&Option<TMAStoreMode>, &[Ty])> for TensorReduce {
    fn check(_: &Context, (mode, coords): (&Option<TMAStoreMode>, &[Ty])) -> Result<(), crate::VerifyMsg> {
        match mode.unwrap_or_default() {
            TMAStoreMode::tile => tensor_common(coords.len(), false, 0),
            TMAStoreMode::im2col => tensor_common(coords.len(), true, 0),
            _ => Err(VerifyMsg::plain(String::from("Scatter mode unsupported for CpAsyncBulkTensorReduceOp"))),
        }
    }
}

/// `cp.async.bulk.shared.cluster.global`（`CpAsyncBulkGlobalToSharedClusterOp::verify`）
pub struct BulkLoad;

impl Constraint<(Ty, Option<Ty>)> for BulkLoad {
    fn check(ctx: &Context, (dst, multicast): (Ty, Option<Ty>)) -> Result<(), crate::VerifyMsg> {
        if in_space::<3>(ctx, dst) && multicast.is_some() {
            return Err(VerifyMsg::plain(String::from("Multicast is not supported with shared::cta mode.")));
        }
        Ok(())
    }
}

/// 上游 `verifyMBarrierArriveLikeOp`
fn arrive_like(ctx: &Context, addr: Ty, scope: &Option<MemScopeKind>, has_ret: bool) -> Result<(), crate::VerifyMsg> {
    if !matches!(scope.unwrap_or_default(), MemScopeKind::cta | MemScopeKind::cluster) {
        return Err(VerifyMsg::plain(String::from("mbarrier scope must be either CTA or Cluster")));
    }
    if in_space::<7>(ctx, addr) && has_ret {
        return Err(VerifyMsg::plain(String::from("mbarrier in shared_cluster space cannot return any value")));
    }
    Ok(())
}

/// `mbarrier.arrive` / `arrive_drop` / `arrive_drop.expect_tx`（带可选结果）
pub struct MBarrierArrive;

impl Constraint<(Ty, &Option<MemScopeKind>, Option<Ty>)> for MBarrierArrive {
    fn check(ctx: &Context, (addr, scope, res): (Ty, &Option<MemScopeKind>, Option<Ty>)) -> Result<(), crate::VerifyMsg> {
        arrive_like(ctx, addr, scope, res.is_some())
    }
}

/// `mbarrier.expect_tx` / `complete_tx` / `test.wait` / `try_wait`（结果不算）
pub struct MBarrierScope;

impl Constraint<(Ty, &Option<MemScopeKind>)> for MBarrierScope {
    fn check(ctx: &Context, (addr, scope): (Ty, &Option<MemScopeKind>)) -> Result<(), crate::VerifyMsg> {
        arrive_like(ctx, addr, scope, false)
    }
}

/// `mbarrier.arrive.expect_tx`（`MBarrierArriveExpectTxOp::verify`）
pub struct MBarrierArriveExpectTx;

type ExpectTxArgs<'f> = (Ty, &'f Option<MemScopeKind>, &'f Option<Attr>, Option<Ty>, Option<Ty>);

impl Constraint<ExpectTxArgs<'_>> for MBarrierArriveExpectTx {
    fn check(ctx: &Context, (addr, scope, relaxed, pred, res): ExpectTxArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if pred.is_some() {
            if scope.unwrap_or_default() != MemScopeKind::cta {
                return Err(VerifyMsg::plain(String::from("mbarrier scope must be CTA when using predicate")));
            }
            if in_space::<7>(ctx, addr) {
                return Err(VerifyMsg::plain(String::from("mbarrier in shared_cluster space is not supported when using predicate")));
            }
            if res.is_some() {
                return Err(VerifyMsg::plain(String::from("return-value is not supported when using predicate")));
            }
            if flag(ctx, relaxed) {
                return Err(VerifyMsg::plain(String::from("mbarrier with relaxed semantics is not supported when using predicate")));
            }
        }
        arrive_like(ctx, addr, scope, res.is_some())
    }
}

/// `convert.float.to.tf32`（`ConvertFloatToTF32Op::verify`）
pub struct ConvertToTf32;

impl Constraint<(&Option<FPRoundingMode>, &Option<Attr>)> for ConvertToTf32 {
    fn check(ctx: &Context, (rnd, relu): (&Option<FPRoundingMode>, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        use FPRoundingMode::{rn, rna, rz};
        match rnd.unwrap_or_default() {
            rna if flag(ctx, relu) => Err(VerifyMsg::plain(String::from("Relu not supported with rna rounding mode."))),
            rna | rn | rz => Ok(()),
            _ => Err(VerifyMsg::plain(String::from("Only {rn,rz,rna} rounding modes supported for ConvertFloatToTF32Op."))),
        }
    }
}

/// 只认几种目标类型的转换：第 `which` 种允许的类型与上游报错（f32x2→f6x2、f16x2→f8x2、f32x2→f4x2、f32x4→f8x4 / f6x4 / f4x4）
fn dst_rule(which: u8) -> (&'static [FloatKind], &'static str) {
    use FloatKind as K;
    match which {
        0 => (&[K::F6E2M3FN, K::F6E3M2FN], "Only 'f6E2M3FN' and 'f6E3M2FN' types are supported for conversions from f32x2 to f6x2."),
        1 => (&[K::F8E4M3FN, K::F8E5M2], "Only 'f8E4M3FN' and 'f8E5M2' types are supported for conversions from f16x2 to f8x2."),
        2 => (&[K::F4E2M1FN], "Only 'f4E2M1FN' type is supported for conversions from f32x2 to f4x2."),
        3 => (&[K::F8E4M3FN, K::F8E5M2], "Only 'f8E4M3FN' and 'f8E5M2' types are supported for conversions from f32x4 to f8x4."),
        4 => (&[K::F6E2M3FN, K::F6E3M2FN], "Only 'f6E2M3FN' and 'f6E3M2FN' types are supported for conversions from f32x4 to f6x4."),
        _ => (&[K::F4E2M1FN], "Only 'f4E2M1FN' type is supported for conversions from f32x4 to f4x4."),
    }
}

fn dst_in(ctx: &Context, which: u8, dst: Ty) -> Result<(), crate::VerifyMsg> {
    let (ok, msg) = dst_rule(which);
    if !ok.iter().any(|k| is_kind(ctx, dst, *k)) {
        return Err(String::from(msg).into());
    }
    Ok(())
}

/// `ConvertF32x2ToF6x2Op::verify`
pub struct ConvertF32x2ToF6x2;

impl Constraint<(Ty,)> for ConvertF32x2ToF6x2 {
    fn check(ctx: &Context, (dst,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        dst_in(ctx, 0, dst)
    }
}

/// `ConvertF16x2ToF8x2Op::verify`
pub struct ConvertF16x2ToF8x2;

impl Constraint<(Ty,)> for ConvertF16x2ToF8x2 {
    fn check(ctx: &Context, (dst,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        dst_in(ctx, 1, dst)
    }
}

/// `ConvertF32x2ToF4x2Op::verify`
pub struct ConvertF32x2ToF4x2;

impl Constraint<(Ty,)> for ConvertF32x2ToF4x2 {
    fn check(ctx: &Context, (dst,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        dst_in(ctx, 2, dst)
    }
}

/// `ConvertF32x4ToF8x4Op::verify`
pub struct ConvertF32x4ToF8x4;

impl Constraint<(Ty,)> for ConvertF32x4ToF8x4 {
    fn check(ctx: &Context, (dst,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        dst_in(ctx, 3, dst)
    }
}

/// `ConvertF32x4ToF6x4Op::verify`
pub struct ConvertF32x4ToF6x4;

impl Constraint<(Ty,)> for ConvertF32x4ToF6x4 {
    fn check(ctx: &Context, (dst,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        dst_in(ctx, 4, dst)
    }
}

/// `ConvertF32x4ToF4x4Op::verify`
pub struct ConvertF32x4ToF4x4;

impl Constraint<(Ty,)> for ConvertF32x4ToF4x4 {
    fn check(ctx: &Context, (dst,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        dst_in(ctx, 5, dst)
    }
}

/// f32x2 / bf16x2 → f8x2（`ConvertF32x2ToF8x2Op` / `ConvertBF16x2ToF8x2Op::verify`）；`FROM` 是报错里的源名
fn to_f8x2(ctx: &Context, from: &str, dst: Ty, rnd: &Option<FPRoundingMode>, sat_mode: &Option<SaturationMode>, relu: bool) -> Result<(), crate::VerifyMsg> {
    let (rnd, sat_mode) = (rnd.unwrap_or_default(), sat_mode.unwrap_or_default());
    if is_kind(ctx, dst, FloatKind::F8E4M3FN) || is_kind(ctx, dst, FloatKind::F8E5M2) {
        if rnd != FPRoundingMode::rn {
            return Err(format!("Only RN rounding mode is supported for conversions from {from} to 'f8E4M3FN' and 'f8E5M2' types").into());
        }
        if sat_mode != SaturationMode::satfinite {
            return Err(format!("Only SATFINITE saturation mode is supported for conversions from {from} to 'f8E4M3FN' and 'f8E5M2' types").into());
        }
        return Ok(());
    }
    if is_kind(ctx, dst, FloatKind::F8E8M0FNU) {
        if rnd != FPRoundingMode::rz && rnd != FPRoundingMode::rp {
            return Err(format!("Only RZ and RP rounding modes are supported for conversions from {from} to 'f8E8M0FNU' type").into());
        }
        if relu {
            return Err(String::from("relu not supported for conversions to 'f8E8M0FNU' type").into());
        }
        return Ok(());
    }
    Err(String::from("Only 'f8E4M3FN', 'f8E5M2', and 'f8E8M0FNU' types are supported for conversions from f32x2 to f8x2").into())
}

/// `convert.f32x2.to.f8x2`
pub struct ConvertF32x2ToF8x2;

type F8x2Args<'f> = (&'f Option<FPRoundingMode>, &'f Option<SaturationMode>, &'f Option<Attr>, Ty);

impl Constraint<F8x2Args<'_>> for ConvertF32x2ToF8x2 {
    fn check(ctx: &Context, (rnd, sat, relu, dst): F8x2Args<'_>) -> Result<(), crate::VerifyMsg> {
        to_f8x2(ctx, "f32x2", dst, rnd, sat, flag(ctx, relu))
    }
}

/// `convert.bf16x2.to.f8x2`
pub struct ConvertBf16x2ToF8x2;

impl Constraint<F8x2Args<'_>> for ConvertBf16x2ToF8x2 {
    fn check(ctx: &Context, (rnd, sat, relu, dst): F8x2Args<'_>) -> Result<(), crate::VerifyMsg> {
        to_f8x2(ctx, "bf16x2", dst, rnd, sat, flag(ctx, relu))
    }
}

/// `convert.f8x2.to.bf16x2`（`ConvertF8x2ToBF16x2Op::verify`）
pub struct ConvertF8x2ToBf16x2;

impl Constraint<(Option<Ty>, Ty, &Option<SaturationMode>, &Option<Attr>)> for ConvertF8x2ToBf16x2 {
    fn check(ctx: &Context, (scale, src_ty, sat_mode, relu): (Option<Ty>, Ty, &Option<SaturationMode>, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        if is_kind(ctx, src_ty, FloatKind::F8E8M0FNU) {
            if sat_mode.unwrap_or_default() != SaturationMode::none {
                return Err(String::from("Only NONE saturation mode is supported for conversions from 'f8E8M0FNU' type").into());
            }
            if scale.is_some() {
                return Err(String::from("scaleFactor not supported for conversions from 'f8E8M0FNU' type").into());
            }
            if flag(ctx, relu) {
                return Err(String::from("relu not supported for conversions from 'f8E8M0FNU' type").into());
            }
        }
        Ok(())
    }
}

/// `nvvm.prmt`（`PermuteOp::verify`）
pub struct Permute;

impl Constraint<(Option<Ty>, &PermuteMode)> for Permute {
    fn check(_: &Context, (hi, mode): (Option<Ty>, &PermuteMode)) -> Result<(), crate::VerifyMsg> {
        let m = mode.word();
        let needs = matches!(mode, PermuteMode::default | PermuteMode::f4e | PermuteMode::b4e);
        if needs && hi.is_none() {
            return Err(VerifyMsg::plain(format!("mode '{m}' requires 'hi' operand.")));
        }
        if !needs && hi.is_some() {
            return Err(VerifyMsg::plain(format!("mode '{m}' does not accept 'hi' operand.")));
        }
        Ok(())
    }
}

/// f32x2 → f16x2 / bf16x2（`verifyConvertF32x2ToFP16x2Op`）
fn to_fp16x2(dst: &str, bits: Option<Ty>, rnd: &Option<FPRoundingMode>) -> Result<(), crate::VerifyMsg> {
    use FPRoundingMode::{rn, rs, rz};
    let rnd = rnd.unwrap_or_default();
    if ![rn, rz, rs].contains(&rnd) {
        return Err(format!("Only RN, RZ, and RS rounding modes are supported for conversions from f32x2 to {dst}.").into());
    }
    if rnd == rs && bits.is_none() {
        return Err(String::from("random_bits is required for RS rounding mode.").into());
    }
    if rnd != rs && bits.is_some() {
        return Err(String::from("random_bits not supported for RN and RZ rounding modes.").into());
    }
    Ok(())
}

/// `ConvertF32x2ToF16x2Op::verify`
pub struct ConvertF32x2ToF16x2;

impl Constraint<(Option<Ty>, &Option<FPRoundingMode>)> for ConvertF32x2ToF16x2 {
    fn check(_: &Context, (bits, rnd): (Option<Ty>, &Option<FPRoundingMode>)) -> Result<(), crate::VerifyMsg> {
        to_fp16x2("f16x2", bits, rnd)
    }
}

/// `ConvertF32x2ToBf16x2Op::verify`
pub struct ConvertF32x2ToBf16x2;

impl Constraint<(Option<Ty>, &Option<FPRoundingMode>)> for ConvertF32x2ToBf16x2 {
    fn check(_: &Context, (bits, rnd): (Option<Ty>, &Option<FPRoundingMode>)) -> Result<(), crate::VerifyMsg> {
        to_fp16x2("bf16x2", bits, rnd)
    }
}

/// `nvvm.st.bulk`（`BulkStoreOp::verify`）
pub struct BulkStore;

impl Constraint<(&Option<Attr>,)> for BulkStore {
    fn check(ctx: &Context, (init,): (&Option<Attr>,)) -> Result<(), crate::VerifyMsg> {
        let v = init.and_then(|a| int(ctx, &a)).unwrap_or(0);
        if v != 0 {
            return Err(format!("only 0 is supported for initVal, got {v}").into());
        }
        Ok(())
    }
}

/// `nvvm.pmevent`（`PMEventOp::verify`）
pub struct PmEvent;

impl Constraint<(&Option<Attr>, &Option<Attr>)> for PmEvent {
    fn check(ctx: &Context, (mask, id): (&Option<Attr>, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        match (mask, id) {
            (None, None) => Err(String::from("either `id` or `mask` must be set").into()),
            (Some(_), Some(_)) => Err(String::from("`id` and `mask` cannot be set at the same time").into()),
            (_, Some(i)) if int(ctx, i).is_some_and(|v| !(0..=15).contains(&v)) => Err(String::from("`id` must be between 0 and 15").into()),
            _ => Ok(()),
        }
    }
}

/// `!llvm.struct<(a, b)>` 的元素类型；不是字面 struct 时为 `None`
fn struct_fields(ctx: &Context, t: Ty) -> Option<Vec<Ty>> {
    LlvmStruct::of(t, ctx).filter(|s| s.name.is_none())?.fields
}

fn int_w(ctx: &Context, t: Ty, w: u32) -> bool {
    matches!(ctx.ty_data(t), TypeData::Integer { width, .. } if *width == w)
}

/// 标量或 vector 的元素
fn base(ctx: &Context, t: Ty) -> Ty {
    Shaped::elem_of(t, ctx)
}

/// `nvvm.shfl.sync`（`ShflOp::verify`）
pub struct Shfl;

impl Constraint<(Ty, &bool, Ty)> for Shfl {
    fn check(ctx: &Context, (val, rvi, res): (Ty, &bool, Ty)) -> Result<(), crate::VerifyMsg> {
        let vt = val;
        let err = |desc: &str, want: Ty, got: Ty| Err(format!("expected {desc} to be of type '{want}' but got '{got}' instead", want = Printer::type_text(ctx, want), got = Printer::type_text(ctx, got)).into());
        if let Some(fs) = struct_fields(ctx, res) {
            if !*rvi {
                return Err(String::from("\"return_value_and_is_valid\" attribute must be specified when the return type is a struct type").into());
            }
            if fs.len() != 2 {
                return Err(String::from("expected return type to be a two-element struct").into());
            }
            if fs[0] != vt {
                return err("first element in the returned struct", vt, fs[0]);
            }
            if !int_w(ctx, fs[1], 1) {
                return err("second element in the returned struct", Ty::I1, fs[1]);
            }
        } else {
            if *rvi {
                return Err(String::from("expected return type to be a two-element struct").into());
            }
            if res != vt {
                return err("return type", vt, res);
            }
        }
        Ok(())
    }
}

/// `nvvm.ldmatrix`（`LdMatrixOp::verify`）
pub struct NvvmLdMatrix;

type LdMatrixArgs<'f> = (&'f Attr, &'f MMALayout, &'f LdStMatrixShape, &'f LdStMatrixEltType, Ty);

impl Constraint<LdMatrixArgs<'_>> for NvvmLdMatrix {
    fn check(ctx: &Context, (num, layout, shape, elt, res): LdMatrixArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let num = int(ctx, num).unwrap_or(0);
        let LdStMatrixShape { m, n } = *shape;
        use LdStMatrixEltType::{b8, b8x16_b4x16_p64, b8x16_b6x16_p32};
        match (m, n) {
            (8, 8) => {
                if ![1, 2, 4].contains(&num) {
                    return Err(String::from("expected num attribute to be 1, 2 or 4 for 8x8 matrix").into());
                }
                if *elt != LdStMatrixEltType::b16 {
                    return Err(String::from("expected element type to be b16 for 8x8 matrix").into());
                }
            }
            (8, 16) => {
                if ![1, 2, 4].contains(&num) {
                    return Err(String::from("expected num attribute to be 1, 2 or 4 for 8x16 matrix").into());
                }
                if *layout != MMALayout::row {
                    return Err(String::from("expected layout to be row for 8x16 matrix").into());
                }
                if ![b8x16_b4x16_p64, b8x16_b6x16_p32].contains(elt) {
                    return Err(String::from("expected element type to be b8x16.b4x16_p64 or b8x16.b6x16_p32 for 8x16 matrix").into());
                }
            }
            (16, 16) => {
                if ![1, 2].contains(&num) {
                    return Err(String::from("expected num attribute to be 1 or 2 for 16x16 matrix").into());
                }
                if *layout != MMALayout::col {
                    return Err(String::from("expected layout to be col for 16x16 matrix").into());
                }
                if ![b8, b8x16_b4x16_p64, b8x16_b6x16_p32].contains(elt) {
                    return Err(String::from("expected element type to be b8, b8x16.b4x16_p64 or b8x16.b6x16_p32 for 16x16 matrix").into());
                }
            }
            _ => return Err(String::from("expected shape to be 8x8, 8x16 or 16x16").into()),
        }
        let count = if m == 16 && n == 16 { num * 2 } else { num };
        if count == 1 && !int_w(ctx, res, 32) {
            return Err(String::from("expected destination type is i32").into());
        }
        if (count == 2 || count == 4) && struct_fields(ctx, res).is_none_or(|fs| fs.len() as i64 != count || !fs.iter().all(|&f| int_w(ctx, f, 32))) {
            return Err(format!("expected destination type is a structure of {count} elements of type i32").into());
        }
        Ok(())
    }
}

/// `nvvm.stmatrix`（`StMatrixOp::verify`）
pub struct StMatrix;

impl Constraint<(&[Ty], &MMALayout, &LdStMatrixShape, &LdStMatrixEltType)> for StMatrix {
    fn check(_: &Context, (sources, layout, shape, elt): (&[Ty], &MMALayout, &LdStMatrixShape, &LdStMatrixEltType)) -> Result<(), crate::VerifyMsg> {
        if ![1, 2, 4].contains(&sources.len()) {
            return Err(String::from("expected num attribute to be 1, 2 or 4").into());
        }
        match (shape.m, shape.n) {
            (8, 8) if *elt != LdStMatrixEltType::b16 => Err(String::from("expected element type to be B16 for 8x8 matrix").into()),
            (8, 8) => Ok(()),
            (16, 8) if *elt != LdStMatrixEltType::b8 => Err(String::from("expected element type to be B8 for 16x8 matrix").into()),
            (16, 8) if *layout != MMALayout::col => Err(String::from("expected layout to be col for 16x8 matrix").into()),
            (16, 8) => Ok(()),
            _ => Err(String::from("expected shape to be 8x8 or 16x8").into()),
        }
    }
}

/// `nvvm.movmatrix`（`MovMatrixOp::verify`）
pub struct MovMatrix;

impl Constraint<(&LdStMatrixShape, &Option<MMALayout>, &LdStMatrixEltType)> for MovMatrix {
    fn check(_: &Context, (shape, layout, elt): (&LdStMatrixShape, &Option<MMALayout>, &LdStMatrixEltType)) -> Result<(), crate::VerifyMsg> {
        if (shape.m, shape.n) != (8, 8) {
            return Err(String::from("expected shape to be 8x8").into());
        }
        if layout.is_some_and(|l| l != MMALayout::col) {
            return Err(String::from("expected layout to be col").into());
        }
        if *elt != LdStMatrixEltType::b16 {
            return Err(String::from("expected element type to be b16").into());
        }
        Ok(())
    }
}

/// `nvvm.fence.proxy`（`FenceProxyOp::verify`）
pub struct FenceProxy;

impl Constraint<(&ProxyKind, &Option<SharedSpace>)> for FenceProxy {
    fn check(_: &Context, (kind, space): (&ProxyKind, &Option<SharedSpace>)) -> Result<(), crate::VerifyMsg> {
        let shared = *kind == ProxyKind::async_shared;
        if shared && space.is_none() {
            return Err(String::from("async_shared fence requires space attribute").into());
        }
        if !shared && space.is_some() {
            return Err(String::from("only async_shared fence can have space attribute").into());
        }
        Ok(())
    }
}

/// `fence.proxy.acquire` / `release`：generic → tensormap
pub struct FenceProxyUni;

impl Constraint<(&Option<ProxyKind>, &Option<ProxyKind>)> for FenceProxyUni {
    fn check(_: &Context, (from, to): (&Option<ProxyKind>, &Option<ProxyKind>)) -> Result<(), crate::VerifyMsg> {
        if from.is_some_and(|p| p != ProxyKind::generic) {
            return Err(String::from("uni-directional proxies only support generic for from_proxy attribute").into());
        }
        if to.is_some_and(|p| p != ProxyKind::tensormap) {
            return Err(String::from("uni-directional proxies only support tensormap for to_proxy attribute").into());
        }
        Ok(())
    }
}

/// `fence.proxy.sync_restrict`：generic → async
pub struct FenceProxySyncRestrict;

impl Constraint<(&Option<ProxyKind>, &Option<ProxyKind>)> for FenceProxySyncRestrict {
    fn check(_: &Context, (from, to): (&Option<ProxyKind>, &Option<ProxyKind>)) -> Result<(), crate::VerifyMsg> {
        if from.is_some_and(|p| p != ProxyKind::generic) {
            return Err(String::from("only generic is support for from_proxy attribute").into());
        }
        if to.is_some_and(|p| p != ProxyKind::async_) {
            return Err(String::from("only async is supported for to_proxy attribute").into());
        }
        Ok(())
    }
}

/// `nvvm.setmaxregister`（`SetMaxRegisterOp::verify`）
pub struct SetMaxRegister;

impl Constraint<(&Attr,)> for SetMaxRegister {
    fn check(ctx: &Context, (count,): (&Attr,)) -> Result<(), crate::VerifyMsg> {
        let c = int(ctx, count).unwrap_or(0);
        if c % 8 != 0 {
            return Err(String::from("new register size must be multiple of 8").into());
        }
        if !(24..=256).contains(&c) {
            return Err(String::from("new register size must be in between 24 to 256").into());
        }
        Ok(())
    }
}

/// `nvvm.tcgen05.cp`（`Tcgen05CpOp::verify`）
pub struct Tcgen05Cp;

impl Constraint<(&Tcgen05CpShape, &Option<Tcgen05CpMulticast>)> for Tcgen05Cp {
    fn check(_: &Context, (shape, mc): (&Tcgen05CpShape, &Option<Tcgen05CpMulticast>)) -> Result<(), crate::VerifyMsg> {
        use Tcgen05CpMulticast as M;
        use Tcgen05CpShape as Sh;
        let mc = mc.unwrap_or_default();
        match shape {
            Sh::shape_64x128b if mc != M::warpx2_01_23 && mc != M::warpx2_02_13 => {
                Err(VerifyMsg::plain(String::from("Shape 64x128b requires multicast warpx2_01_23 or warpx2_02_13 for tcgen05.cp Op")))
            }
            Sh::shape_32x128b if mc != M::warpx4 => Err(VerifyMsg::plain(String::from("Shape 32x128b requires multicast warpx4 for tcgen05.cp Op"))),
            Sh::shape_128x256b | Sh::shape_128x128b | Sh::shape_4x256b if mc != M::none => {
                Err(VerifyMsg::plain(String::from("Invalid multicast type for tcgen05.cp Op")))
            }
            _ => Ok(()),
        }
    }
}

/// `nvvm.match.sync`（`MatchSyncOp::verify`）
pub struct MatchSync;

impl Constraint<(&MatchSyncKind, Ty)> for MatchSync {
    fn check(ctx: &Context, (kind, res): (&MatchSyncKind, Ty)) -> Result<(), crate::VerifyMsg> {
        if *kind == MatchSyncKind::all {
            if struct_fields(ctx, res).is_none_or(|fs| fs.len() != 2 || !int_w(ctx, fs[0], 32) || !int_w(ctx, fs[1], 1)) {
                return Err(String::from("match.sync 'all' returns a two element struct with first element as i32 and second element as i1").into());
            }
        } else if !int_w(ctx, res, 32) {
            return Err(String::from("match.sync 'any' returns an i32").into());
        }
        Ok(())
    }
}

/// `nvvm.vote.sync`（`VoteSyncOp::verify`）
pub struct VoteSync;

impl Constraint<(&VoteSyncKind, Ty)> for VoteSync {
    fn check(ctx: &Context, (kind, res): (&VoteSyncKind, Ty)) -> Result<(), crate::VerifyMsg> {
        if *kind == VoteSyncKind::ballot {
            if !int_w(ctx, res, 32) {
                return Err(String::from("vote.sync 'ballot' returns an i32").into());
            }
        } else if !int_w(ctx, res, 1) {
            return Err(String::from("vote.sync 'any', 'all' and 'uni' returns an i1").into());
        }
        Ok(())
    }
}

/// `!llvm.ptr<N>` 的地址空间（没写为 0）
fn space(ctx: &Context, t: Ty) -> Option<u32> {
    (0..=7).find(|n| match n {
        0 => LLVM_PointerInAddressSpace::<0>::holds(ctx, t),
        1 => LLVM_PointerInAddressSpace::<1>::holds(ctx, t),
        2 => LLVM_PointerInAddressSpace::<2>::holds(ctx, t),
        3 => LLVM_PointerInAddressSpace::<3>::holds(ctx, t),
        4 => LLVM_PointerInAddressSpace::<4>::holds(ctx, t),
        5 => LLVM_PointerInAddressSpace::<5>::holds(ctx, t),
        6 => LLVM_PointerInAddressSpace::<6>::holds(ctx, t),
        _ => LLVM_PointerInAddressSpace::<7>::holds(ctx, t),
    })
}

/// `nvvm.prefetch`（`PrefetchOp::verify`）
pub struct NvvmPrefetch;

type PrefetchArgs<'f> = (&'f Option<PrefetchCacheLevel>, &'f Option<CacheEvictionPriority>, Ty, Option<Ty>, &'f bool, &'f bool, &'f bool);

impl Constraint<PrefetchArgs<'_>> for NvvmPrefetch {
    fn check(ctx: &Context, (level, evict, addr, pred, tensormap, uniform, in_param): PrefetchArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let sp = space(ctx, addr).unwrap_or(99);
        if *tensormap && level.is_some() {
            return Err(String::from("cannot specify both tensormap and cache level").into());
        }
        if *tensormap {
            if sp != 0 && sp != 4 {
                return Err(String::from("prefetch tensormap requires a generic or constant pointer").into());
            }
            if evict.is_some() {
                return Err(String::from("prefetch tensormap does not support eviction priority").into());
            }
            if *in_param && sp != 0 {
                return Err(String::from("in_param_space can only be specified for a generic pointer").into());
            }
        } else if let Some(level) = level {
            if sp != 0 && sp != 1 && sp != 5 {
                return Err(String::from("prefetch to cache level requires a generic, global, or local pointer").into());
            }
            if *uniform {
                if *level != PrefetchCacheLevel::L1 {
                    return Err(String::from("unsupported cache level, the only supported uniform cache level is L1").into());
                }
                if sp != 0 {
                    return Err(String::from("prefetch to uniform cache requires a generic pointer").into());
                }
            }
            if let Some(e) = evict {
                if *level != PrefetchCacheLevel::L2 {
                    return Err(String::from("cache eviction priority supported only for cache level L2").into());
                }
                if sp != 1 {
                    return Err(String::from("cache eviction priority requires a global pointer").into());
                }
                if !matches!(e, CacheEvictionPriority::evict_normal | CacheEvictionPriority::evict_last) {
                    return Err(String::from("unsupported cache eviction priority, only evict_last and evict_normal are supported").into());
                }
            }
            if pred.is_some() {
                return Err(String::from("predicate supported only on prefetch tensormap").into());
            }
        } else {
            return Err(String::from("requires specification of either cache level or tensormap").into());
        }
        Ok(())
    }
}

/// `nvvm.clusterlaunchcontrol.query.cancel`（`ClusterLaunchControlQueryCancelOp::verify`）
pub struct QueryCancel;

impl Constraint<(&ClusterLaunchControlQueryType, Ty)> for QueryCancel {
    fn check(ctx: &Context, (q, res): (&ClusterLaunchControlQueryType, Ty)) -> Result<(), crate::VerifyMsg> {
        if *q == ClusterLaunchControlQueryType::is_canceled {
            if !int_w(ctx, res, 1) {
                return Err(String::from("is_canceled query type returns an i1").into());
            }
        } else if !int_w(ctx, res, 32) {
            return Err(String::from("get_first_cta_id_x, get_first_cta_id_y, get_first_cta_id_z query types return an i32").into());
        }
        Ok(())
    }
}

/// `nvvm.redux.sync`（`ReduxOp::verify`）
pub struct Redux;

impl Constraint<(&ReductionKind, &Option<Attr>, &Option<Attr>, Ty)> for Redux {
    fn check(ctx: &Context, (kind, abs, nan, res): (&ReductionKind, &Option<Attr>, &Option<Attr>, Ty)) -> Result<(), crate::VerifyMsg> {
        let f32_ = is_kind(ctx, res, FloatKind::F32);
        if !f32_ {
            if flag(ctx, abs) {
                return Err(String::from("abs attribute is supported only for f32 type").into());
            }
            if flag(ctx, nan) {
                return Err(String::from("nan attribute is supported only for f32 type").into());
            }
        }
        let k = kind.word();
        if matches!(kind, ReductionKind::fmin | ReductionKind::fmax) {
            if !f32_ {
                return Err(format!("'{k}' reduction kind unsupported with '{res}' type. Only supported type is 'f32'.", res = Printer::type_text(ctx, res)).into());
            }
        } else if !int_w(ctx, res, 32) {
            return Err(format!("'{k}' reduction kind unsupported with '{res}' type. Only supported type is 'i32'.", res = Printer::type_text(ctx, res)).into());
        }
        Ok(())
    }
}

/// `nvvm.tensormap.replace`（`TensormapReplaceOp::verify`）
pub struct TensormapReplace;

type TensormapArgs<'f> = (&'f TensormapField, Option<Ty>, &'f Option<Attr>, &'f Option<Attr>);

impl Constraint<TensormapArgs<'_>> for TensormapReplace {
    fn check(ctx: &Context, (field, new_value, ord, new_attr): TensormapArgs<'_>) -> Result<(), crate::VerifyMsg> {
        use TensormapField as F;
        let f = field.word();
        if ord.is_some() && !matches!(field, F::box_dim | F::global_dim | F::global_stride | F::element_stride) {
            return Err(format!("ordinal is not supported for {f} field").into());
        }
        let val_is = |w: u32| new_value.is_some_and(|v| int_w(ctx, v, w));
        let bad_val = |ty: &str| Err(format!("new_value must be specified and must be an {ty} for {f} field").into());
        let attr = |ok: fn(Attr, &Context) -> bool| {
            if new_attr.is_some_and(|a| ok(a, ctx)) { Ok(()) } else { Err(format!("new_value_attr must be specified and must be a valid {f} attribute for {f} field").into()) }
        };
        match field {
            F::global_address if !val_is(64) => bad_val("i64"),
            F::rank if !val_is(32) => bad_val("i32"),
            F::box_dim | F::global_dim | F::element_stride | F::global_stride if ord.is_none() => Err(format!("ordinal is required for {f} field").into()),
            F::global_stride if !val_is(64) => bad_val("i64"),
            F::box_dim | F::global_dim | F::element_stride if !val_is(32) => bad_val("i32"),
            F::elemtype => attr(|a, ctx| TensormapElemtype::of(a, ctx).is_some()),
            F::interleave_layout => attr(|a, ctx| TensormapInterleaveLayout::of(a, ctx).is_some()),
            F::swizzle_mode => attr(|a, ctx| TensormapSwizzleMode::of(a, ctx).is_some()),
            F::swizzle_atomicity => attr(|a, ctx| TensormapSwizzleAtomicity::of(a, ctx).is_some()),
            F::fill_mode => attr(|a, ctx| TensormapFillMode::of(a, ctx).is_some()),
            _ => Ok(()),
        }
    }
}

/// `nvvm.addf` / `subf`（`verifyAddSubFOp`）
pub struct AddSubF;

type AddSubArgs<'f> = (&'f Option<FPRoundingMode>, &'f Option<SaturationMode>, &'f Option<Attr>, Ty);

impl Constraint<AddSubArgs<'_>> for AddSubF {
    fn check(ctx: &Context, (rnd, sat_mode, ftz, res): AddSubArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let (rnd, sat_mode, ftz) = (rnd.unwrap_or_default(), sat_mode.unwrap_or_default(), flag(ctx, ftz));
        let b = base(ctx, res);
        if is_kind(ctx, b, FloatKind::F64) && (sat_mode != SaturationMode::none || ftz) {
            return Err(String::from("FTZ and saturation are not supported for additions/subtractions involving f64 type").into());
        }
        if is_kind(ctx, b, FloatKind::F16) && rnd != FPRoundingMode::rn && rnd != FPRoundingMode::none {
            return Err(String::from("only RN rounding mode is supported for f16 and vector<2xf16> additions/subtractions").into());
        }
        if is_kind(ctx, b, FloatKind::BF16) {
            if rnd != FPRoundingMode::rn && rnd != FPRoundingMode::none {
                return Err(String::from("only RN rounding mode is supported for bf16 and vector<2xbf16> additions/subtractions").into());
            }
            if sat_mode != SaturationMode::none || ftz {
                return Err(String::from("FTZ and saturation are not supported for bf16 and vector<2xbf16> additions/subtractions").into());
            }
        }
        if is_kind(ctx, b, FloatKind::F16) && ftz && sat_mode == SaturationMode::none {
            return Err(String::from("FTZ with no saturation is not supported for f16 and vector<2xf16> additions/subtractions").into());
        }
        Ok(())
    }
}

/// `nvvm.fma`（`FmaOp::verify`）
pub struct Fma;

type FmaArgs<'f> = (&'f FPRoundingMode, &'f Option<SaturationMode>, &'f Option<Attr>, &'f Option<Attr>, &'f Option<Attr>, Ty);

impl Constraint<FmaArgs<'_>> for Fma {
    fn check(ctx: &Context, (rnd, sat_mode, ftz, relu, oob, res): FmaArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let (rnd, sat_mode, ftz, relu, oob) = (*rnd, sat_mode.unwrap_or_default(), flag(ctx, ftz), flag(ctx, relu), flag(ctx, oob));
        let b = base(ctx, res);
        let half = is_kind(ctx, b, FloatKind::F16) || is_kind(ctx, b, FloatKind::BF16);
        if rnd == FPRoundingMode::none {
            return Err(String::from("rounding mode must be specified").into());
        }
        if relu && sat_mode == SaturationMode::sat {
            return Err(String::from("relu and saturation are not supported together").into());
        }
        if oob && (sat_mode == SaturationMode::sat || ftz) {
            return Err(String::from("oob is not supported with saturation or FTZ").into());
        }
        if !half && (relu || oob) {
            return Err(String::from("relu and oob are only supported for f16 and bf16").into());
        }
        if is_kind(ctx, b, FloatKind::F64) && (sat_mode != SaturationMode::none || ftz) {
            return Err(String::from("FTZ and saturation are not supported for f64 type").into());
        }
        if is_kind(ctx, b, FloatKind::F16) && rnd != FPRoundingMode::rn {
            return Err(String::from("only RN rounding mode is supported for f16 and vector<2xf16>").into());
        }
        if is_kind(ctx, b, FloatKind::BF16) {
            if rnd != FPRoundingMode::rn {
                return Err(String::from("only RN rounding mode is supported for bf16 and vector<2xbf16>").into());
            }
            if sat_mode != SaturationMode::none || ftz {
                return Err(String::from("FTZ and saturation are not supported for bf16 and vector<2xbf16>").into());
            }
        }
        Ok(())
    }
}

/// `nvvm.sqrt`（`SqrtOp::verify`）
pub struct Sqrt;

impl Constraint<(&FPRoundingMode, &Option<Attr>, Ty)> for Sqrt {
    fn check(ctx: &Context, (rnd, ftz, res): (&FPRoundingMode, &Option<Attr>, Ty)) -> Result<(), crate::VerifyMsg> {
        if *rnd == FPRoundingMode::none {
            return Err(String::from("rounding mode cannot be None").into());
        }
        if is_kind(ctx, res, FloatKind::F64) && flag(ctx, ftz) {
            return Err(String::from("FTZ is not supported for f64").into());
        }
        Ok(())
    }
}

/// `nvvm.divf`（`DivFOp::verify`）
pub struct DivF;

type DivArgs<'f> = (&'f Option<FPRoundingMode>, &'f Option<Attr>, &'f Option<Attr>, &'f Option<Attr>, Ty);

impl Constraint<DivArgs<'_>> for DivF {
    fn check(ctx: &Context, (rnd, ftz, approx, full, res): DivArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let (approx, full, f64_, ftz, rnd) = (flag(ctx, approx), flag(ctx, full), is_kind(ctx, res, FloatKind::F64), flag(ctx, ftz), rnd.unwrap_or_default());
        if approx && full {
            return Err(String::from("'approx' and 'full' are mutually exclusive").into());
        }
        if approx || full {
            if f64_ {
                return Err(String::from("'approx' and 'full' forms are f32-only").into());
            }
            if rnd != FPRoundingMode::none {
                return Err(String::from("'approx' and 'full' forms do not accept a rounding mode").into());
            }
            return Ok(());
        }
        if rnd == FPRoundingMode::none {
            return Err(String::from("rounding mode cannot be None for the rounded divide").into());
        }
        if f64_ && ftz {
            return Err(String::from("FTZ is not supported for f64").into());
        }
        Ok(())
    }
}

/// vector 的元素个数（标量为 1）
fn vec_len(ctx: &Context, t: Ty) -> i64 {
    match Shaped::of(t, ctx) {
        Some(s) => s.shape.map_or(1, |d| d.iter().map(Shaped::dim_len).product()),
        None => 1,
    }
}

/// tcgen05.ld / st 的形状允许的长度（上游 `isValidVectorLength`）
fn ldst_len_ok(shape: Tcgen05LdStShape, n: i64) -> bool {
    match shape {
        Tcgen05LdStShape::shape_16x128b => n >= 2,
        Tcgen05LdStShape::shape_16x256b => n >= 4,
        _ => true,
    }
}

/// `nvvm.tcgen05.ld`（`Tcgen05LdOp::verify`：报最后一条）
pub struct Tcgen05Ld;

impl Constraint<(&Tcgen05LdStShape, Option<Ty>, Ty)> for Tcgen05Ld {
    fn check(ctx: &Context, (shape, offset, res): (&Tcgen05LdStShape, Option<Ty>, Ty)) -> Result<(), crate::VerifyMsg> {
        let shape = *shape;
        let mut out = Ok(());
        if shape == Tcgen05LdStShape::shape_16x32bx2 && offset.is_none() {
            out = Err(VerifyMsg::plain(String::from("shape 16x32bx2 requires offset argument")));
        }
        if shape != Tcgen05LdStShape::shape_16x32bx2 && offset.is_some() {
            out = Err(VerifyMsg::plain(String::from("offset argument is only supported for shape 16x32bx2")));
        }
        let n = vec_len(ctx, res);
        if !ldst_len_ok(shape, n) {
            out = Err(VerifyMsg::plain(format!("invalid result type length {n} for shape {} in tcgen05.ld Op", shape.word())));
        }
        out
    }
}

/// `nvvm.tcgen05.st`（`Tcgen05StOp::verify`）
pub struct Tcgen05St;

impl Constraint<(&Tcgen05LdStShape, Ty, Option<Ty>)> for Tcgen05St {
    fn check(ctx: &Context, (shape, val, offset): (&Tcgen05LdStShape, Ty, Option<Ty>)) -> Result<(), crate::VerifyMsg> {
        let shape = *shape;
        let mut out = Ok(());
        if shape == Tcgen05LdStShape::shape_16x32bx2 && offset.is_none() {
            out = Err(VerifyMsg::plain(String::from("shape 16x32bx2 requires offset argument")));
        }
        let n = vec_len(ctx, val);
        if !ldst_len_ok(shape, n) {
            out = Err(VerifyMsg::plain(format!("invalid input length {n} for shape {} in tcgen05.st Op", shape.word())));
        }
        out
    }
}

/// `tcgen05.mma` / `mma.sp`（`verifyTcgen05MMAOp`）
pub struct Tcgen05Mma;

type Tcgen05MmaArgs<'f> = (&'f CTAGroupKind, &'f Option<Tcgen05MMACollectorOp>, &'f bool, Ty, Option<Ty>);

impl Constraint<Tcgen05MmaArgs<'_>> for Tcgen05Mma {
    fn check(ctx: &Context, (group, collector, a_shift, a, lane): Tcgen05MmaArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if let Some(l) = lane {
            let n = vec_len(ctx, l);
            if n != if *group == CTAGroupKind::cta_1 { 4 } else { 8 } {
                return Err(VerifyMsg::plain(format!("Disable Output Lane of length {n} is incompatible with CtaGroupAttr")));
            }
        }
        let a_tensor = crate::LLVM_AnyPointer::holds(ctx, a);
        if *a_shift && !a_tensor {
            return Err(VerifyMsg::plain(String::from("A-shift can be applied only when matrix A is in tensor memory")));
        }
        if *a_shift && matches!(collector, Some(Tcgen05MMACollectorOp::fill | Tcgen05MMACollectorOp::use_)) {
            return Err(VerifyMsg::plain(String::from("Cannot use collector buffer operation fill or use with ashift")));
        }
        Ok(())
    }
}

/// `tcgen05.mma.block_scale` / `mma.sp.block_scale`（`verifyTcgen05MMABlockScaleOp`）
pub struct Tcgen05MmaBlockScale;

impl Constraint<(&Tcgen05MMAKind, &Option<Tcgen05MMABlockScale>)> for Tcgen05MmaBlockScale {
    fn check(_: &Context, (kind, block): (&Tcgen05MMAKind, &Option<Tcgen05MMABlockScale>)) -> Result<(), crate::VerifyMsg> {
        use Tcgen05MMABlockScale::{block16, default};
        use Tcgen05MMAKind::mxf4nvf4;
        let block = block.unwrap_or_default();
        if block == default && *kind == mxf4nvf4 {
            return Err(VerifyMsg::plain(String::from("mxf4nvf4 requires block scale attribute")));
        }
        if block == block16 && *kind != mxf4nvf4 {
            return Err(VerifyMsg::plain(format!("{} kind does not support block16 attribute", kind.word())));
        }
        Ok(())
    }
}

/// `nvvm.tcgen05.ld.red`（`Tcgen05LdRedOp::verify`）
pub struct Tcgen05LdRed;

type LdRedArgs<'f> = (&'f ReductionKind, &'f bool, &'f bool, Ty, Ty);

impl Constraint<LdRedArgs<'_>> for Tcgen05LdRed {
    fn check(ctx: &Context, (op, abs, nan, data, red): LdRedArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if base(ctx, data) != red {
            return Err(VerifyMsg::plain(String::from("type of reduction value and element type of vector data should match")));
        }
        if !matches!(op, ReductionKind::min | ReductionKind::max) {
            return Err(VerifyMsg::plain(String::from("only min and max reduction kinds are supported")));
        }
        if matches!(ctx.ty_data(red), TypeData::Integer { .. }) && (*abs || *nan) {
            return Err(VerifyMsg::plain(String::from("abs or nan is only applicable for f32 type")));
        }
        Ok(())
    }
}

/// `nvvm.wgmma.mma_async`（`WgmmaMmaAsyncOp::verify`）
pub struct WgmmaMmaAsync;

type WgmmaArgs<'f> = (&'f MMAShape, &'f WGMMATypes, &'f WGMMATypes, &'f WGMMATypes, &'f WGMMAScaleIn, &'f WGMMAScaleIn, &'f MMALayout, &'f MMALayout, &'f Option<MMAIntOverflow>, Ty);

impl Constraint<WgmmaArgs<'_>> for WgmmaMmaAsync {
    fn check(ctx: &Context, (&MMAShape { m, n, k }, &ta, &tb, &td, &sa, &sb, &la, &lb, sat, results): WgmmaArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let Some(fields) = struct_fields(ctx, results) else { return Err(String::from("expected results to be struct").into()) };
        if let Some(t) = fields.iter().copied().find(|t| *t != fields[0]) {
            return Err(format!("all elements in struct must be same type but there is '{t}'", t = Printer::type_text(ctx, t)).into());
        }
        use WGMMATypes::*;
        if ![f32, f16, s32].contains(&td) {
            return Err(format!("does not support the given output type {}", td.word()).into());
        }
        if td == s32 && [sa, sb].contains(&WGMMAScaleIn::neg) {
            return Err(String::from("has s32 output, scaleA and scaleB cannot be neg").into());
        }
        let f_acc = td == f32 || td == f16;
        let ok = match ta {
            f16 => f_acc && tb == f16,
            tf32 => td == f32 && tb == tf32,
            u8 | s8 => td == s32 && (tb == u8 || tb == s8),
            b1 => td == s32 && tb == b1,
            bf16 => f_acc && tb == bf16,
            e4m3 | e5m2 => f_acc && (tb == e5m2 || tb == e4m3),
            _ => false,
        };
        if !ok {
            return Err(format!("{} += {} * {}, it is not supported.", td.word(), ta.word(), tb.word()).into());
        }
        if m != 64 {
            return Err(String::from("shape 'm' must be 64").into());
        }
        let want_k = match ta {
            tf32 => 8,
            f16 | bf16 => 16,
            s8 | u8 | e4m3 | e5m2 => 32,
            _ => 256,
        };
        if want_k != k {
            return Err(format!("shape 'k' must be {want_k} for input type {}", ta.word()).into());
        }
        let short = [u8, s8, b1].contains(&ta);
        let n_ok = if short { (8..=32).contains(&n) && n % 8 == 0 || (48..=256).contains(&n) && n % 16 == 0 } else { (8..=256).contains(&n) && n % 8 == 0 };
        if !n_ok {
            return Err(format!("has input type {} n is set to {n}, it is not supported.", ta.word()).into());
        }
        if ta != f16 && ta != bf16 && (la == MMALayout::col || lb == MMALayout::row) {
            return Err(format!(
                "given layouts layout_a = {} and layout_b = {} for input types {} and {} requires transpose. However, this is only supported for: f16 and bf16",
                la.word(),
                lb.word(),
                ta.word(),
                tb.word()
            ).into());
        }
        let expected = if td == f16 { n / 4 } else { n / 2 };
        if fields.len() as i64 != expected {
            return Err(format!("results {expected}, however output struct has {} elements", fields.len()).into());
        }
        if td != s32 && *sat == Some(MMAIntOverflow::satfinite) {
            return Err(format!(" `satfinite` can be only used with s32 accumulator, however the current accumulator is {}", td.word()).into());
        }
        Ok(())
    }
}

/// `nvvm.mapa`：(a, res) 的地址空间是 (shared, shared_cluster) 或 (generic, generic)（ODS `InputAddressIsCombinationOf`）
pub struct Mapa;

impl Constraint<(Ty, Ty)> for Mapa {
    fn check(ctx: &Context, (a, res): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let (sa, sr) = (space(ctx, a), space(ctx, res));
        if !matches!((sa, sr), (Some(3), Some(7)) | (Some(0), Some(0))) {
            return Err(String::from("failed to verify that Valid address-space check(or mapping) for mapa Op").into());
        }
        Ok(())
    }
}

/// 按文字建类型（`vector<2xf16>`、`!llvm.struct<(f32, f32)>`）
fn ty(ctx: &Context, s: &str) -> Ty {
    crate::Cursor::fixed_type(ctx, s)
}

/// n 个 `elem` 的字面 struct
fn struct_of(ctx: &Context, n: usize, elem: Ty) -> Ty {
    LlvmStruct { fields: Some(alloc::vec![elem; n]), ..Default::default() }.ty(ctx)
}

fn is_int4(t: MMATypes) -> bool {
    matches!(t, MMATypes::s4 | MMATypes::u4)
}

fn is_int8(t: MMATypes) -> bool {
    matches!(t, MMATypes::s8 | MMATypes::u8)
}

fn is_int_ptx(t: MMATypes) -> bool {
    is_int4(t) || is_int8(t) || matches!(t, MMATypes::b1 | MMATypes::s32)
}

/// 乘数的 PTX 类型：写了属性取属性，否则同上游读入时由第一个操作数推断
fn ptx_type(ctx: &Context, attr: &Option<MMATypes>, operands: &[Ty]) -> Option<MMATypes> {
    attr.or_else(|| MmaOp::infer_mma_type(ctx, *operands.first()?, true))
}

/// 允许的一组操作数类型：n 个某类型
type Frag = (usize, Ty);

/// `MmaOp::verify` / `MmaSpOp::verify` 共同的形状与类型检查；`sparse` 时按 mma.sp 的表
fn mma_common(
    ctx: &Context,
    sparse: bool,
    shape: &MMAShape,
    a_type: Option<MMATypes>,
    operands: [&[Ty]; 3],
    res: Ty,
) -> Result<(), crate::VerifyMsg> {
    let (i32_, f16x2, f32_, f64_) = (|| Ty::I32, || ty(ctx, "vector<2xf16>"), || Ty::F32, || Ty::F64);
    let f16x2x2 = || struct_of(ctx, 2, f16x2());
    let f16x2x4 = || struct_of(ctx, 4, f16x2());
    let f32x4 = || struct_of(ctx, 4, Ty::F32);
    let shape3 = [shape.m, shape.n, shape.k];
    use MMATypes as T;
    let is = |f: fn(MMATypes) -> bool| a_type.is_some_and(f);
    let (mut allowed, mut ea, mut eb, mut ec, mut er): (Vec<[i64; 3]>, Vec<Frag>, Vec<Frag>, Vec<Frag>, Vec<Ty>) = Default::default();
    if shape3[0] == 16 {
        let (k_factor, mut frag_ty): (i64, Option<Ty>) = match a_type {
            Some(T::tf32) => {
                er.push(f32x4());
                if sparse {
                    allowed.extend([[16, 8, 8], [16, 8, 16]]);
                }
                (4, Some(i32_()))
            }
            Some(T::bf16) => {
                er.push(f32x4());
                if sparse {
                    allowed.extend([[16, 8, 16], [16, 8, 32]]);
                }
                (8, Some(i32_()))
            }
            Some(T::f16) => {
                er.extend([f16x2x2(), f32x4()]);
                if sparse {
                    allowed.extend([[16, 8, 16], [16, 8, 32]]);
                }
                (8, Some(f16x2()))
            }
            Some(t) if matches!(t, T::e4m3 | T::e5m2) || (sparse && matches!(t, T::e3m2 | T::e2m3 | T::e2m1)) => {
                er.extend([f16x2x2(), f32x4()]);
                if sparse {
                    allowed.push([16, 8, 64]);
                }
                (16, Some(i32_()))
            }
            Some(t) if is_int4(t) => {
                if sparse {
                    allowed.extend([[16, 8, 64], [16, 8, 128]]);
                }
                (32, None)
            }
            Some(T::b1) if !sparse => (128, None),
            Some(t) if is_int8(t) => {
                if sparse {
                    allowed.extend([[16, 8, 32], [16, 8, 64]]);
                }
                (16, None)
            }
            t => return Err(VerifyMsg::plain(format!("invalid shape or multiplicand type: {}", t.map_or("", MMATypes::word)))),
        };
        if is(is_int_ptx) {
            er.push(struct_of(ctx, 4, Ty::I32));
            ec.push((4, i32_()));
            frag_ty = Some(i32_());
        } else {
            ec.extend([(2, f16x2()), (4, f32_())]);
        }
        let frag_ty = frag_ty.unwrap_or_else(i32_);
        let unit_a = (shape3[0] / 8) * (shape3[2] / k_factor) / if sparse { 2 } else { 1 };
        let unit_b = (shape3[1] / 8) * (shape3[2] / k_factor);
        ea.push((unit_a.max(0) as usize, frag_ty));
        eb.push((unit_b.max(0) as usize, frag_ty));
        if !sparse {
            allowed.extend([[16, 8, k_factor], [16, 8, k_factor * 2]]);
        }
        let result_ptx = MmaOp::infer_mma_type(ctx, res, true);
        let accum_ptx = operands[2].first().and_then(|v| MmaOp::infer_mma_type(ctx, *v, true));
        if result_ptx != accum_ptx {
            return Err(String::from("ctype does not match dtype").into());
        }
    }
    if shape3[0] == 8 {
        if a_type == Some(T::f16) {
            ea.push((2, f16x2()));
            eb.push((2, f16x2()));
            er.extend([f16x2x4(), struct_of(ctx, 8, Ty::F32)]);
            ec.extend([(4, f16x2()), (8, f32_())]);
            allowed.push([8, 8, 4]);
        }
        if a_type == Some(T::f64) {
            ea.push((1, f64_()));
            eb.push((1, f64_()));
            ec.push((2, f64_()));
            er.push(struct_of(ctx, 2, Ty::F64));
            allowed.push([8, 8, 4]);
        }
        if is(is_int_ptx) {
            ea.push((1, i32_()));
            eb.push((1, i32_()));
            ec.push((2, i32_()));
            er.push(struct_of(ctx, 2, Ty::I32));
            if is(is_int4) {
                allowed.push([8, 8, 32]);
            }
            if is(is_int8) {
                allowed.push([8, 8, 16]);
            }
            if a_type == Some(T::b1) && !sparse {
                allowed.push([8, 8, 128]);
            }
        }
    }
    if ea.is_empty() || eb.is_empty() || ec.is_empty() || !allowed.contains(&shape3) {
        return Err(format!("unimplemented variant for MMA shape <{}, {}, {}>", shape3[0], shape3[1], shape3[2]).into());
    }
    for ((name, want), vals) in ["A", "B", "C"].iter().zip([&ea, &eb, &ec]).zip(operands) {
        let got: Vec<Ty> = vals.iter().map(|v| *v).collect();
        if !want.iter().any(|&(n, t)| got.len() == n && got.iter().all(|g| *g == t)) {
            let exp: String = want.iter().map(|&(n, t)| format!("{n}x{t} ", t = Printer::type_text(ctx, t))).collect();
            let got: Vec<String> = got.iter().map(|&t| Printer::type_text(ctx, t)).collect();
            return Err(format!("Could not match types for the {name} operands; expected one of {exp}but got {}", got.join(", ")).into());
        }
    }
    if !er.contains(&res) {
        let exp: Vec<String> = er.iter().map(|&t| Printer::type_text(ctx, t)).collect();
        return Err(format!("Could not match allowed types for the result; expected one of {} but got {res}", exp.join(", "), res = Printer::type_text(ctx, res)).into());
    }
    Ok(())
}

/// `nvvm.mma.sync`（`MmaOp::verify`）
pub struct NvvmMmaSync;

type MmaArgs<'f> = (&'f MMAShape, &'f Option<MMAB1Op>, &'f Option<MMAIntOverflow>, &'f MMALayout, &'f MMALayout, &'f Option<MMATypes>, &'f Option<MMATypes>, &'f [Ty], &'f [Ty], &'f [Ty], Ty);

impl Constraint<MmaArgs<'_>> for NvvmMmaSync {
    fn check(ctx: &Context, (shape, b1, ovf, la, lb, ta, tb, a, b, c, res): MmaArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let a_type = ptx_type(ctx, ta, a);
        mma_common(ctx, false, shape, a_type, [a, b, c], res)?;
        if a_type == Some(MMATypes::b1) && b1.is_none() {
            return Err(String::from("op requires b1Op attribute").into());
        }
        if a_type.is_some_and(|t| is_int4(t) || is_int8(t)) && ovf.is_none() {
            return Err(String::from("op requires intOverflowBehavior attribute").into());
        }
        let MMAShape { m, n, k } = *shape;
        let m8n8k4_f16 = m == 8 && n == 8 && k == 4 && a_type == Some(MMATypes::f16);
        if !m8n8k4_f16 && (*la != MMALayout::row || *lb != MMALayout::col) {
            let word = |t: Option<MMATypes>| t.map_or("", MMATypes::word);
            return Err(format!(
                "requires layoutA = #nvvm.mma_layout<row> and layoutB = #nvvm.mma_layout<col> for shape <{m}, {n}, {k}> with element types {} and {}. Only m8n8k4 with f16 supports other layouts.",
                word(a_type),
                word(ptx_type(ctx, tb, b))
            ).into());
        }
        Ok(())
    }
}

/// `nvvm.mma.sp.sync`（`MmaSpOp::verify`）
pub struct MmaSpSync;

type MmaSpArgs<'f> = (&'f MMAShape, &'f Option<MMAIntOverflow>, &'f Option<MMATypes>, &'f [Ty], &'f [Ty], &'f [Ty], Ty, Ty, Ty);

impl Constraint<MmaSpArgs<'_>> for MmaSpSync {
    fn check(ctx: &Context, (shape, ovf, ta, a, b, c, meta, sel, res): MmaSpArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let a_type = ptx_type(ctx, ta, a);
        mma_common(ctx, true, shape, a_type, [a, b, c], res)?;
        if a_type.is_some_and(|t| is_int4(t) || is_int8(t)) && ovf.is_none() {
            return Err(String::from("op requires intOverflowBehavior attribute").into());
        }
        if !int_w(ctx, meta, 32) {
            return Err(String::from("sparse metadata must be i32 type").into());
        }
        if !int_w(ctx, sel, 32) {
            return Err(String::from("sparsity selector must be i32 type").into());
        }
        Ok(())
    }
}

/// `nvvm.mma.block_scale`（`MmaBlockScaleOp::verify`：报最后一条）
pub struct MmaBlockScale;

type BlockScaleArgs<'f> = (&'f MMAShape, &'f Option<MMATypes>, &'f Option<MMATypes>, &'f ScaleVecSize, &'f BlockScaleFormat, &'f MMABlockScaleKind);

/// mxf4 / mxf4nvf4 两种 kind 在 `geom`（`m16n8k64` / `m16n8k128`）上的检查（报最后一条）
fn block_scale_fp4(geom: &str, ta: Option<MMATypes>, tb: Option<MMATypes>, kind: MMABlockScaleKind, vec: ScaleVecSize, fmt: BlockScaleFormat) -> Result<(), crate::VerifyMsg> {
    use BlockScaleFormat::ue8m0;
    let mut out = Ok(());
    if ta != Some(MMATypes::e2m1) || tb != Some(MMATypes::e2m1) {
        out = Err(format!("unsupported MMATypes attribute for mma.{geom}.(mxf4nvf4|mxf4)").into());
    }
    match kind {
        MMABlockScaleKind::mxf4 => {
            if vec != ScaleVecSize::x2 {
                out = Err(format!("unsupported ScaleVecSize attribute for mma.{geom}.mxf4").into());
            }
            if fmt != ue8m0 {
                out = Err(format!("unsupported BlockScaleFormat attribute for mma.{geom}.mxf4").into());
            }
        }
        MMABlockScaleKind::mxf4nvf4 => {
            if !((vec == ScaleVecSize::x2 && fmt == ue8m0) || vec == ScaleVecSize::x4) {
                out = Err(format!("unsupported ScaleVecSize and BlockScaleFormat attributes for mma.{geom}.mxf4nvf4").into());
            }
        }
        MMABlockScaleKind::mxf8f6f4 => out = Err(format!("unsupported Kind attribute for mma.{geom}").into()),
    }
    out
}

fn block_scale_f8f6f4(geom: &str, kind: MMABlockScaleKind, vec: ScaleVecSize, fmt: BlockScaleFormat) -> Result<(), crate::VerifyMsg> {
    if !(kind == MMABlockScaleKind::mxf8f6f4 && vec == ScaleVecSize::x1 && fmt == BlockScaleFormat::ue8m0) {
        return Err(format!("unsupported Kind, ScaleVecSize and BlockScaleFormat attributes for mma.{geom}").into());
    }
    Ok(())
}

impl Constraint<BlockScaleArgs<'_>> for MmaBlockScale {
    fn check(_: &Context, (shape, ta, tb, vec, fmt, kind): BlockScaleArgs<'_>) -> Result<(), crate::VerifyMsg> {
        match (shape.m, shape.n, shape.k) {
            (16, 8, 64) => block_scale_fp4("m16n8k64", *ta, *tb, *kind, *vec, *fmt),
            (16, 8, 32) => block_scale_f8f6f4("m16n8k32", *kind, *vec, *fmt),
            _ => Err(String::from("unsupported Geom for mma with block scaling").into()),
        }
    }
}

/// `nvvm.mma.sp.block_scale`（`MmaSpBlockScaleOp::verify`）
pub struct MmaSpBlockScale;

type SpBlockScaleArgs<'f> = (&'f MMAShape, &'f Option<MMATypes>, &'f Option<MMATypes>, &'f ScaleVecSize, &'f BlockScaleFormat, &'f MMABlockScaleKind, &'f bool);

impl Constraint<SpBlockScaleArgs<'_>> for MmaSpBlockScale {
    fn check(_: &Context, (shape, ta, tb, vec, fmt, kind, ordered): SpBlockScaleArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if !*ordered {
            return Err(String::from("'orderedMetadata' attribute is mandatory").into());
        }
        match (shape.m, shape.n, shape.k) {
            (16, 8, 128) => block_scale_fp4("m16n8k128", *ta, *tb, *kind, *vec, *fmt),
            (16, 8, 64) => block_scale_f8f6f4("m16n8k64", *kind, *vec, *fmt),
            _ => Err(String::from("unsupported Geom for sparse mma with block scaling").into()),
        }
    }
}

/// 上游 `inferMMATypeFromMNK`：片段的元素类型与个数
fn mma_frag_type(ctx: &Context, eltype: MMATypes, frag: MMAFrag, m: i64, n: i64) -> Option<(Ty, usize)> {
    use MMATypes as T;
    let ab = frag != MMAFrag::c;
    let (elem, count) = match eltype {
        T::f16 => (ty(ctx, "vector<2xf16>"), if ab { 8 } else { 4 }),
        T::f32 => (Ty::F32, 8),
        T::f64 => (Ty::F64, if ab { 1 } else { 2 }),
        T::tf32 => (Ty::I32, 4),
        T::s8 | T::u8 => {
            let par = match frag {
                MMAFrag::a => m,
                MMAFrag::b => n,
                MMAFrag::c => 0,
            };
            (Ty::I32, match par {
                16 => 2,
                8 => 1,
                32 => 4,
                _ => 0,
            })
        }
        T::s32 => (Ty::I32, 8),
        _ => return None,
    };
    (count != 0).then_some((elem, count))
}

fn attr_i64(ctx: &Context, a: &Attr) -> i64 {
    int(ctx, a).unwrap_or(0)
}

/// `nvvm.wmma.load`（`WMMALoadOp::verify`）
pub struct WmmaLoad;

type WmmaLoadArgs<'f> = (Ty, &'f Attr, &'f Attr, &'f Attr, &'f MMATypes, &'f MMAFrag, Ty);

impl Constraint<WmmaLoadArgs<'_>> for WmmaLoad {
    fn check(ctx: &Context, (ptr, m, n, k, eltype, frag, res): WmmaLoadArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if !matches!(space(ctx, ptr), Some(0 | 1 | 3)) {
            return Err(String::from("expected source pointer in memory space 0, 1, 3").into());
        }
        let (m, n, k) = (attr_i64(ctx, m), attr_i64(ctx, n), attr_i64(ctx, k));
        if !crate::dialects::nvvm::WMMA_LOAD.contains(&(m, n, k, *frag, *eltype)) {
            return Err(String::from("invalid attribute combination").into());
        }
        let Some((elem, count)) = mma_frag_type(ctx, *eltype, *frag, m, n) else { return Err(String::from("invalid attribute combination").into()) };
        if is_kind(ctx, elem, FloatKind::F64) && count == 1 {
            if !is_kind(ctx, res, FloatKind::F64) {
                return Err(String::from("expected destination type to be f64").into());
            }
            return Ok(());
        }
        if res != struct_of(ctx, count, elem) {
            return Err(format!("expected destination type is a structure of {count} elements of type '{elem}'", elem = Printer::type_text(ctx, elem)).into());
        }
        Ok(())
    }
}

/// `nvvm.wmma.store`（`WMMAStoreOp::verify`）
pub struct WmmaStore;

type WmmaStoreArgs<'f> = (Ty, &'f Attr, &'f Attr, &'f Attr, &'f MMATypes, &'f [Ty]);

impl Constraint<WmmaStoreArgs<'_>> for WmmaStore {
    fn check(ctx: &Context, (ptr, m, n, k, eltype, args): WmmaStoreArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if !matches!(space(ctx, ptr), Some(0 | 1 | 3)) {
            return Err(String::from("expected operands to be a source pointer in memory space 0, 1, 3").into());
        }
        let (m, n, k) = (attr_i64(ctx, m), attr_i64(ctx, n), attr_i64(ctx, k));
        if !crate::dialects::nvvm::WMMA_STORE.contains(&(m, n, k, *eltype)) {
            return Err(String::from("invalid attribute combination").into());
        }
        let Some((elem, count)) = mma_frag_type(ctx, *eltype, MMAFrag::c, m, n) else { return Err(String::from("invalid attribute combination").into()) };
        if args.len() != count {
            return Err(format!("expected {count} data operands").into());
        }
        if args.iter().any(|v| *v != elem) {
            return Err(format!("expected data operands of type '{elem}'", elem = Printer::type_text(ctx, elem)).into());
        }
        Ok(())
    }
}

/// `nvvm.wmma.mma`（`WMMAMmaOp::verify`）
pub struct WmmaMma;

type WmmaMmaArgs<'f> = (&'f Attr, &'f Attr, &'f Attr, &'f MMATypes, &'f MMATypes, &'f [Ty], Ty);

impl Constraint<WmmaMmaArgs<'_>> for WmmaMma {
    fn check(ctx: &Context, (m, n, k, ea, eb, args, res): WmmaMmaArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let (m, n, k) = (attr_i64(ctx, m), attr_i64(ctx, n), attr_i64(ctx, k));
        if !crate::dialects::nvvm::WMMA_MMA.contains(&(m, n, k, *ea, *eb)) {
            return Err(String::from("invalid attribute combination").into());
        }
        let frags = [mma_frag_type(ctx, *ea, MMAFrag::a, m, n), mma_frag_type(ctx, *ea, MMAFrag::b, m, n), mma_frag_type(ctx, *eb, MMAFrag::c, m, n)];
        let [Some(fa), Some(fb), Some(fc)] = frags else { return Err(String::from("invalid attribute combination").into()) };
        let want: Vec<Ty> = [&fa, &fb, &fc].iter().flat_map(|(t, n)| core::iter::repeat_n(*t, *n)).collect();
        if args.len() != want.len() {
            return Err(format!("expected {} arguments", want.len()).into());
        }
        if let Some(i) = args.iter().zip(&want).position(|(v, t)| *v != *t) {
            return Err(format!("expected argument {i} to be of type '{}'", Printer::type_text(ctx, want[i])).into());
        }
        if res != struct_of(ctx, fc.1, fc.0) {
            return Err(format!("expected destination type is a structure of {} elements of type '{}'", fc.1, Printer::type_text(ctx, fc.0)).into());
        }
        Ok(())
    }
}

/// `LLVMStructType`：字面或具名的 `!llvm.struct`
#[allow(non_camel_case_types)]
pub struct LLVMStructType;

impl TypeConstraint for LLVMStructType {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        LlvmStruct::of(ty, ctx).is_some()
    }

    fn summary() -> String {
        String::from("LLVM struct type")
    }
}

/// 一维 vector，元素满足 `elem`，元素个数在 `lens` 里
fn vec_of(ctx: &Context, ty: Ty, elem: impl Fn(Ty) -> bool, lens: &[i64]) -> bool {
    Shaped::of(ty, ctx).is_some_and(|s| s.kind == mlircontext::ShapedKind::Vector && s.shape.is_some_and(|d| !d.is_empty()) && elem(s.elem)) && lens.contains(&vec_len(ctx, ty))
}

/// tcgen05.ld 的结果 / st 的值：`VectorOfLengthAndType<[1, 2, 4, .., 128], [I32]>`
#[allow(non_camel_case_types)]
pub struct Tcgen05LdStVector;

impl TypeConstraint for Tcgen05LdStVector {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        vec_of(ctx, ty, |e| int_w(ctx, e, 32), &[1, 2, 4, 8, 16, 32, 64, 128])
    }

    fn summary() -> String {
        String::from("vector of 32-bit signless integer values of length 1/2/4/8/16/32/64/128")
    }
}

/// tcgen05.ld.red 的数据：`VectorOfLengthAndType<[2, 4, .., 128], [I32, F32]>`
#[allow(non_camel_case_types)]
pub struct Tcgen05LdRedVector;

impl TypeConstraint for Tcgen05LdRedVector {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        vec_of(ctx, ty, |e| int_w(ctx, e, 32) || is_kind(ctx, e, FloatKind::F32), &[2, 4, 8, 16, 32, 64, 128])
    }

    fn summary() -> String {
        String::from("vector of 32-bit signless integer or 32-bit float values of length 2/4/8/16/32/64/128")
    }
}
