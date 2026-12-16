//! nvvm 方言自己的结构约束（`NVVMDialect.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4 / 12.17.3）。
//! 报错同上游（`Dialect/LLVMIR/invalid.mlir`、`Target/LLVMIR/nvvmir-invalid.mlir`、`Target/LLVMIR/nvvm/*invalid*.mlir`）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, FloatKind, OpId, Type, ValueId};

use crate::{Constraint, LLVM_PointerInAddressSpace, SsaCfg, TypeConstraint, VerifyMsg};

/// 枚举属性的取值名（小写；`#nvvm.tma_store_mode<im2col>`、`#nvvm<load_cache_modifier cg>` 都取最后一个词），没写时取 `default`
fn case(a: &Option<Attribute<'static>>, default: &str) -> String {
    let Some(a) = a else { return String::from(default) };
    case_of(a)
}

fn case_of(a: &Attribute<'_>) -> String {
    let s = a.to_string();
    let s = s.trim_end_matches(['>', ' ']);
    let start = s.rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(0, |i| i + 1);
    s[start..].to_ascii_lowercase()
}

/// 布尔属性（没写为 false）
fn flag(a: &Option<Attribute<'static>>) -> bool {
    matches!(a, Some(Attribute::Bool(true) | Attribute::Unit))
}

fn int(a: &Attribute<'_>) -> Option<i64> {
    i64::try_from(a.int_value()?).ok()
}

/// 指针在 `!llvm.ptr<N>` 地址空间（上游 `isPtrInAddrSpace`）
fn in_space<const N: u32>(ssa: &SsaCfg<'_>, v: ValueId) -> bool {
    LLVM_PointerInAddressSpace::<N>::holds(ssa.value(v).ty())
}

fn is_kind(t: &Type<'_>, k: FloatKind) -> bool {
    *t == Type::Float(k)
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

impl Constraint<(&Vec<ValueId>, &Option<ValueId>, &Option<Attribute<'static>>, &Option<ValueId>)> for TensorStore {
    fn check(
        _: &Context,
        _: &SsaCfg<'_>,
        _: OpId,
        (coords, hint, mode, pred): (&Vec<ValueId>, &Option<ValueId>, &Option<Attribute<'static>>, &Option<ValueId>),
    ) -> Result<(), crate::VerifyMsg> {
        let mode = case(mode, "tile");
        if pred.is_some() {
            if mode != "tile" {
                return Err(VerifyMsg::plain(String::from("Inline-ptx lowering supported only for Tile mode.")));
            }
            if hint.is_some() {
                return Err(VerifyMsg::plain(String::from("Inline-ptx lowering unsupported with L2 cache-hint.")));
            }
        }
        match mode.as_str() {
            "tile" => tensor_common(coords.len(), false, 0),
            "im2col" => tensor_common(coords.len(), true, 0),
            _ if coords.len() != 5 => Err(VerifyMsg::plain(String::from("Scatter4 mode expects 5 coordinates"))),
            _ => Ok(()),
        }
    }
}

/// `cp.async.shared.global`（`CpAsyncOp::verify`）
pub struct CpAsync;

impl Constraint<(&Attribute<'static>, &Attribute<'static>)> for CpAsync {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (size, modifier): (&Attribute<'static>, &Attribute<'static>)) -> Result<(), crate::VerifyMsg> {
        let m = case_of(modifier);
        let size = int(size).unwrap_or(0);
        if m != "cg" && m != "ca" {
            return Err(VerifyMsg::plain(String::from("Only CG and CA cache modifiers are supported.")));
        }
        if ![4, 8, 16].contains(&size) {
            return Err(VerifyMsg::plain(String::from("expected byte size to be either 4, 8 or 16.")));
        }
        if m == "cg" && size != 16 {
            return Err(VerifyMsg::plain(String::from("CG cache modifier is only support for 16 bytes copy.")));
        }
        Ok(())
    }
}

/// 上游 `verifyTMALoadParams`
fn tma_load(dims: usize, offsets: usize, mode: &str) -> Result<(), crate::VerifyMsg> {
    if !(1..=5).contains(&dims) {
        return Err(VerifyMsg::plain(String::from("expects coordinates between 1 to 5 dimension")));
    }
    let check = |im2col: bool, want: usize| -> Result<(), crate::VerifyMsg> {
        if im2col && dims < 3 {
            return Err(VerifyMsg::plain(format!("to use {mode} mode, the tensor has to be at least 3-dimensional")));
        }
        if offsets != want {
            return Err(VerifyMsg::plain(format!(" im2col offsets expected {want} (provided {offsets})")));
        }
        Ok(())
    };
    match mode {
        "tile" => check(false, 0),
        "im2col" => check(true, dims - 2),
        "im2col_w" | "im2col_w_128" => check(true, 2),
        _ if dims == 5 => check(false, 0),
        _ => Err(VerifyMsg::plain(String::from("Gather4 mode expects 5 coordinates"))),
    }
}

/// `cp.async.bulk.tensor.prefetch`（`CpAsyncBulkTensorPrefetchOp::verify`）
pub struct TensorPrefetch;

impl Constraint<(&Vec<ValueId>, &Vec<ValueId>, &Option<Attribute<'static>>)> for TensorPrefetch {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (coords, offsets, mode): (&Vec<ValueId>, &Vec<ValueId>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        tma_load(coords.len(), offsets.len(), &case(mode, "tile"))
    }
}

/// `cp.async.bulk.tensor.shared.cluster.global`（`CpAsyncBulkTensorGlobalToSharedClusterOp::verify`）
pub struct TensorLoad;

type TensorLoadArgs<'f> = (
    &'f ValueId,
    &'f Vec<ValueId>,
    &'f Vec<ValueId>,
    &'f Option<ValueId>,
    &'f Option<Attribute<'static>>,
    &'f Option<Attribute<'static>>,
    &'f Option<Attribute<'static>>,
    &'f Option<ValueId>,
);

impl Constraint<TensorLoadArgs<'_>> for TensorLoad {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (dst, coords, offsets, multicast, mode, cta_only, group, pred): TensorLoadArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let mode = case(mode, "tile");
        let cta_only = flag(cta_only);
        if pred.is_some() {
            if cta_only {
                return Err(VerifyMsg::plain(String::from("Predicate is supported only for shared::cluster mode.")));
            }
            if mode != "tile" && mode != "im2col" {
                return Err(VerifyMsg::plain(String::from("Predicate is supported only for Tile and Im2col modes.")));
            }
        } else {
            let ok = if cta_only { in_space::<3>(ssa, *dst) } else { in_space::<7>(ssa, *dst) };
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
        tma_load(coords.len(), offsets.len(), &mode)
    }
}

/// `cp.async.bulk.tensor.reduce`（`CpAsyncBulkTensorReduceOp::verify`）
pub struct TensorReduce;

impl Constraint<(&Option<Attribute<'static>>, &Vec<ValueId>)> for TensorReduce {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (mode, coords): (&Option<Attribute<'static>>, &Vec<ValueId>)) -> Result<(), crate::VerifyMsg> {
        match case(mode, "tile").as_str() {
            "tile" => tensor_common(coords.len(), false, 0),
            "im2col" => tensor_common(coords.len(), true, 0),
            _ => Err(VerifyMsg::plain(String::from("Scatter mode unsupported for CpAsyncBulkTensorReduceOp"))),
        }
    }
}

/// `cp.async.bulk.shared.cluster.global`（`CpAsyncBulkGlobalToSharedClusterOp::verify`）
pub struct BulkLoad;

impl Constraint<(&ValueId, &Option<ValueId>)> for BulkLoad {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (dst, multicast): (&ValueId, &Option<ValueId>)) -> Result<(), crate::VerifyMsg> {
        if in_space::<3>(ssa, *dst) && multicast.is_some() {
            return Err(VerifyMsg::plain(String::from("Multicast is not supported with shared::cta mode.")));
        }
        Ok(())
    }
}

/// 上游 `verifyMBarrierArriveLikeOp`
fn arrive_like(ssa: &SsaCfg<'_>, addr: ValueId, scope: &Option<Attribute<'static>>, has_ret: bool) -> Result<(), crate::VerifyMsg> {
    let scope = case(scope, "cta");
    if scope != "cta" && scope != "cluster" {
        return Err(VerifyMsg::plain(String::from("mbarrier scope must be either CTA or Cluster")));
    }
    if in_space::<7>(ssa, addr) && has_ret {
        return Err(VerifyMsg::plain(String::from("mbarrier in shared_cluster space cannot return any value")));
    }
    Ok(())
}

/// `mbarrier.arrive` / `arrive_drop` / `arrive_drop.expect_tx`（带可选结果）
pub struct MBarrierArrive;

impl Constraint<(&ValueId, &Option<Attribute<'static>>, &Option<Type<'static>>)> for MBarrierArrive {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (addr, scope, res): (&ValueId, &Option<Attribute<'static>>, &Option<Type<'static>>)) -> Result<(), crate::VerifyMsg> {
        arrive_like(ssa, *addr, scope, res.is_some())
    }
}

/// `mbarrier.expect_tx` / `complete_tx` / `test.wait` / `try_wait`（结果不算）
pub struct MBarrierScope;

impl Constraint<(&ValueId, &Option<Attribute<'static>>)> for MBarrierScope {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (addr, scope): (&ValueId, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        arrive_like(ssa, *addr, scope, false)
    }
}

/// `mbarrier.arrive.expect_tx`（`MBarrierArriveExpectTxOp::verify`）
pub struct MBarrierArriveExpectTx;

