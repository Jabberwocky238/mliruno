//! nvvm 方言自己的结构约束（`NVVMDialect.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4 / 12.17.3）。
//! 报错同上游（`Dialect/LLVMIR/invalid.mlir`、`Target/LLVMIR/nvvmir-invalid.mlir`、`Target/LLVMIR/nvvm/*invalid*.mlir`）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, FloatKind, OpId, Type, ValueId};

use crate::{Constraint, LLVM_PointerInAddressSpace, SsaCfg, TypeConstraint};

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
    i64::try_from(a.int().ok()?).ok()
}

/// 指针在 `!llvm.ptr<N>` 地址空间（上游 `isPtrInAddrSpace`）
fn in_space<const N: u32>(ssa: &SsaCfg<'_>, v: ValueId) -> bool {
    LLVM_PointerInAddressSpace::<N>::holds(ssa.value(v).ty())
}

fn is_kind(t: &Type<'_>, k: FloatKind) -> bool {
    *t == Type::Float(k)
}

/// 上游 `cpAsyncBulkTensorCommonVerifier`
fn tensor_common(dims: usize, im2col: bool, offsets: usize) -> Result<(), String> {
    if !(1..=5).contains(&dims) {
        return Err(String::from("expects coordinates between 1 to 5 dimension"));
    }
    if im2col {
        if dims < 3 {
            return Err(String::from("to use im2col mode, the tensor has to be at least 3-dimensional"));
        }
        if offsets != 0 && dims != offsets + 2 {
            return Err(String::from("im2col offsets must be 2 less than number of coordinates"));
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
    ) -> Result<(), String> {
        let mode = case(mode, "tile");
        if pred.is_some() {
            if mode != "tile" {
                return Err(String::from("Inline-ptx lowering supported only for Tile mode."));
            }
            if hint.is_some() {
                return Err(String::from("Inline-ptx lowering unsupported with L2 cache-hint."));
            }
        }
        match mode.as_str() {
            "tile" => tensor_common(coords.len(), false, 0),
            "im2col" => tensor_common(coords.len(), true, 0),
            _ if coords.len() != 5 => Err(String::from("Scatter4 mode expects 5 coordinates")),
            _ => Ok(()),
        }
    }
}

/// `cp.async.shared.global`（`CpAsyncOp::verify`）
pub struct CpAsync;

impl Constraint<(&Attribute<'static>, &Attribute<'static>)> for CpAsync {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (size, modifier): (&Attribute<'static>, &Attribute<'static>)) -> Result<(), String> {
        let m = case_of(modifier);
        let size = int(size).unwrap_or(0);
        if m != "cg" && m != "ca" {
            return Err(String::from("Only CG and CA cache modifiers are supported."));
        }
        if ![4, 8, 16].contains(&size) {
            return Err(String::from("expected byte size to be either 4, 8 or 16."));
        }
        if m == "cg" && size != 16 {
            return Err(String::from("CG cache modifier is only support for 16 bytes copy."));
        }
        Ok(())
    }
}

/// 上游 `verifyTMALoadParams`
fn tma_load(dims: usize, offsets: usize, mode: &str) -> Result<(), String> {
    if !(1..=5).contains(&dims) {
        return Err(String::from("expects coordinates between 1 to 5 dimension"));
    }
    let check = |im2col: bool, want: usize| -> Result<(), String> {
        if im2col && dims < 3 {
            return Err(format!("to use {mode} mode, the tensor has to be at least 3-dimensional"));
        }
        if offsets != want {
            return Err(format!(" im2col offsets expected {want} (provided {offsets})"));
        }
        Ok(())
    };
    match mode {
        "tile" => check(false, 0),
        "im2col" => check(true, dims - 2),
        "im2col_w" | "im2col_w_128" => check(true, 2),
        _ if dims == 5 => check(false, 0),
        _ => Err(String::from("Gather4 mode expects 5 coordinates")),
    }
}