type ExpectTxArgs<'f> = (&'f ValueId, &'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Option<ValueId>, &'f Option<Type<'static>>);

impl Constraint<ExpectTxArgs<'_>> for MBarrierArriveExpectTx {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (addr, scope, relaxed, pred, res): ExpectTxArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if pred.is_some() {
            if case(scope, "cta") != "cta" {
                return Err(VerifyMsg::plain(String::from("mbarrier scope must be CTA when using predicate")));
            }
            if in_space::<7>(ssa, *addr) {
                return Err(VerifyMsg::plain(String::from("mbarrier in shared_cluster space is not supported when using predicate")));
            }
            if res.is_some() {
                return Err(VerifyMsg::plain(String::from("return-value is not supported when using predicate")));
            }
            if flag(relaxed) {
                return Err(VerifyMsg::plain(String::from("mbarrier with relaxed semantics is not supported when using predicate")));
            }
        }
        arrive_like(ssa, *addr, scope, res.is_some())
    }
}

/// `convert.float.to.tf32`（`ConvertFloatToTF32Op::verify`）
pub struct ConvertToTf32;

impl Constraint<(&Option<Attribute<'static>>, &Option<Attribute<'static>>)> for ConvertToTf32 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (rnd, relu): (&Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        match case(rnd, "none").as_str() {
            "rna" if flag(relu) => Err(VerifyMsg::plain(String::from("Relu not supported with rna rounding mode."))),
            "rna" | "rn" | "rz" => Ok(()),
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

fn dst_in(which: u8, dst: &Type<'_>) -> Result<(), crate::VerifyMsg> {
    let (ok, msg) = dst_rule(which);
    if !ok.iter().any(|k| is_kind(dst, *k)) {
        return Err(String::from(msg).into());
    }
    Ok(())
}

/// `ConvertF32x2ToF6x2Op::verify`
pub struct ConvertF32x2ToF6x2;

impl Constraint<(&Type<'static>,)> for ConvertF32x2ToF6x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dst,): (&Type<'static>,)) -> Result<(), crate::VerifyMsg> {
        dst_in(0, dst)
    }
}

/// `ConvertF16x2ToF8x2Op::verify`
pub struct ConvertF16x2ToF8x2;

impl Constraint<(&Type<'static>,)> for ConvertF16x2ToF8x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dst,): (&Type<'static>,)) -> Result<(), crate::VerifyMsg> {
        dst_in(1, dst)
    }
}

/// `ConvertF32x2ToF4x2Op::verify`
pub struct ConvertF32x2ToF4x2;

impl Constraint<(&Type<'static>,)> for ConvertF32x2ToF4x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dst,): (&Type<'static>,)) -> Result<(), crate::VerifyMsg> {
        dst_in(2, dst)
    }
}

/// `ConvertF32x4ToF8x4Op::verify`
pub struct ConvertF32x4ToF8x4;

impl Constraint<(&Type<'static>,)> for ConvertF32x4ToF8x4 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dst,): (&Type<'static>,)) -> Result<(), crate::VerifyMsg> {
        dst_in(3, dst)
    }
}

/// `ConvertF32x4ToF6x4Op::verify`
pub struct ConvertF32x4ToF6x4;

impl Constraint<(&Type<'static>,)> for ConvertF32x4ToF6x4 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dst,): (&Type<'static>,)) -> Result<(), crate::VerifyMsg> {
        dst_in(4, dst)
    }
}

/// `ConvertF32x4ToF4x4Op::verify`
pub struct ConvertF32x4ToF4x4;

impl Constraint<(&Type<'static>,)> for ConvertF32x4ToF4x4 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dst,): (&Type<'static>,)) -> Result<(), crate::VerifyMsg> {
        dst_in(5, dst)
    }
}

/// f32x2 / bf16x2 → f8x2（`ConvertF32x2ToF8x2Op` / `ConvertBF16x2ToF8x2Op::verify`）；`FROM` 是报错里的源名
fn to_f8x2(from: &str, dst: &Type<'_>, rnd: &Option<Attribute<'static>>, sat: &Option<Attribute<'static>>, relu: bool) -> Result<(), crate::VerifyMsg> {
    let (rnd, sat) = (case(rnd, "none"), case(sat, "none"));
    if is_kind(dst, FloatKind::F8E4M3FN) || is_kind(dst, FloatKind::F8E5M2) {
        if rnd != "rn" {
            return Err(format!("Only RN rounding mode is supported for conversions from {from} to 'f8E4M3FN' and 'f8E5M2' types").into());
        }
        if sat != "satfinite" {
            return Err(format!("Only SATFINITE saturation mode is supported for conversions from {from} to 'f8E4M3FN' and 'f8E5M2' types").into());
        }
        return Ok(());
    }
    if is_kind(dst, FloatKind::F8E8M0FNU) {
        if rnd != "rz" && rnd != "rp" {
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

type F8x2Args<'f> = (&'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Type<'static>);

impl Constraint<F8x2Args<'_>> for ConvertF32x2ToF8x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (rnd, sat, relu, dst): F8x2Args<'_>) -> Result<(), crate::VerifyMsg> {
        to_f8x2("f32x2", dst, rnd, sat, flag(relu))
    }
}

/// `convert.bf16x2.to.f8x2`
pub struct ConvertBf16x2ToF8x2;

impl Constraint<F8x2Args<'_>> for ConvertBf16x2ToF8x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (rnd, sat, relu, dst): F8x2Args<'_>) -> Result<(), crate::VerifyMsg> {
        to_f8x2("bf16x2", dst, rnd, sat, flag(relu))
    }
}

/// `convert.f8x2.to.bf16x2`（`ConvertF8x2ToBF16x2Op::verify`）
pub struct ConvertF8x2ToBf16x2;

impl Constraint<(&Option<ValueId>, &Type<'static>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)> for ConvertF8x2ToBf16x2 {
    fn check(
        _: &Context,
        _: &SsaCfg<'_>,
        _: OpId,
        (scale, src_ty, sat, relu): (&Option<ValueId>, &Type<'static>, &Option<Attribute<'static>>, &Option<Attribute<'static>>),
    ) -> Result<(), crate::VerifyMsg> {
        if is_kind(src_ty, FloatKind::F8E8M0FNU) {
            if case(sat, "none") != "none" {
                return Err(String::from("Only NONE saturation mode is supported for conversions from 'f8E8M0FNU' type").into());
            }
            if scale.is_some() {
                return Err(String::from("scaleFactor not supported for conversions from 'f8E8M0FNU' type").into());
            }
            if flag(relu) {
                return Err(String::from("relu not supported for conversions from 'f8E8M0FNU' type").into());
            }
        }
        Ok(())
    }
}

/// `nvvm.prmt`（`PermuteOp::verify`）
pub struct Permute;

impl Constraint<(&Option<ValueId>, &Attribute<'static>)> for Permute {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (hi, mode): (&Option<ValueId>, &Attribute<'static>)) -> Result<(), crate::VerifyMsg> {
        let m = case_of(mode);
        let needs = matches!(m.as_str(), "default" | "f4e" | "b4e");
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
fn to_fp16x2(dst: &str, bits: &Option<ValueId>, rnd: &Option<Attribute<'static>>) -> Result<(), crate::VerifyMsg> {
    let rnd = case(rnd, "none");
    if !["rn", "rz", "rs"].contains(&rnd.as_str()) {
        return Err(format!("Only RN, RZ, and RS rounding modes are supported for conversions from f32x2 to {dst}.").into());
    }
    if rnd == "rs" && bits.is_none() {
        return Err(String::from("random_bits is required for RS rounding mode.").into());
    }
    if rnd != "rs" && bits.is_some() {
        return Err(String::from("random_bits not supported for RN and RZ rounding modes.").into());
    }
    Ok(())
}

/// `ConvertF32x2ToF16x2Op::verify`
pub struct ConvertF32x2ToF16x2;

impl Constraint<(&Option<ValueId>, &Option<Attribute<'static>>)> for ConvertF32x2ToF16x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (bits, rnd): (&Option<ValueId>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        to_fp16x2("f16x2", bits, rnd)
    }
}

/// `ConvertF32x2ToBf16x2Op::verify`
pub struct ConvertF32x2ToBf16x2;

impl Constraint<(&Option<ValueId>, &Option<Attribute<'static>>)> for ConvertF32x2ToBf16x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (bits, rnd): (&Option<ValueId>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        to_fp16x2("bf16x2", bits, rnd)
    }
}

/// `nvvm.st.bulk`（`BulkStoreOp::verify`）
pub struct BulkStore;

impl Constraint<(&Option<Attribute<'static>>,)> for BulkStore {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (init,): (&Option<Attribute<'static>>,)) -> Result<(), crate::VerifyMsg> {
        let v = init.as_ref().and_then(int).unwrap_or(0);
        if v != 0 {
            return Err(format!("only 0 is supported for initVal, got {v}").into());
        }
        Ok(())
    }
}

/// `nvvm.pmevent`（`PMEventOp::verify`）
pub struct PmEvent;

impl Constraint<(&Option<Attribute<'static>>, &Option<Attribute<'static>>)> for PmEvent {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (mask, id): (&Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        match (mask, id) {
            (None, None) => Err(String::from("either `id` or `mask` must be set").into()),
            (Some(_), Some(_)) => Err(String::from("`id` and `mask` cannot be set at the same time").into()),
            (_, Some(i)) if int(i).is_some_and(|v| !(0..=15).contains(&v)) => Err(String::from("`id` must be between 0 and 15").into()),
            _ => Ok(()),
        }
    }
}

/// 枚举属性的取值原文（小写，`<..>` 里最后一个词，可含 `.`：`b8x16.b4x16_p64`）
fn enum_text(a: &Attribute<'_>) -> String {
    let s = a.to_string();
    let inner = match (s.find('<'), s.rfind('>')) {
        (Some(i), Some(j)) if i < j => &s[i + 1..j],
        _ => &s[..],
    };
    inner.split_whitespace().last().unwrap_or("").to_ascii_lowercase()
}

/// `#nvvm.ld_st_matrix_shape<m = 8, n = 16>` 的 (m, n)
fn mn(a: &Attribute<'_>) -> (i64, i64) {
    let s = a.to_string();
    let get = |k: &str| -> i64 {
        let Some(i) = s.find(&format!("{k} = ")) else { return 0 };
        s[i + k.len() + 3..].chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0)
    };
    (get("m"), get("n"))
}

/// `!llvm.struct<(a, b)>` 的元素类型；不是字面 struct 时为 `None`
fn struct_fields(t: &Type<'_>) -> Option<Vec<Type<'static>>> {
    let e = t.extended().filter(|e| &*e.name == "llvm.struct")?;
    let body = e.body.as_deref()?.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
    let body = body.strip_prefix("packed").unwrap_or(body).trim();
    let fields = body.strip_prefix('(')?.strip_suffix(')')?;
    let (mut out, mut depth, mut start) = (Vec::new(), 0i32, 0usize);
    for (i, c) in fields.char_indices() {
        match c {
            '(' | '<' | '[' | '{' => depth += 1,
            ')' | '>' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(fields[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    if !fields.trim().is_empty() {
        out.push(fields[start..].trim());
    }
    Some(out.into_iter().map(|s| crate::Cursor::fixed_type(s)).collect())
}

fn int_w(t: &Type<'_>, w: u32) -> bool {
    matches!(t, Type::Integer { width, .. } if *width == w)
}

/// 标量或 vector 的元素
fn base<'t, 'a>(t: &'t Type<'a>) -> &'t Type<'a> {
    t.element_type()
}

/// `nvvm.shfl.sync`（`ShflOp::verify`）
pub struct Shfl;

impl Constraint<(&ValueId, &bool, &Type<'static>)> for Shfl {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (val, rvi, res): (&ValueId, &bool, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let vt = ssa.value(*val).ty();
        let err = |desc: &str, want: &Type<'_>, got: &Type<'_>| Err(format!("expected {desc} to be of type '{want}' but got '{got}' instead").into());
        if let Some(fs) = struct_fields(res) {
            if !*rvi {
                return Err(String::from("\"return_value_and_is_valid\" attribute must be specified when the return type is a struct type").into());
            }
            if fs.len() != 2 {
                return Err(String::from("expected return type to be a two-element struct").into());
            }
            if fs[0] != *vt {
                return err("first element in the returned struct", vt, &fs[0]);
            }
            if !int_w(&fs[1], 1) {
                return err("second element in the returned struct", &Type::I1, &fs[1]);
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
pub struct LdMatrix;

type LdMatrixArgs<'f> = (&'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Type<'static>);

impl Constraint<LdMatrixArgs<'_>> for LdMatrix {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (num, layout, shape, elt, res): LdMatrixArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let num = int(num).unwrap_or(0);
        let (m, n) = mn(shape);
        let (layout, elt) = (enum_text(layout), enum_text(elt));
        match (m, n) {
            (8, 8) => {
                if ![1, 2, 4].contains(&num) {
                    return Err(String::from("expected num attribute to be 1, 2 or 4 for 8x8 matrix").into());
                }
                if elt != "b16" {
                    return Err(String::from("expected element type to be b16 for 8x8 matrix").into());
                }
            }
            (8, 16) => {
                if ![1, 2, 4].contains(&num) {
                    return Err(String::from("expected num attribute to be 1, 2 or 4 for 8x16 matrix").into());
                }
                if layout != "row" {
                    return Err(String::from("expected layout to be row for 8x16 matrix").into());
                }
                if elt != "b8x16.b4x16_p64" && elt != "b8x16.b6x16_p32" {
                    return Err(String::from("expected element type to be b8x16.b4x16_p64 or b8x16.b6x16_p32 for 8x16 matrix").into());
                }
            }
            (16, 16) => {
                if ![1, 2].contains(&num) {
                    return Err(String::from("expected num attribute to be 1 or 2 for 16x16 matrix").into());
                }
                if layout != "col" {
                    return Err(String::from("expected layout to be col for 16x16 matrix").into());
                }
                if !["b8", "b8x16.b4x16_p64", "b8x16.b6x16_p32"].contains(&elt.as_str()) {
                    return Err(String::from("expected element type to be b8, b8x16.b4x16_p64 or b8x16.b6x16_p32 for 16x16 matrix").into());
                }
            }
            _ => return Err(String::from("expected shape to be 8x8, 8x16 or 16x16").into()),
        }
        let count = if m == 16 && n == 16 { num * 2 } else { num };
        if count == 1 && !int_w(res, 32) {
            return Err(String::from("expected destination type is i32").into());
        }
        if (count == 2 || count == 4) && struct_fields(res).is_none_or(|fs| fs.len() as i64 != count || !fs.iter().all(|f| int_w(f, 32))) {
            return Err(format!("expected destination type is a structure of {count} elements of type i32").into());
        }
        Ok(())
    }
}

/// `nvvm.stmatrix`（`StMatrixOp::verify`）
pub struct StMatrix;

impl Constraint<(&Vec<ValueId>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for StMatrix {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (sources, layout, shape, elt): (&Vec<ValueId>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), crate::VerifyMsg> {
        if ![1, 2, 4].contains(&sources.len()) {
            return Err(String::from("expected num attribute to be 1, 2 or 4").into());
        }
        let (layout, elt) = (enum_text(layout), enum_text(elt));
        match mn(shape) {
            (8, 8) if elt != "b16" => Err(String::from("expected element type to be B16 for 8x8 matrix").into()),
            (8, 8) => Ok(()),
            (16, 8) if elt != "b8" => Err(String::from("expected element type to be B8 for 16x8 matrix").into()),
            (16, 8) if layout != "col" => Err(String::from("expected layout to be col for 16x8 matrix").into()),
            (16, 8) => Ok(()),
            _ => Err(String::from("expected shape to be 8x8 or 16x8").into()),
        }
    }
}

/// `nvvm.movmatrix`（`MovMatrixOp::verify`）
pub struct MovMatrix;

impl Constraint<(&Attribute<'static>, &Option<Attribute<'static>>, &Attribute<'static>)> for MovMatrix {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (shape, layout, elt): (&Attribute<'static>, &Option<Attribute<'static>>, &Attribute<'static>)) -> Result<(), crate::VerifyMsg> {
        if mn(shape) != (8, 8) {
            return Err(String::from("expected shape to be 8x8").into());
        }
        if layout.as_ref().map_or_else(|| String::from("col"), enum_text) != "col" {
            return Err(String::from("expected layout to be col").into());
        }
        if enum_text(elt) != "b16" {
            return Err(String::from("expected element type to be b16").into());
        }
        Ok(())
    }
}

/// `nvvm.fence.proxy`（`FenceProxyOp::verify`）
pub struct FenceProxy;

impl Constraint<(&Attribute<'static>, &Option<Attribute<'static>>)> for FenceProxy {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (kind, space): (&Attribute<'static>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        let shared = enum_text(kind) == "async.shared" || enum_text(kind) == "async_shared";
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

impl Constraint<(&Option<Attribute<'static>>, &Option<Attribute<'static>>)> for FenceProxyUni {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (from, to): (&Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        if from.as_ref().is_some_and(|a| enum_text(a) != "generic") {
            return Err(String::from("uni-directional proxies only support generic for from_proxy attribute").into());
        }
        if to.as_ref().is_some_and(|a| enum_text(a) != "tensormap") {
            return Err(String::from("uni-directional proxies only support tensormap for to_proxy attribute").into());
        }
        Ok(())
    }
}

/// `fence.proxy.sync_restrict`：generic → async
pub struct FenceProxySyncRestrict;

impl Constraint<(&Option<Attribute<'static>>, &Option<Attribute<'static>>)> for FenceProxySyncRestrict {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (from, to): (&Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        if from.as_ref().is_some_and(|a| enum_text(a) != "generic") {
            return Err(String::from("only generic is support for from_proxy attribute").into());
        }
        if to.as_ref().is_some_and(|a| enum_text(a) != "async") {
            return Err(String::from("only async is supported for to_proxy attribute").into());
        }
        Ok(())
    }
}

/// `nvvm.setmaxregister`（`SetMaxRegisterOp::verify`）
pub struct SetMaxRegister;

impl Constraint<(&Attribute<'static>,)> for SetMaxRegister {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (count,): (&Attribute<'static>,)) -> Result<(), crate::VerifyMsg> {
        let c = int(count).unwrap_or(0);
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

impl Constraint<(&Attribute<'static>, &Option<Attribute<'static>>)> for Tcgen05Cp {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (shape, mc): (&Attribute<'static>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        let mc = mc.as_ref().map_or_else(|| String::from("none"), enum_text);
        match enum_text(shape).as_str() {
            "shape_64x128b" | "64x128b" if mc != "warpx2_01_23" && mc != "warpx2_02_13" => {
                Err(VerifyMsg::plain(String::from("Shape 64x128b requires multicast warpx2_01_23 or warpx2_02_13 for tcgen05.cp Op")))
            }
            "shape_32x128b" | "32x128b" if mc != "warpx4" => Err(VerifyMsg::plain(String::from("Shape 32x128b requires multicast warpx4 for tcgen05.cp Op"))),
            "shape_128x256b" | "128x256b" | "shape_128x128b" | "128x128b" | "shape_4x256b" | "4x256b" if mc != "none" => {
                Err(VerifyMsg::plain(String::from("Invalid multicast type for tcgen05.cp Op")))
            }
            _ => Ok(()),
        }
    }
}

/// `nvvm.match.sync`（`MatchSyncOp::verify`）
pub struct MatchSync;

impl Constraint<(&Attribute<'static>, &Type<'static>)> for MatchSync {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (kind, res): (&Attribute<'static>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        if enum_text(kind) == "all" {
            if struct_fields(res).is_none_or(|fs| fs.len() != 2 || !int_w(&fs[0], 32) || !int_w(&fs[1], 1)) {
                return Err(String::from("match.sync 'all' returns a two element struct with first element as i32 and second element as i1").into());
            }
        } else if !int_w(res, 32) {
            return Err(String::from("match.sync 'any' returns an i32").into());
        }
        Ok(())
    }
}

/// `nvvm.vote.sync`（`VoteSyncOp::verify`）
pub struct VoteSync;

impl Constraint<(&Attribute<'static>, &Type<'static>)> for VoteSync {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (kind, res): (&Attribute<'static>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        if enum_text(kind) == "ballot" {
            if !int_w(res, 32) {
                return Err(String::from("vote.sync 'ballot' returns an i32").into());
            }
        } else if !int_w(res, 1) {
            return Err(String::from("vote.sync 'any', 'all' and 'uni' returns an i1").into());
        }
        Ok(())
    }
}

/// `!llvm.ptr<N>` 的地址空间（没写为 0）
fn space(t: &Type<'_>) -> Option<u32> {
    (0..=7).find(|n| match n {
        0 => LLVM_PointerInAddressSpace::<0>::holds(t),
        1 => LLVM_PointerInAddressSpace::<1>::holds(t),
        2 => LLVM_PointerInAddressSpace::<2>::holds(t),
        3 => LLVM_PointerInAddressSpace::<3>::holds(t),
        4 => LLVM_PointerInAddressSpace::<4>::holds(t),
        5 => LLVM_PointerInAddressSpace::<5>::holds(t),
        6 => LLVM_PointerInAddressSpace::<6>::holds(t),
        _ => LLVM_PointerInAddressSpace::<7>::holds(t),
    })
}

/// `nvvm.prefetch`（`PrefetchOp::verify`）
pub struct Prefetch;

type PrefetchArgs<'f> = (&'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f ValueId, &'f Option<ValueId>, &'f bool, &'f bool, &'f bool);

impl Constraint<PrefetchArgs<'_>> for Prefetch {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (level, evict, addr, pred, tensormap, uniform, in_param): PrefetchArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let sp = space(ssa.value(*addr).ty()).unwrap_or(99);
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
            let level = enum_text(level);
            if sp != 0 && sp != 1 && sp != 5 {
                return Err(String::from("prefetch to cache level requires a generic, global, or local pointer").into());
            }
            if *uniform {
                if level != "l1" {
                    return Err(String::from("unsupported cache level, the only supported uniform cache level is L1").into());
                }
                if sp != 0 {
                    return Err(String::from("prefetch to uniform cache requires a generic pointer").into());
                }
            }
            if let Some(e) = evict {
                if level != "l2" {
                    return Err(String::from("cache eviction priority supported only for cache level L2").into());
                }
                if sp != 1 {
                    return Err(String::from("cache eviction priority requires a global pointer").into());
                }
                let e = enum_text(e);
                if e != "evict_normal" && e != "evict_last" {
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

impl Constraint<(&Attribute<'static>, &Type<'static>)> for QueryCancel {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (q, res): (&Attribute<'static>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        if enum_text(q) == "is_canceled" {
            if !int_w(res, 1) {
                return Err(String::from("is_canceled query type returns an i1").into());
            }
        } else if !int_w(res, 32) {
            return Err(String::from("get_first_cta_id_x, get_first_cta_id_y, get_first_cta_id_z query types return an i32").into());
        }
        Ok(())
    }
}

/// `nvvm.redux.sync`（`ReduxOp::verify`）
pub struct Redux;

impl Constraint<(&Attribute<'static>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>)> for Redux {
    fn check(
        _: &Context,
        _: &SsaCfg<'_>,
        _: OpId,
        (kind, abs, nan, res): (&Attribute<'static>, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>),
    ) -> Result<(), crate::VerifyMsg> {
        let f32_ = is_kind(res, FloatKind::F32);
        if !f32_ {
            if flag(abs) {
                return Err(String::from("abs attribute is supported only for f32 type").into());
            }
            if flag(nan) {
                return Err(String::from("nan attribute is supported only for f32 type").into());
            }
        }
        let k = enum_text(kind);
        if k == "fmin" || k == "fmax" {
            if !f32_ {
                return Err(format!("'{k}' reduction kind unsupported with '{res}' type. Only supported type is 'f32'.").into());
            }
        } else if !int_w(res, 32) {
            return Err(format!("'{k}' reduction kind unsupported with '{res}' type. Only supported type is 'i32'.").into());
        }
        Ok(())
    }
}

/// `nvvm.tensormap.replace`（`TensormapReplaceOp::verify`）
pub struct TensormapReplace;

type TensormapArgs<'f> = (&'f Attribute<'static>, &'f Option<ValueId>, &'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>);

impl Constraint<TensormapArgs<'_>> for TensormapReplace {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (field, new_value, ord, new_attr): TensormapArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let f = enum_text(field);
        let ordinal = ["box_dim", "global_dim", "global_stride", "element_stride"].contains(&f.as_str());
        if ord.is_some() && !ordinal {
            return Err(format!("ordinal is not supported for {f} field").into());
        }
        let val_is = |w: u32| new_value.is_some_and(|v| int_w(ssa.value(v).ty(), w));
        let bad_val = |ty: &str| Err(format!("new_value must be specified and must be an {ty} for {f} field").into());
        match f.as_str() {
            "global_address" if !val_is(64) => bad_val("i64"),
            "rank" if !val_is(32) => bad_val("i32"),
            "global_stride" if ord.is_none() => Err(String::from("ordinal is required for global_stride field").into()),
            "global_stride" if !val_is(64) => bad_val("i64"),
            "box_dim" | "global_dim" | "element_stride" if ord.is_none() => Err(format!("ordinal is required for {f} field").into()),
            "box_dim" | "global_dim" | "element_stride" if !val_is(32) => bad_val("i32"),
            "elemtype" | "interleave_layout" | "swizzle_mode" | "swizzle_atomicity" | "fill_mode" => {
                let attr = format!("tensormap_{}", f.replace('_', ""));
                let ok = new_attr.as_ref().is_some_and(|a| {
                    let s = a.to_string().to_ascii_lowercase().replace('_', "");
                    s.contains(&attr)
                });
                if !ok {
                    return Err(format!("new_value_attr must be specified and must be a valid {f} attribute for {f} field").into());
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// `nvvm.addf` / `subf`（`verifyAddSubFOp`）
pub struct AddSubF;

type AddSubArgs<'f> = (&'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Type<'static>);

impl Constraint<AddSubArgs<'_>> for AddSubF {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (rnd, sat, ftz, res): AddSubArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let (rnd, sat, ftz) = (case(rnd, "none"), case(sat, "none"), flag(ftz));
        let b = base(res);
        if is_kind(b, FloatKind::F64) && (sat != "none" || ftz) {
            return Err(String::from("FTZ and saturation are not supported for additions/subtractions involving f64 type").into());
        }
        if is_kind(b, FloatKind::F16) && rnd != "rn" && rnd != "none" {
            return Err(String::from("only RN rounding mode is supported for f16 and vector<2xf16> additions/subtractions").into());
        }
        if is_kind(b, FloatKind::BF16) {
            if rnd != "rn" && rnd != "none" {
                return Err(String::from("only RN rounding mode is supported for bf16 and vector<2xbf16> additions/subtractions").into());
            }
            if sat != "none" || ftz {
                return Err(String::from("FTZ and saturation are not supported for bf16 and vector<2xbf16> additions/subtractions").into());
            }
        }
        if is_kind(b, FloatKind::F16) && ftz && sat == "none" {
            return Err(String::from("FTZ with no saturation is not supported for f16 and vector<2xf16> additions/subtractions").into());
        }
        Ok(())
    }
}

/// `nvvm.fma`（`FmaOp::verify`）
pub struct Fma;

type FmaArgs<'f> = (&'f Attribute<'static>, &'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Type<'static>);

impl Constraint<FmaArgs<'_>> for Fma {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (rnd, sat, ftz, relu, oob, res): FmaArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let (rnd, sat, ftz, relu, oob) = (case_of(rnd), case(sat, "none"), flag(ftz), flag(relu), flag(oob));
        let b = base(res);
        let half = is_kind(b, FloatKind::F16) || is_kind(b, FloatKind::BF16);
        if rnd == "none" {
            return Err(String::from("rounding mode must be specified").into());
        }
        if relu && sat == "sat" {
            return Err(String::from("relu and saturation are not supported together").into());
        }
        if oob && (sat == "sat" || ftz) {
            return Err(String::from("oob is not supported with saturation or FTZ").into());
        }
        if !half && (relu || oob) {
            return Err(String::from("relu and oob are only supported for f16 and bf16").into());
        }
        if is_kind(b, FloatKind::F64) && (sat != "none" || ftz) {
            return Err(String::from("FTZ and saturation are not supported for f64 type").into());
        }
        if is_kind(b, FloatKind::F16) && rnd != "rn" {
            return Err(String::from("only RN rounding mode is supported for f16 and vector<2xf16>").into());
        }
        if is_kind(b, FloatKind::BF16) {
            if rnd != "rn" {
                return Err(String::from("only RN rounding mode is supported for bf16 and vector<2xbf16>").into());
            }
            if sat != "none" || ftz {
                return Err(String::from("FTZ and saturation are not supported for bf16 and vector<2xbf16>").into());
            }
        }
        Ok(())
    }
}

/// `nvvm.sqrt`（`SqrtOp::verify`）
pub struct Sqrt;

impl Constraint<(&Attribute<'static>, &Option<Attribute<'static>>, &Type<'static>)> for Sqrt {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (rnd, ftz, res): (&Attribute<'static>, &Option<Attribute<'static>>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        if case_of(rnd) == "none" {
            return Err(String::from("rounding mode cannot be None").into());
        }
        if is_kind(res, FloatKind::F64) && flag(ftz) {
            return Err(String::from("FTZ is not supported for f64").into());
        }
        Ok(())
    }
}

/// `nvvm.divf`（`DivFOp::verify`）
pub struct DivF;

type DivArgs<'f> = (&'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Type<'static>);

impl Constraint<DivArgs<'_>> for DivF {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (rnd, ftz, approx, full, res): DivArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let (approx, full, f64_, ftz, rnd) = (flag(approx), flag(full), is_kind(res, FloatKind::F64), flag(ftz), case(rnd, "none"));
        if approx && full {
            return Err(String::from("'approx' and 'full' are mutually exclusive").into());
        }
        if approx || full {
            if f64_ {
                return Err(String::from("'approx' and 'full' forms are f32-only").into());
            }
            if rnd != "none" {
                return Err(String::from("'approx' and 'full' forms do not accept a rounding mode").into());
            }
            return Ok(());
        }
        if rnd == "none" {
            return Err(String::from("rounding mode cannot be None for the rounded divide").into());
        }
        if f64_ && ftz {
            return Err(String::from("FTZ is not supported for f64").into());
        }
        Ok(())
    }
}

/// vector 的元素个数（标量为 1）
fn vec_len(t: &Type<'_>) -> i64 {
    match t.shaped() {
        Some(s) => s.shape.as_ref().map_or(1, |d| d.iter().map(i64::from).product()),
        None => 1,
    }
}

/// tcgen05.ld / st 的形状允许的长度（上游 `isValidVectorLength`）
fn ldst_len_ok(shape: &str, n: i64) -> bool {
    match shape {
        "shape_16x128b" => n >= 2,
        "shape_16x256b" => n >= 4,
        _ => true,
    }
}

/// `nvvm.tcgen05.ld`（`Tcgen05LdOp::verify`：报最后一条）
pub struct Tcgen05Ld;

impl Constraint<(&Attribute<'static>, &Option<ValueId>, &Type<'static>)> for Tcgen05Ld {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (shape, offset, res): (&Attribute<'static>, &Option<ValueId>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let shape = enum_text(shape);
        let mut out = Ok(());
        if shape == "shape_16x32bx2" && offset.is_none() {
            out = Err(VerifyMsg::plain(String::from("shape 16x32bx2 requires offset argument")));
        }
        if shape != "shape_16x32bx2" && offset.is_some() {
            out = Err(VerifyMsg::plain(String::from("offset argument is only supported for shape 16x32bx2")));
        }
        let n = vec_len(res);
        if !ldst_len_ok(&shape, n) {
            out = Err(VerifyMsg::plain(format!("invalid result type length {n} for shape {shape} in tcgen05.ld Op")));
        }
        out
    }
}

/// `nvvm.tcgen05.st`（`Tcgen05StOp::verify`）
pub struct Tcgen05St;

impl Constraint<(&Attribute<'static>, &ValueId, &Option<ValueId>)> for Tcgen05St {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (shape, val, offset): (&Attribute<'static>, &ValueId, &Option<ValueId>)) -> Result<(), crate::VerifyMsg> {
        let shape = enum_text(shape);
        let mut out = Ok(());
        if shape == "shape_16x32bx2" && offset.is_none() {
            out = Err(VerifyMsg::plain(String::from("shape 16x32bx2 requires offset argument")));
        }
        let n = vec_len(ssa.value(*val).ty());
        if !ldst_len_ok(&shape, n) {
            out = Err(VerifyMsg::plain(format!("invalid input length {n} for shape {shape} in tcgen05.st Op")));
        }
        out
    }
}