/// `cp.async.bulk.tensor.prefetch`（`CpAsyncBulkTensorPrefetchOp::verify`）
pub struct TensorPrefetch;

impl Constraint<(&Vec<ValueId>, &Vec<ValueId>, &Option<Attribute<'static>>)> for TensorPrefetch {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (coords, offsets, mode): (&Vec<ValueId>, &Vec<ValueId>, &Option<Attribute<'static>>)) -> Result<(), String> {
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
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (dst, coords, offsets, multicast, mode, cta_only, group, pred): TensorLoadArgs<'_>) -> Result<(), String> {
        let mode = case(mode, "tile");
        let cta_only = flag(cta_only);
        if pred.is_some() {
            if cta_only {
                return Err(String::from("Predicate is supported only for shared::cluster mode."));
            }
            if mode != "tile" && mode != "im2col" {
                return Err(String::from("Predicate is supported only for Tile and Im2col modes."));
            }
        } else {
            let ok = if cta_only { in_space::<3>(ssa, *dst) } else { in_space::<7>(ssa, *dst) };
            if !ok {
                return Err(String::from(if cta_only {
                    "Shared::cta destination requires address-space 3."
                } else {
                    "Shared::cluster destination requires address-space 7."
                }));
            }
            if cta_only {
                if multicast.is_some() {
                    return Err(String::from("Multicast is not supported with shared::cta mode."));
                }
                if group.is_some() {
                    return Err(String::from("CTAGroup is not supported with shared::cta mode."));
                }
            }
        }
        tma_load(coords.len(), offsets.len(), &mode)
    }
}

/// `cp.async.bulk.tensor.reduce`（`CpAsyncBulkTensorReduceOp::verify`）
pub struct TensorReduce;

impl Constraint<(&Option<Attribute<'static>>, &Vec<ValueId>)> for TensorReduce {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (mode, coords): (&Option<Attribute<'static>>, &Vec<ValueId>)) -> Result<(), String> {
        match case(mode, "tile").as_str() {
            "tile" => tensor_common(coords.len(), false, 0),
            "im2col" => tensor_common(coords.len(), true, 0),
            _ => Err(String::from("Scatter mode unsupported for CpAsyncBulkTensorReduceOp")),
        }
    }
}

/// `cp.async.bulk.shared.cluster.global`（`CpAsyncBulkGlobalToSharedClusterOp::verify`）
pub struct BulkLoad;

impl Constraint<(&ValueId, &Option<ValueId>)> for BulkLoad {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (dst, multicast): (&ValueId, &Option<ValueId>)) -> Result<(), String> {
        if in_space::<3>(ssa, *dst) && multicast.is_some() {
            return Err(String::from("Multicast is not supported with shared::cta mode."));
        }
        Ok(())
    }
}

/// 上游 `verifyMBarrierArriveLikeOp`
fn arrive_like(ssa: &SsaCfg<'_>, addr: ValueId, scope: &Option<Attribute<'static>>, has_ret: bool) -> Result<(), String> {
    let scope = case(scope, "cta");
    if scope != "cta" && scope != "cluster" {
        return Err(String::from("mbarrier scope must be either CTA or Cluster"));
    }
    if in_space::<7>(ssa, addr) && has_ret {
        return Err(String::from("mbarrier in shared_cluster space cannot return any value"));
    }
    Ok(())
}

/// `mbarrier.arrive` / `arrive_drop` / `arrive_drop.expect_tx`（带可选结果）
pub struct MBarrierArrive;

impl Constraint<(&ValueId, &Option<Attribute<'static>>, &Option<Type<'static>>)> for MBarrierArrive {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (addr, scope, res): (&ValueId, &Option<Attribute<'static>>, &Option<Type<'static>>)) -> Result<(), String> {
        arrive_like(ssa, *addr, scope, res.is_some())
    }
}