/// `tcgen05.mma` / `mma.sp`（`verifyTcgen05MMAOp`）
pub struct Tcgen05Mma;

type Tcgen05MmaArgs<'f> = (&'f Attribute<'static>, &'f Option<Attribute<'static>>, &'f bool, &'f ValueId, &'f Option<ValueId>);

impl Constraint<Tcgen05MmaArgs<'_>> for Tcgen05Mma {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (group, collector, a_shift, a, lane): Tcgen05MmaArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let group = enum_text(group);
        if let Some(l) = lane {
            let n = vec_len(ssa.value(*l).ty());
            if (group == "cta_1" && n != 4) || (group == "cta_2" && n != 8) {
                return Err(VerifyMsg::plain(format!("Disable Output Lane of length {n} is incompatible with CtaGroupAttr")));
            }
        }
        let a_tensor = crate::LLVM_AnyPointer::holds(ssa.value(*a).ty());
        if *a_shift && !a_tensor {
            return Err(VerifyMsg::plain(String::from("A-shift can be applied only when matrix A is in tensor memory")));
        }
        let collector = collector.as_ref().map_or_else(|| String::from("discard"), enum_text);
        if *a_shift && (collector == "fill" || collector == "use") {
            return Err(VerifyMsg::plain(String::from("Cannot use collector buffer operation fill or use with ashift")));
        }
        Ok(())
    }
}