/// `mbarrier.expect_tx` / `complete_tx` / `test.wait` / `try_wait`（结果不算）
pub struct MBarrierScope;

impl Constraint<(&ValueId, &Option<Attribute<'static>>)> for MBarrierScope {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (addr, scope): (&ValueId, &Option<Attribute<'static>>)) -> Result<(), String> {
        arrive_like(ssa, *addr, scope, false)
    }
}

/// `mbarrier.arrive.expect_tx`（`MBarrierArriveExpectTxOp::verify`）
pub struct MBarrierArriveExpectTx;

type ExpectTxArgs<'f> = (&'f ValueId, &'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Option<ValueId>, &'f Option<Type<'static>>);

impl Constraint<ExpectTxArgs<'_>> for MBarrierArriveExpectTx {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (addr, scope, relaxed, pred, res): ExpectTxArgs<'_>) -> Result<(), String> {
        if pred.is_some() {
            if case(scope, "cta") != "cta" {
                return Err(String::from("mbarrier scope must be CTA when using predicate"));
            }
            if in_space::<7>(ssa, *addr) {
                return Err(String::from("mbarrier in shared_cluster space is not supported when using predicate"));
            }
            if res.is_some() {
                return Err(String::from("return-value is not supported when using predicate"));
            }
            if flag(relaxed) {
                return Err(String::from("mbarrier with relaxed semantics is not supported when using predicate"));
            }
        }
        arrive_like(ssa, *addr, scope, res.is_some())
    }
}

/// `convert.float.to.tf32`（`ConvertFloatToTF32Op::verify`）
pub struct ConvertToTf32;

impl Constraint<(&Option<Attribute<'static>>, &Option<Attribute<'static>>)> for ConvertToTf32 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (rnd, relu): (&Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), String> {
        match case(rnd, "none").as_str() {
            "rna" if flag(relu) => Err(String::from("Relu not supported with rna rounding mode.")),
            "rna" | "rn" | "rz" => Ok(()),
            _ => Err(String::from("Only {rn,rz,rna} rounding modes supported for ConvertFloatToTF32Op.")),
        }
    }
}

/// 只认几种目标类型的转换：第 `which` 种允许的类型与上游报错（f32x2→f6x2、f16x2→f8x2、f32x2→f4x2、f32x4→f8x4 / f6x4 / f4x4）
fn dst_rule(which: u8) -> (&'static [FloatKind], &'static str) {
    use FloatKind as K;
    match which {
        0 => (&[K::F6E2M3FN, K::F6E3M2FN], "Only f6E2M3FN and f6E3M2FN types are supported for conversions from f32x2 to f6x2."),
        1 => (&[K::F8E4M3FN, K::F8E5M2], "Only f8E4M3FN and f8E5M2 types are supported for conversions from f16x2 to f8x2."),
        2 => (&[K::F4E2M1FN], "Only f4E2M1FN type is supported for conversions from f32x2 to f4x2."),
        3 => (&[K::F8E4M3FN, K::F8E5M2], "Only f8E4M3FN and f8E5M2 types are supported for conversions from f32x4 to f8x4."),
        4 => (&[K::F6E2M3FN, K::F6E3M2FN], "Only f6E2M3FN and f6E3M2FN types are supported for conversions from f32x4 to f6x4."),
        _ => (&[K::F4E2M1FN], "Only f4E2M1FN type is supported for conversions from f32x4 to f4x4."),
    }
}

fn dst_in(which: u8, dst: &Type<'_>) -> Result<(), String> {
    let (ok, msg) = dst_rule(which);
    if !ok.iter().any(|k| is_kind(dst, *k)) {
        return Err(String::from(msg));
    }
    Ok(())
}

/// `ConvertF32x2ToF6x2Op::verify`
pub struct ConvertF32x2ToF6x2;

impl Constraint<(&Type<'static>,)> for ConvertF32x2ToF6x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dst,): (&Type<'static>,)) -> Result<(), String> {
        dst_in(0, dst)
    }
}

/// `ConvertF16x2ToF8x2Op::verify`
pub struct ConvertF16x2ToF8x2;

impl Constraint<(&Type<'static>,)> for ConvertF16x2ToF8x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dst,): (&Type<'static>,)) -> Result<(), String> {
        dst_in(1, dst)
    }
}

/// `ConvertF32x2ToF4x2Op::verify`
pub struct ConvertF32x2ToF4x2;

impl Constraint<(&Type<'static>,)> for ConvertF32x2ToF4x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dst,): (&Type<'static>,)) -> Result<(), String> {
        dst_in(2, dst)
    }
}

/// `ConvertF32x4ToF8x4Op::verify`
pub struct ConvertF32x4ToF8x4;

impl Constraint<(&Type<'static>,)> for ConvertF32x4ToF8x4 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dst,): (&Type<'static>,)) -> Result<(), String> {
        dst_in(3, dst)
    }
}

/// `ConvertF32x4ToF6x4Op::verify`
pub struct ConvertF32x4ToF6x4;

impl Constraint<(&Type<'static>,)> for ConvertF32x4ToF6x4 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dst,): (&Type<'static>,)) -> Result<(), String> {
        dst_in(4, dst)
    }
}

/// `ConvertF32x4ToF4x4Op::verify`
pub struct ConvertF32x4ToF4x4;

impl Constraint<(&Type<'static>,)> for ConvertF32x4ToF4x4 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (dst,): (&Type<'static>,)) -> Result<(), String> {
        dst_in(5, dst)
    }
}

/// f32x2 / bf16x2 → f8x2（`ConvertF32x2ToF8x2Op` / `ConvertBF16x2ToF8x2Op::verify`）；`FROM` 是报错里的源名
fn to_f8x2(from: &str, dst: &Type<'_>, rnd: &Option<Attribute<'static>>, sat: &Option<Attribute<'static>>, relu: bool) -> Result<(), String> {
    let (rnd, sat) = (case(rnd, "none"), case(sat, "none"));
    if is_kind(dst, FloatKind::F8E4M3FN) || is_kind(dst, FloatKind::F8E5M2) {
        if rnd != "rn" {
            return Err(format!("Only RN rounding mode is supported for conversions from {from} to f8E4M3FN and f8E5M2 types"));
        }
        if sat != "satfinite" {
            return Err(format!("Only SATFINITE saturation mode is supported for conversions from {from} to f8E4M3FN and f8E5M2 types"));
        }
        return Ok(());
    }
    if is_kind(dst, FloatKind::F8E8M0FNU) {
        if rnd != "rz" && rnd != "rp" {
            return Err(format!("Only RZ and RP rounding modes are supported for conversions from {from} to f8E8M0FNU type"));
        }
        if relu {
            return Err(String::from("relu not supported for conversions to f8E8M0FNU type"));
        }
        return Ok(());
    }
    Err(String::from("Only f8E4M3FN, f8E5M2, and f8E8M0FNU types are supported for conversions from f32x2 to f8x2"))
}

/// `convert.f32x2.to.f8x2`
pub struct ConvertF32x2ToF8x2;

type F8x2Args<'f> = (&'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Option<Attribute<'static>>, &'f Type<'static>);

impl Constraint<F8x2Args<'_>> for ConvertF32x2ToF8x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (rnd, sat, relu, dst): F8x2Args<'_>) -> Result<(), String> {
        to_f8x2("f32x2", dst, rnd, sat, flag(relu))
    }
}

/// `convert.bf16x2.to.f8x2`
pub struct ConvertBf16x2ToF8x2;