/// `tcgen05.mma.block_scale` / `mma.sp.block_scale`（`verifyTcgen05MMABlockScaleOp`）
pub struct Tcgen05MmaBlockScale;

impl Constraint<(&Attribute<'static>, &Option<Attribute<'static>>)> for Tcgen05MmaBlockScale {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (kind, block): (&Attribute<'static>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        let kind = enum_text(kind);
        let block = block.as_ref().map_or_else(|| String::from("default"), enum_text);
        if block == "default" && kind == "mxf4nvf4" {
            return Err(VerifyMsg::plain(String::from("mxf4nvf4 requires block scale attribute")));
        }
        if block == "block16" && kind != "mxf4nvf4" {
            return Err(VerifyMsg::plain(format!("{kind} kind does not support block16 attribute")));
        }
        Ok(())
    }
}

/// `nvvm.tcgen05.ld.red`（`Tcgen05LdRedOp::verify`）
pub struct Tcgen05LdRed;

type LdRedArgs<'f> = (&'f Attribute<'static>, &'f bool, &'f bool, &'f Type<'static>, &'f Type<'static>);

impl Constraint<LdRedArgs<'_>> for Tcgen05LdRed {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (op, abs, nan, data, red): LdRedArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if base(data) != red {
            return Err(VerifyMsg::plain(String::from("type of reduction value and element type of vector data should match")));
        }
        let op = enum_text(op);
        if op != "min" && op != "max" {
            return Err(VerifyMsg::plain(String::from("only min and max reduction kinds are supported")));
        }
        if matches!(red, Type::Integer { .. }) && (*abs || *nan) {
            return Err(VerifyMsg::plain(String::from("abs or nan is only applicable for f32 type")));
        }
        Ok(())
    }
}

/// `#nvvm.shape<m = 64, n = 8, k = 16>` 里 `key` 的值
fn shape_dim(a: &Attribute<'_>, key: &str) -> i64 {
    let s = a.to_string();
    let Some(i) = s.find(&format!("{key} = ")) else { return 0 };
    s[i + key.len() + 3..].chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0)
}

/// `nvvm.wgmma.mma_async`（`WgmmaMmaAsyncOp::verify`）
pub struct WgmmaMmaAsync;

type WgmmaArgs<'f> = (
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Option<Attribute<'static>>,
    &'f Type<'static>,
);

impl Constraint<WgmmaArgs<'_>> for WgmmaMmaAsync {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (shape, ta, tb, td, sa, sb, la, lb, satfinite, results): WgmmaArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let Some(fields) = struct_fields(results) else { return Err(String::from("expected results to be struct").into()) };
        if let Some(t) = fields.iter().find(|t| **t != fields[0]) {
            return Err(format!("all elements in struct must be same type but there is '{t}'").into());
        }
        let (ta, tb, td) = (enum_text(ta), enum_text(tb), enum_text(td));
        if !["f32", "f16", "s32"].contains(&td.as_str()) {
            return Err(format!("does not support the given output type {td}").into());
        }
        if td == "s32" && (enum_text(sa) == "neg" || enum_text(sb) == "neg") {
            return Err(String::from("has s32 output, scaleA and scaleB cannot be neg").into());
        }
        let f_acc = td == "f32" || td == "f16";
        let ok = match ta.as_str() {
            "f16" => f_acc && tb == "f16",
            "tf32" => td == "f32" && tb == "tf32",
            "u8" | "s8" => td == "s32" && (tb == "u8" || tb == "s8"),
            "b1" => td == "s32" && tb == "b1",
            "bf16" => f_acc && tb == "bf16",
            "e4m3" | "e5m2" => f_acc && (tb == "e5m2" || tb == "e4m3"),
            _ => false,
        };
        if !ok {
            return Err(format!("{td} += {ta} * {tb}, it is not supported.").into());
        }
        let (m, n, k) = (shape_dim(shape, "m"), shape_dim(shape, "n"), shape_dim(shape, "k"));
        if m != 64 {
            return Err(String::from("shape 'm' must be 64").into());
        }
        let want_k = match ta.as_str() {
            "tf32" => 8,
            "f16" | "bf16" => 16,
            "s8" | "u8" | "e4m3" | "e5m2" => 32,
            _ => 256,
        };
        if want_k != k {
            return Err(format!("shape 'k' must be {want_k} for input type {ta}").into());
        }
        let short = ["u8", "s8", "b1"].contains(&ta.as_str());
        let n_ok = if short { (8..=32).contains(&n) && n % 8 == 0 || (48..=256).contains(&n) && n % 16 == 0 } else { (8..=256).contains(&n) && n % 8 == 0 };
        if !n_ok {
            return Err(format!("has input type {ta} n is set to {n}, it is not supported.").into());
        }
        let (la, lb) = (enum_text(la), enum_text(lb));
        if ta != "f16" && ta != "bf16" && (la == "col" || lb == "row") {
            return Err(format!(
                "given layouts layout_a = {la} and layout_b = {lb} for input types {ta} and {tb} requires transpose. However, this is only supported for: f16 and bf16"
            ).into());
        }
        let expected = match td.as_str() {
            "f16" => n / 4,
            _ => n / 2,
        };
        if fields.len() as i64 != expected {
            return Err(format!("results {expected}, however output struct has {} elements", fields.len()).into());
        }
        if td != "s32" && satfinite.as_ref().is_some_and(|s| enum_text(s) == "satfinite") {
            return Err(format!(" `satfinite` can be only used with s32 accumulator, however the current accumulator is {td}").into());
        }
        Ok(())
    }
}

/// `nvvm.mapa`：(a, res) 的地址空间是 (shared, shared_cluster) 或 (generic, generic)（ODS `InputAddressIsCombinationOf`）
pub struct Mapa;

impl Constraint<(&ValueId, &Type<'static>)> for Mapa {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (a, res): (&ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let (sa, sr) = (space(ssa.value(*a).ty()), space(res));
        if !matches!((sa, sr), (Some(3), Some(7)) | (Some(0), Some(0))) {
            return Err(String::from("failed to verify that Valid address-space check(or mapping) for mapa Op").into());
        }
        Ok(())
    }
}

// mma.sync / mma.sp.sync / mma(.sp).block_scale / wmma.*（上游 `MmaOp::verify` 等）。wmma 支持的组合见 `mma_tables.rs`（脚本生成）。

/// 按文字建类型（`vector<2xf16>`、`!llvm.struct<(f32, f32)>`）
fn ty(s: &str) -> Type<'static> {
    crate::Cursor::fixed_type(s)
}

/// n 个 `elem` 的字面 struct
fn struct_of(n: usize, elem: &str) -> Type<'static> {
    ty(&format!("!llvm.struct<({})>", alloc::vec![elem; n].join(", ")))
}

/// 上游 `MmaOp::inferOperandMMAType`
fn infer_mma_type(t: &Type<'_>, accumulator: bool) -> Option<&'static str> {
    if is_kind(t, FloatKind::F64) {
        return Some("f64");
    }
    if is_kind(t, FloatKind::F16) || *t == ty("vector<2xf16>") {
        return Some("f16");
    }
    if is_kind(t, FloatKind::F32) {
        return Some(if accumulator { "f32" } else { "tf32" });
    }
    if matches!(t, Type::Integer { .. }) {
        return accumulator.then_some("s32");
    }
    let fs = struct_fields(t)?;
    infer_mma_type(fs.first()?, accumulator)
}

fn is_int4(t: &str) -> bool {
    t == "s4" || t == "u4"
}

fn is_int8(t: &str) -> bool {
    t == "s8" || t == "u8"
}

fn is_int_ptx(t: &str) -> bool {
    is_int4(t) || is_int8(t) || t == "b1" || t == "s32"
}

/// 乘数的 PTX 类型：写了属性取属性，否则同上游读入时由第一个操作数推断
fn ptx_type(ssa: &SsaCfg<'_>, attr: &Option<Attribute<'static>>, operands: &[ValueId]) -> String {
    if let Some(a) = attr {
        return enum_text(a);
    }
    operands.first().and_then(|v| infer_mma_type(ssa.value(*v).ty(), true)).map_or_else(String::new, String::from)
}

/// 允许的一组操作数类型：n 个某类型
type Frag = (usize, Type<'static>);

/// `MmaOp::verify` / `MmaSpOp::verify` 共同的形状与类型检查；`sparse` 时按 mma.sp 的表
fn mma_common(
    ssa: &SsaCfg<'_>,
    sparse: bool,
    shape: &Attribute<'_>,
    a_type: &str,
    operands: [&Vec<ValueId>; 3],
    res: &Type<'_>,
) -> Result<(), crate::VerifyMsg> {
    let (i32_, f16x2, f32_, f64_) = (|| Type::int(32), || ty("vector<2xf16>"), || Type::Float(FloatKind::F32), || Type::Float(FloatKind::F64));
    let f16x2x2 = || ty("!llvm.struct<(vector<2xf16>, vector<2xf16>)>");
    let f16x2x4 = || ty("!llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)>");
    let f32x4 = || struct_of(4, "f32");
    let shape3 = [shape_dim(shape, "m"), shape_dim(shape, "n"), shape_dim(shape, "k")];
    let (mut allowed, mut ea, mut eb, mut ec, mut er): (Vec<[i64; 3]>, Vec<Frag>, Vec<Frag>, Vec<Frag>, Vec<Type<'static>>) = Default::default();
    if shape3[0] == 16 {
        let fp8 = ["e4m3", "e5m2", "e3m2", "e2m3", "e2m1"];
        let (k_factor, mut frag_ty): (i64, Option<Type<'static>>) = match a_type {
            "tf32" => {
                er.push(f32x4());
                if sparse {
                    allowed.extend([[16, 8, 8], [16, 8, 16]]);
                }
                (4, Some(i32_()))
            }
            "bf16" => {
                er.push(f32x4());
                if sparse {
                    allowed.extend([[16, 8, 16], [16, 8, 32]]);
                }
                (8, Some(i32_()))
            }
            "f16" => {
                er.extend([f16x2x2(), f32x4()]);
                if sparse {
                    allowed.extend([[16, 8, 16], [16, 8, 32]]);
                }
                (8, Some(f16x2()))
            }
            t if (t == "e4m3" || t == "e5m2") || (sparse && fp8.contains(&t)) => {
                er.extend([f16x2x2(), f32x4()]);
                if sparse {
                    allowed.push([16, 8, 64]);
                }
                (16, Some(i32_()))
            }
            t if is_int4(t) => {
                if sparse {
                    allowed.extend([[16, 8, 64], [16, 8, 128]]);
                }
                (32, None)
            }
            "b1" if !sparse => (128, None),
            t if is_int8(t) => {
                if sparse {
                    allowed.extend([[16, 8, 32], [16, 8, 64]]);
                }
                (16, None)
            }
            t => return Err(VerifyMsg::plain(format!("invalid shape or multiplicand type: {t}"))),
        };
        if is_int_ptx(a_type) {
            er.push(struct_of(4, "i32"));
            ec.push((4, i32_()));
            frag_ty = Some(i32_());
        } else {
            ec.extend([(2, f16x2()), (4, f32_())]);
        }
        let frag_ty = frag_ty.unwrap_or_else(i32_);
        let unit_a = (shape3[0] / 8) * (shape3[2] / k_factor) / if sparse { 2 } else { 1 };
        let unit_b = (shape3[1] / 8) * (shape3[2] / k_factor);
        ea.push((unit_a.max(0) as usize, frag_ty.clone()));
        eb.push((unit_b.max(0) as usize, frag_ty));
        if !sparse {
            allowed.extend([[16, 8, k_factor], [16, 8, k_factor * 2]]);
        }
        let result_ptx = infer_mma_type(res, true);
        let accum_ptx = operands[2].first().and_then(|v| infer_mma_type(ssa.value(*v).ty(), true));
        if result_ptx != accum_ptx {
            return Err(String::from("ctype does not match dtype").into());
        }
    }
    if shape3[0] == 8 {
        if a_type == "f16" {
            ea.push((2, f16x2()));
            eb.push((2, f16x2()));
            er.extend([f16x2x4(), struct_of(8, "f32")]);
            ec.extend([(4, f16x2()), (8, f32_())]);
            allowed.push([8, 8, 4]);
        }
        if a_type == "f64" {
            ea.push((1, f64_()));
            eb.push((1, f64_()));
            ec.push((2, f64_()));
            er.push(struct_of(2, "f64"));
            allowed.push([8, 8, 4]);
        }
        if is_int_ptx(a_type) {
            ea.push((1, i32_()));
            eb.push((1, i32_()));
            ec.push((2, i32_()));
            er.push(struct_of(2, "i32"));
            if is_int4(a_type) {
                allowed.push([8, 8, 32]);
            }
            if is_int8(a_type) {
                allowed.push([8, 8, 16]);
            }
            if a_type == "b1" && !sparse {
                allowed.push([8, 8, 128]);
            }
        }
    }
    if ea.is_empty() || eb.is_empty() || ec.is_empty() || !allowed.contains(&shape3) {
        return Err(format!("unimplemented variant for MMA shape <{}, {}, {}>", shape3[0], shape3[1], shape3[2]).into());
    }
    for ((name, want), vals) in ["A", "B", "C"].iter().zip([&ea, &eb, &ec]).zip(operands) {
        let got: Vec<&Type<'_>> = vals.iter().map(|v| ssa.value(*v).ty()).collect();
        if !want.iter().any(|(n, t)| got.len() == *n && got.iter().all(|g| *g == t)) {
            let exp: String = want.iter().map(|(n, t)| format!("{n}x{t} ")).collect();
            let got: Vec<String> = got.iter().map(|t| format!("{t}")).collect();
            return Err(format!("Could not match types for the {name} operands; expected one of {exp}but got {}", got.join(", ")).into());
        }
    }
    if !er.iter().any(|t| t == res) {
        let exp: Vec<String> = er.iter().map(|t| format!("{t}")).collect();
        return Err(format!("Could not match allowed types for the result; expected one of {} but got {res}", exp.join(", ")).into());
    }
    Ok(())
}

/// `nvvm.mma.sync`（`MmaOp::verify`）
pub struct MmaSync;

type MmaArgs<'f> = (
    &'f Attribute<'static>,
    &'f Option<Attribute<'static>>,
    &'f Option<Attribute<'static>>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Option<Attribute<'static>>,
    &'f Option<Attribute<'static>>,
    &'f Vec<ValueId>,
    &'f Vec<ValueId>,
    &'f Vec<ValueId>,
    &'f Type<'static>,
);

impl Constraint<MmaArgs<'_>> for MmaSync {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (shape, b1, ovf, la, lb, ta, tb, a, b, c, res): MmaArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let a_type = ptx_type(ssa, ta, a);
        mma_common(ssa, false, shape, &a_type, [a, b, c], res)?;
        if a_type == "b1" && b1.is_none() {
            return Err(String::from("op requires b1Op attribute").into());
        }
        if (is_int4(&a_type) || is_int8(&a_type)) && ovf.is_none() {
            return Err(String::from("op requires intOverflowBehavior attribute").into());
        }
        let (m, n, k) = (shape_dim(shape, "m"), shape_dim(shape, "n"), shape_dim(shape, "k"));
        let m8n8k4_f16 = m == 8 && n == 8 && k == 4 && a_type == "f16";
        if !m8n8k4_f16 && (enum_text(la) != "row" || enum_text(lb) != "col") {
            let b_type = ptx_type(ssa, tb, b);
            return Err(format!(
                "requires layoutA = #nvvm.mma_layout<row> and layoutB = #nvvm.mma_layout<col> for shape <{m}, {n}, {k}> with element types {a_type} and {b_type}. Only m8n8k4 with f16 supports other layouts."
            ).into());
        }
        Ok(())
    }
}