impl Constraint<F8x2Args<'_>> for ConvertBf16x2ToF8x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (rnd, sat, relu, dst): F8x2Args<'_>) -> Result<(), String> {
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
    ) -> Result<(), String> {
        if is_kind(src_ty, FloatKind::F8E8M0FNU) {
            if case(sat, "none") != "none" {
                return Err(String::from("Only NONE saturation mode is supported for conversions from f8E8M0FNU type"));
            }
            if scale.is_some() {
                return Err(String::from("scaleFactor not supported for conversions from f8E8M0FNU type"));
            }
            if flag(relu) {
                return Err(String::from("relu not supported for conversions from f8E8M0FNU type"));
            }
        }
        Ok(())
    }
}

/// `nvvm.prmt`（`PermuteOp::verify`）
pub struct Permute;

impl Constraint<(&Option<ValueId>, &Attribute<'static>)> for Permute {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (hi, mode): (&Option<ValueId>, &Attribute<'static>)) -> Result<(), String> {
        let m = case_of(mode);
        let needs = matches!(m.as_str(), "default" | "f4e" | "b4e");
        if needs && hi.is_none() {
            return Err(format!("mode '{m}' requires 'hi' operand."));
        }
        if !needs && hi.is_some() {
            return Err(format!("mode '{m}' does not accept 'hi' operand."));
        }
        Ok(())
    }
}

/// f32x2 → f16x2 / bf16x2（`verifyConvertF32x2ToFP16x2Op`）
fn to_fp16x2(dst: &str, bits: &Option<ValueId>, rnd: &Option<Attribute<'static>>) -> Result<(), String> {
    let rnd = case(rnd, "none");
    if !["rn", "rz", "rs"].contains(&rnd.as_str()) {
        return Err(format!("Only RN, RZ, and RS rounding modes are supported for conversions from f32x2 to {dst}."));
    }
    if rnd == "rs" && bits.is_none() {
        return Err(String::from("random_bits is required for RS rounding mode."));
    }
    if rnd != "rs" && bits.is_some() {
        return Err(String::from("random_bits not supported for RN and RZ rounding modes."));
    }
    Ok(())
}

/// `ConvertF32x2ToF16x2Op::verify`
pub struct ConvertF32x2ToF16x2;

impl Constraint<(&Option<ValueId>, &Option<Attribute<'static>>)> for ConvertF32x2ToF16x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (bits, rnd): (&Option<ValueId>, &Option<Attribute<'static>>)) -> Result<(), String> {
        to_fp16x2("f16x2", bits, rnd)
    }
}

/// `ConvertF32x2ToBf16x2Op::verify`
pub struct ConvertF32x2ToBf16x2;

impl Constraint<(&Option<ValueId>, &Option<Attribute<'static>>)> for ConvertF32x2ToBf16x2 {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (bits, rnd): (&Option<ValueId>, &Option<Attribute<'static>>)) -> Result<(), String> {
        to_fp16x2("bf16x2", bits, rnd)
    }
}

/// `nvvm.st.bulk`（`BulkStoreOp::verify`）
pub struct BulkStore;

impl Constraint<(&Option<Attribute<'static>>,)> for BulkStore {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (init,): (&Option<Attribute<'static>>,)) -> Result<(), String> {
        let v = init.as_ref().and_then(int).unwrap_or(0);
        if v != 0 {
            return Err(format!("only 0 is supported for initVal, got {v}"));
        }
        Ok(())
    }
}

/// `nvvm.pmevent`（`PMEventOp::verify`）
pub struct PmEvent;

impl Constraint<(&Option<Attribute<'static>>, &Option<Attribute<'static>>)> for PmEvent {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (mask, id): (&Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), String> {
        match (mask, id) {
            (None, None) => Err(String::from("either `id` or `mask` must be set")),
            (Some(_), Some(_)) => Err(String::from("`id` and `mask` cannot be set at the same time")),
            (_, Some(i)) if int(i).is_some_and(|v| !(0..=15).contains(&v)) => Err(String::from("`id` must be between 0 and 15")),
            _ => Ok(()),
        }
    }
}