/// `nvvm.mma.sp.sync`（`MmaSpOp::verify`）
pub struct MmaSpSync;

type MmaSpArgs<'f> = (
    &'f Attribute<'static>,
    &'f Option<Attribute<'static>>,
    &'f Option<Attribute<'static>>,
    &'f Vec<ValueId>,
    &'f Vec<ValueId>,
    &'f Vec<ValueId>,
    &'f ValueId,
    &'f ValueId,
    &'f Type<'static>,
);

impl Constraint<MmaSpArgs<'_>> for MmaSpSync {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (shape, ovf, ta, a, b, c, meta, sel, res): MmaSpArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let a_type = ptx_type(ssa, ta, a);
        mma_common(ssa, true, shape, &a_type, [a, b, c], res)?;
        if (is_int4(&a_type) || is_int8(&a_type)) && ovf.is_none() {
            return Err(String::from("op requires intOverflowBehavior attribute").into());
        }
        if !int_w(ssa.value(*meta).ty(), 32) {
            return Err(String::from("sparse metadata must be i32 type").into());
        }
        if !int_w(ssa.value(*sel).ty(), 32) {
            return Err(String::from("sparsity selector must be i32 type").into());
        }
        Ok(())
    }
}

/// `nvvm.mma.block_scale`（`MmaBlockScaleOp::verify`：报最后一条）
pub struct MmaBlockScale;

type BlockScaleArgs<'f> = (
    &'f Attribute<'static>,
    &'f Option<Attribute<'static>>,
    &'f Option<Attribute<'static>>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
);

/// mxf4 / mxf4nvf4 两种 kind 在 `geom`（`m16n8k64` / `m16n8k128`）上的检查（报最后一条）
fn block_scale_fp4(geom: &str, ta: &str, tb: &str, kind: &str, vec: &str, fmt: &str) -> Result<(), crate::VerifyMsg> {
    let mut out = Ok(());
    if ta != "e2m1" || tb != "e2m1" {
        out = Err(format!("unsupported MMATypes attribute for mma.{geom}.(mxf4nvf4|mxf4)").into());
    }
    match kind {
        "mxf4" => {
            if vec != "x2" {
                out = Err(format!("unsupported ScaleVecSize attribute for mma.{geom}.mxf4").into());
            }
            if fmt != "ue8m0" {
                out = Err(format!("unsupported BlockScaleFormat attribute for mma.{geom}.mxf4").into());
            }
        }
        "mxf4nvf4" => {
            if !((vec == "x2" && fmt == "ue8m0") || (vec == "x4" && (fmt == "ue4m3" || fmt == "ue8m0"))) {
                out = Err(format!("unsupported ScaleVecSize and BlockScaleFormat attributes for mma.{geom}.mxf4nvf4").into());
            }
        }
        _ => out = Err(format!("unsupported Kind attribute for mma.{geom}").into()),
    }
    out
}

fn block_scale_f8f6f4(geom: &str, kind: &str, vec: &str, fmt: &str) -> Result<(), crate::VerifyMsg> {
    if !(kind == "mxf8f6f4" && vec == "x1" && fmt == "ue8m0") {
        return Err(format!("unsupported Kind, ScaleVecSize and BlockScaleFormat attributes for mma.{geom}").into());
    }
    Ok(())
}

impl Constraint<BlockScaleArgs<'_>> for MmaBlockScale {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (shape, ta, tb, vec, fmt, kind): BlockScaleArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let (ta, tb) = (ta.as_ref().map(enum_text).unwrap_or_default(), tb.as_ref().map(enum_text).unwrap_or_default());
        let (vec, fmt, kind) = (enum_text(vec), enum_text(fmt), enum_text(kind));
        match (shape_dim(shape, "m"), shape_dim(shape, "n"), shape_dim(shape, "k")) {
            (16, 8, 64) => block_scale_fp4("m16n8k64", &ta, &tb, &kind, &vec, &fmt),
            (16, 8, 32) => block_scale_f8f6f4("m16n8k32", &kind, &vec, &fmt),
            _ => Err(String::from("unsupported Geom for mma with block scaling").into()),
        }
    }
}

/// `nvvm.mma.sp.block_scale`（`MmaSpBlockScaleOp::verify`）
pub struct MmaSpBlockScale;

type SpBlockScaleArgs<'f> = (
    &'f Attribute<'static>,
    &'f Option<Attribute<'static>>,
    &'f Option<Attribute<'static>>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f bool,
);

impl Constraint<SpBlockScaleArgs<'_>> for MmaSpBlockScale {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (shape, ta, tb, vec, fmt, kind, ordered): SpBlockScaleArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if !*ordered {
            return Err(String::from("'orderedMetadata' attribute is mandatory").into());
        }
        let (ta, tb) = (ta.as_ref().map(enum_text).unwrap_or_default(), tb.as_ref().map(enum_text).unwrap_or_default());
        let (vec, fmt, kind) = (enum_text(vec), enum_text(fmt), enum_text(kind));
        match (shape_dim(shape, "m"), shape_dim(shape, "n"), shape_dim(shape, "k")) {
            (16, 8, 128) => block_scale_fp4("m16n8k128", &ta, &tb, &kind, &vec, &fmt),
            (16, 8, 64) => block_scale_f8f6f4("m16n8k64", &kind, &vec, &fmt),
            _ => Err(String::from("unsupported Geom for sparse mma with block scaling").into()),
        }
    }
}

/// 上游 `inferMMATypeFromMNK`：片段的元素类型与个数
fn mma_frag_type(eltype: &str, frag: &str, m: i64, n: i64, k: i64) -> Option<(Type<'static>, usize)> {
    let (rows, cols) = match frag {
        "a" => (m, k),
        "b" => (k, n),
        _ => (m, n),
    };
    let ab = frag == "a" || frag == "b";
    let (elem, count) = match eltype {
        "f16" => (ty("vector<2xf16>"), if ab { 8 } else { 4 }),
        "f32" => (Type::Float(FloatKind::F32), 8),
        "f64" => (Type::Float(FloatKind::F64), if ab { 1 } else { 2 }),
        "tf32" => (Type::int(32), 4),
        "s8" | "u8" => {
            let par = match frag {
                "a" => rows,
                "b" => cols,
                _ => 0,
            };
            (Type::int(32), match par {
                16 => 2,
                8 => 1,
                32 => 4,
                _ => 0,
            })
        }
        "s32" => (Type::int(32), 8),
        _ => return None,
    };
    (count != 0).then_some((elem, count))
}

fn attr_i64(a: &Attribute<'_>) -> i64 {
    int(a).unwrap_or(0)
}

/// `nvvm.wmma.load`（`WMMALoadOp::verify`）
pub struct WmmaLoad;

type WmmaLoadArgs<'f> = (&'f ValueId, &'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Type<'static>);

impl Constraint<WmmaLoadArgs<'_>> for WmmaLoad {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (ptr, m, n, k, eltype, frag, res): WmmaLoadArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if !matches!(space(ssa.value(*ptr).ty()), Some(0 | 1 | 3)) {
            return Err(String::from("expected source pointer in memory space 0, 1, 3").into());
        }
        let (m, n, k, eltype, frag) = (attr_i64(m), attr_i64(n), attr_i64(k), enum_text(eltype), enum_text(frag));
        if !super::mma_tables::WMMA_LOAD.iter().any(|r| *r == (m, n, k, frag.as_str(), eltype.as_str())) {
            return Err(String::from("invalid attribute combination").into());
        }
        let Some((elem, count)) = mma_frag_type(&eltype, &frag, m, n, k) else { return Err(String::from("invalid attribute combination").into()) };
        if is_kind(&elem, FloatKind::F64) && count == 1 {
            if !is_kind(res, FloatKind::F64) {
                return Err(String::from("expected destination type to be f64").into());
            }
            return Ok(());
        }
        if *res != struct_of(count, &format!("{elem}")) {
            return Err(format!("expected destination type is a structure of {count} elements of type '{elem}'").into());
        }
        Ok(())
    }
}

/// `nvvm.wmma.store`（`WMMAStoreOp::verify`）
pub struct WmmaStore;

type WmmaStoreArgs<'f> = (&'f ValueId, &'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Vec<ValueId>);

impl Constraint<WmmaStoreArgs<'_>> for WmmaStore {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (ptr, m, n, k, eltype, args): WmmaStoreArgs<'_>) -> Result<(), crate::VerifyMsg> {
        if !matches!(space(ssa.value(*ptr).ty()), Some(0 | 1 | 3)) {
            return Err(String::from("expected operands to be a source pointer in memory space 0, 1, 3").into());
        }
        let (m, n, k, eltype) = (attr_i64(m), attr_i64(n), attr_i64(k), enum_text(eltype));
        if !super::mma_tables::WMMA_STORE.iter().any(|r| *r == (m, n, k, "d", eltype.as_str())) {
            return Err(String::from("invalid attribute combination").into());
        }
        let Some((elem, count)) = mma_frag_type(&eltype, "c", m, n, k) else { return Err(String::from("invalid attribute combination").into()) };
        if args.len() != count {
            return Err(format!("expected {count} data operands").into());
        }
        if args.iter().any(|v| *ssa.value(*v).ty() != elem) {
            return Err(format!("expected data operands of type '{elem}'").into());
        }
        Ok(())
    }
}

/// `nvvm.wmma.mma`（`WMMAMmaOp::verify`）
pub struct WmmaMma;

type WmmaMmaArgs<'f> = (&'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Vec<ValueId>, &'f Type<'static>);

impl Constraint<WmmaMmaArgs<'_>> for WmmaMma {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (m, n, k, ea, eb, args, res): WmmaMmaArgs<'_>) -> Result<(), crate::VerifyMsg> {
        let (m, n, k, ea, eb) = (attr_i64(m), attr_i64(n), attr_i64(k), enum_text(ea), enum_text(eb));
        if !super::mma_tables::WMMA_MMA.iter().any(|r| *r == (m, n, k, ea.as_str(), eb.as_str())) {
            return Err(String::from("invalid attribute combination").into());
        }
        let frags = [mma_frag_type(&ea, "a", m, n, k), mma_frag_type(&ea, "b", m, n, k), mma_frag_type(&eb, "c", m, n, k)];
        let [Some(fa), Some(fb), Some(fc)] = frags else { return Err(String::from("invalid attribute combination").into()) };
        let want: Vec<&Type<'static>> = [&fa, &fb, &fc].iter().flat_map(|(t, n)| core::iter::repeat_n(t, *n)).collect();
        if args.len() != want.len() {
            return Err(format!("expected {} arguments", want.len()).into());
        }
        if let Some(i) = args.iter().zip(&want).position(|(v, t)| ssa.value(*v).ty() != *t) {
            return Err(format!("expected argument {i} to be of type '{}'", want[i]).into());
        }
        if *res != struct_of(fc.1, &format!("{}", fc.0)) {
            return Err(format!("expected destination type is a structure of {} elements of type '{}'", fc.1, fc.0).into());
        }
        Ok(())
    }
}

// 方言自己的类型约束与属性约束（td 里匿名或自定的约束，`gen_types` / `gen_attrs` 译不出的几处）。

/// `LLVMStructType`：字面或具名的 `!llvm.struct`
#[allow(non_camel_case_types)]
pub struct LLVMStructType;

impl TypeConstraint for LLVMStructType {
    fn holds(ty: &Type<'_>) -> bool {
        ty.extended().is_some_and(|e| &*e.name == "llvm.struct")
    }

    fn summary() -> String {
        String::from("LLVM struct type")
    }
}

/// 一维 vector，元素满足 `elem`，元素个数在 `lens` 里
fn vec_of(ty: &Type<'_>, elem: impl Fn(&Type<'_>) -> bool, lens: &[i64]) -> bool {
    ty.shaped().is_some_and(|s| s.kind == mlircontext::ShapedKind::Vector && s.shape.as_ref().is_some_and(|d| !d.is_empty()) && elem(&s.elem)) && lens.contains(&vec_len(ty))
}

/// tcgen05.ld 的结果 / st 的值：`VectorOfLengthAndType<[1, 2, 4, .., 128], [I32]>`
#[allow(non_camel_case_types)]
pub struct Tcgen05LdStVector;

impl TypeConstraint for Tcgen05LdStVector {
    fn holds(ty: &Type<'_>) -> bool {
        vec_of(ty, |e| int_w(e, 32), &[1, 2, 4, 8, 16, 32, 64, 128])
    }

    fn summary() -> String {
        String::from("vector of 32-bit signless integer values of length 1/2/4/8/16/32/64/128")
    }
}

/// tcgen05.ld.red 的数据：`VectorOfLengthAndType<[2, 4, .., 128], [I32, F32]>`
#[allow(non_camel_case_types)]
pub struct Tcgen05LdRedVector;

impl TypeConstraint for Tcgen05LdRedVector {
    fn holds(ty: &Type<'_>) -> bool {
        vec_of(ty, |e| int_w(e, 32) || is_kind(e, FloatKind::F32), &[2, 4, 8, 16, 32, 64, 128])
    }

    fn summary() -> String {
        String::from("vector of 32-bit signless integer or 32-bit float values of length 2/4/8/16/32/64/128")
    }
}

/// 名为 `#nvvm.<mnemonic><..>` 或 `#nvvm<mnemonic ..>` 的枚举属性
fn nvvm_enum(a: &Attribute<'_>, mnemonic: &str) -> bool {
    let Attribute::Extended { ext, .. } = a else { return false };
    if ext.name.strip_prefix("nvvm.") == Some(mnemonic) {
        return true;
    }
    &*ext.name == "nvvm" && ext.inner().and_then(|s| s.strip_prefix(mnemonic)).is_some_and(|r| r.starts_with(' '))
}

// 一族 nvvm 枚举属性约束（名字同 ODS）
#[allow(non_camel_case_types)]
pub struct NVVM_GridDepActionAttr;
#[allow(non_camel_case_types)]
pub struct NVVM_MemScopeKindAttr;
#[allow(non_camel_case_types)]
pub struct NVVM_Tcgen05FenceKindAttr;
#[allow(non_camel_case_types)]
pub struct NVVM_Tcgen05WaitKindAttr;
#[allow(non_camel_case_types)]
pub struct NVVM_MatchSyncKindAttr;
#[allow(non_camel_case_types)]
pub struct NVVM_ShflKindAttr;
#[allow(non_camel_case_types)]
pub struct NVVM_ReductionKindAttr;

impl crate::AttrConstraint for NVVM_GridDepActionAttr {
    fn holds(a: &Attribute<'_>) -> bool {
        nvvm_enum(a, "grid_dep_action")
    }

    fn summary() -> String {
        String::from("Action kind for grid dependency control")
    }
}

impl crate::AttrConstraint for NVVM_MemScopeKindAttr {
    fn holds(a: &Attribute<'_>) -> bool {
        nvvm_enum(a, "mem_scope")
    }

    fn summary() -> String {
        String::from("NVVM Memory Scope kind")
    }
}

impl crate::AttrConstraint for NVVM_Tcgen05FenceKindAttr {
    fn holds(a: &Attribute<'_>) -> bool {
        nvvm_enum(a, "tcgen05_fence")
    }

    fn summary() -> String {
        String::from("NVVM Tcgen05 fence kind")
    }
}

impl crate::AttrConstraint for NVVM_Tcgen05WaitKindAttr {
    fn holds(a: &Attribute<'_>) -> bool {
        nvvm_enum(a, "tcgen05_wait")
    }

    fn summary() -> String {
        String::from("NVVM Tcgen05 wait kind")
    }
}

impl crate::AttrConstraint for NVVM_MatchSyncKindAttr {
    fn holds(a: &Attribute<'_>) -> bool {
        nvvm_enum(a, "match_sync_kind")
    }

    fn summary() -> String {
        String::from("NVVM match sync kind")
    }
}

impl crate::AttrConstraint for NVVM_ShflKindAttr {
    fn holds(a: &Attribute<'_>) -> bool {
        nvvm_enum(a, "shfl_kind")
    }

    fn summary() -> String {
        String::from("NVVM shuffle kind")
    }
}

impl crate::AttrConstraint for NVVM_ReductionKindAttr {
    fn holds(a: &Attribute<'_>) -> bool {
        nvvm_enum(a, "reduction_kind")
    }

    fn summary() -> String {
        String::from("NVVM Reduction Kind attribute")
    }
}
