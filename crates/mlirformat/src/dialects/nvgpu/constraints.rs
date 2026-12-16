//! nvgpu 方言自己的结构约束（`NVGPUDialect.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3）。
//! 报错文字同上游（不带 op 名，由宏加）。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, FloatKind, MemRefType, OpId, ShapedKind, Type, ValueId};

use crate::{Constraint, SsaCfg, VerifyMsg};

/// 上游 `kWarpSize`
const WARP_SIZE: i64 = 32;
/// 上游 `kSharedMemoryAddressSpace`
const SHARED_MEMORY: i64 = 3;
/// 上游 `kMaxTMADimension`
const MAX_TMA_DIMENSION: i64 = 256;
/// 上游 `kMaxTMATensorDimension`
const MAX_TMA_TENSOR_DIMENSION: usize = 5;
/// 上游 `kTMALastdimByte`
const TMA_LASTDIM_BYTE: i64 = 16;
/// 上游 `kWgmmaSizeM`
const WGMMA_SIZE_M: i64 = 64;

/// 上游 `NVGPUDialect::hasSharedMemoryAddressSpace`：地址空间是整数 3 或 `#gpu.address_space<workgroup>`
fn shared(ty: &Type<'_>) -> bool {
    let Ok(m) = MemRefType::try_from(ty) else { return false };
    match m.memory_space() {
        Some(Attribute::Int { lit, .. }) => lit.parse::<i64>().ok() == Some(SHARED_MEMORY),
        Some(a) => a.case_of("gpu.address_space") == Some("workgroup"),
        None => false,
    }
}

/// 元素的位宽（整数、浮点）
fn elem_bits(ty: &Type<'_>) -> i64 {
    ty.element_type().bit_width().map_or(0, i64::from)
}

/// 静态形状（动态维记作 -1）
fn shape(ty: &Type<'_>) -> Vec<i64> {
    ty.dims().unwrap_or_default()
}

fn is_vector(ty: &Type<'_>) -> bool {
    ty.shaped().is_some_and(|s| s.kind == ShapedKind::Vector)
}

fn float(ty: &Type<'_>, k: FloatKind) -> bool {
    *ty == Type::Float(k)
}

fn int(ty: &Type<'_>, w: u32) -> bool {
    ty.int_width().is_some_and(|(x, _)| x == w)
}

/// 最内维步长为 1（上游 `MemRefType::isLastDimUnitStride`）
fn last_dim_unit_stride(ty: &Type<'_>) -> bool {
    let Ok(m) = MemRefType::try_from(ty) else { return false };
    m.strides_and_offset().is_none_or(|(s, _)| s.last().is_none_or(|&x| x == 1))
}

/// nvgpu 类型正文 `key = value, ..` 里 `key` 的值（只看顶层逗号）
fn param<'b>(ty: &'b Type<'_>, key: &str) -> Option<&'b str> {
    let Type::Extended(e) = ty else { return None };
    let body = e.body.as_deref()?;
    let body = body.trim().strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body);
    let mut depth = 0i32;
    let mut start = 0usize;
    let mut parts = Vec::new();
    for (i, c) in body.char_indices() {
        match c {
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&body[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&body[start..]);
    parts.into_iter().find_map(|p| {
        let (k, v) = p.split_once('=')?;
        (k.trim() == key).then(|| v.trim())
    })
}

/// `!nvgpu.tensormap.descriptor` / `!nvgpu.warpgroup.descriptor` 的 `tensor`（memref）
fn tensor_of(ty: &Type<'_>) -> Option<Type<'static>> {
    crate::text::parse_type(param(ty, "tensor")?).ok()
}

/// `!nvgpu.warpgroup.accumulator` 的 `fragmented`（vector）
fn fragmented(ty: &Type<'_>) -> Option<Type<'static>> {
    crate::text::parse_type(param(ty, "fragmented")?).ok()
}

/// 上游 `getSwizzleBytes`
fn swizzle_bytes(kind: &str) -> i64 {
    match kind {
        "swizzle_32b" => 32,
        "swizzle_64b" => 64,
        "swizzle_128b" => 128,
        _ => 0,
    }
}

/// 上游 `verifyTmaDescriptorWithMemref`：描述符本身，以及（给了时）与目的 / 源 memref 的一致
fn tma_descriptor(desc: &Type<'_>, memref: Option<&Type<'_>>) -> Result<(), crate::VerifyMsg> {
    let Some(d) = tensor_of(desc) else { return Ok(()) };
    let interleave = param(desc, "interleave").unwrap_or("none").to_ascii_lowercase();
    if !matches!(interleave.as_str(), "none" | "interleave_none") {
        return Err(VerifyMsg::plain(String::from("Interleave options are not supported yet.")));
    }
    if !shared(&d) {
        return Err(VerifyMsg::plain(String::from("the tensor map descriptor has incorrect address space, it must be shared memory address space.")));
    }
    let ds = shape(&d);
    if ds.iter().any(|&x| x < 0) {
        return Err(VerifyMsg::plain(String::from("the tensor map descriptor must be static shaped")));
    }
    for &dim in &ds {
        if dim <= 0 || dim > MAX_TMA_DIMENSION {
            return Err(VerifyMsg::plain(format!("the tensor map descriptor must have dimensions between 1 and {MAX_TMA_DIMENSION} but it is {dim}")));
        }
    }
    let swizzle = param(desc, "swizzle").unwrap_or("none").to_ascii_lowercase();
    if ds.len() > 1 && !matches!(swizzle.as_str(), "none" | "swizzle_none") {
        let last = elem_bits(&d) * ds.last().copied().unwrap_or(0) / 8;
        let expect = swizzle_bytes(&swizzle);
        if last != expect {
            return Err(VerifyMsg::plain(format!("the tensormap descriptor must have last dimension of {expect} bytes but it is {last} bytes")));
        }
    }
    let Some(m) = memref else { return Ok(()) };
    if d.element_type() != m.element_type() {
        return Err(VerifyMsg::plain(String::from("the element type of tensor map descriptor and memref must be same")));
    }
    if !shared(m) {
        return Err(VerifyMsg::plain(String::from("the destination memref has incorrect address space, it must be shared memory address space.")));
    }
    let ms = shape(m);
    if ms.iter().any(|&x| x < 0) {
        return Err(VerifyMsg::plain(String::from("the destination memref must be static shaped")));
    }
    if ms.len() != ds.len() {
        return Err(VerifyMsg::plain(String::from("the shape of tensor map descriptor and memref must have same rank")));
    }
    if ms != ds {
        return Err(VerifyMsg::plain(format!("memref and tensor map shapes mismatch {d} != {m}")));
    }
    let last = ds.last().copied().unwrap_or(0) * elem_bits(&d) / 8;
    if last % TMA_LASTDIM_BYTE != 0 {
        return Err(VerifyMsg::plain(String::from("the bytes in the last dimension of the tensor map must be a multiple of 16")));
    }
    Ok(())
}

/// `nvgpu.device_async_copy`：`DeviceAsyncCopyOp::verify`
pub struct DeviceAsyncCopy;

impl Constraint<(&ValueId, &Vec<ValueId>, &ValueId, &Vec<ValueId>, &Attribute<'static>, &bool)> for DeviceAsyncCopy {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (dst, dst_indices, src, src_indices, dst_elements, bypass_l1): (&ValueId, &Vec<ValueId>, &ValueId, &Vec<ValueId>, &Attribute<'static>, &bool)) -> Result<(), crate::VerifyMsg> {
        let (s, d) = (ssa.value(*src).ty(), ssa.value(*dst).ty());
        if !last_dim_unit_stride(s) {
            return Err(String::from("source memref most minor dim must have unit stride").into());
        }
        if !last_dim_unit_stride(d) {
            return Err(String::from("destination memref most minor dim must have unit stride").into());
        }
        if !shared(d) {
            return Err(VerifyMsg::plain(format!("destination memref must have a memory space attribute of IntegerAttr({SHARED_MEMORY}) or gpu::AddressSpaceAttr(Workgroup)")));
        }
        if d.element_type() != s.element_type() {
            return Err(String::from("source and destination must have the same element type").into());
        }
        if shape(s).len() != src_indices.len() {
            return Err(format!("expected {} source indices, got {}", shape(s).len(), src_indices.len()).into());
        }
        if shape(d).len() != dst_indices.len() {
            return Err(format!("expected {} destination indices, got {}", shape(d).len(), dst_indices.len()).into());
        }
        let n = dst_elements.int().map_or(0, |v| v as i64);
        let w = elem_bits(d);
        let bytes = w * n / 8;
        if !matches!(bytes, 4 | 8 | 16) {
            let mut m = format!("Requested copy elements is {n} with width {w}. But copy elements could be one of ");
            if w > 0 {
                if 32 / w > 0 {
                    m += &format!("{}, ", 32 / w);
                }
                if 64 / w > 0 {
                    m += &format!("{}, ", 64 / w);
                }
                if 128 / w > 0 {
                    m += &format!("{}.", 128 / w);
                }
            }
            return Err(VerifyMsg::plain(m));
        }
        if *bypass_l1 && bytes != 16 {
            let req = if w > 0 { 16 * 8 / w } else { 0 };
            return Err(format!("bypassL1 does not satify alignment for '{d}' with destination element {n}. Unset bypassL1, or set destination element to {req}").into());
        }
        Ok(())
    }
}

/// 上游 `verifyMmaSyncOp`（`mma.sync` 与 `mma.sp.sync` 共用）
fn mma_sync(ssa: &SsaCfg<'_>, a: ValueId, b: ValueId, c: ValueId, mma_shape: &Attribute<'_>, tf32: bool, sparse: bool) -> Result<(), crate::VerifyMsg> {
    let shape3 = mma_shape.int_values().unwrap_or_default();
    if shape3.len() != 3 {
        return Err(String::from("mmaShape must have exactly 3 elements").into());
    }
    let (at, bt, ct) = (ssa.value(a).ty(), ssa.value(b).ty(), ssa.value(c).ty());
    let (ash, bsh, csh) = (shape(at), shape(bt), shape(ct));
    let ae = at.element_type();
    if sparse && float(ae, FloatKind::F64) {
        return Err(VerifyMsg::plain(String::from("f64 is not supported for sparse mode")));
    }
    let (shape_m, shape_n) = (8i64, 8i64);
    let (shape_k, num_a, num_b) = if float(ae, FloatKind::F64) {
        (4, 1, 1)
    } else if float(ae, FloatKind::F32) || float(ae, FloatKind::BF16) || float(ae, FloatKind::F16) || int(ae, 8) || int(ae, 4) {
        let w = elem_bits(at).max(1);
        (128 / w, 32 / w, 32 / w)
    } else {
        return Err(VerifyMsg::plain(String::from("expected input data type (i4,i8,f16,bf16,tf32,f64) supported by nvgpu.mma.sync").replace("nvgpu.mma.sync", if sparse { "nvgpu.mma.sp.sync" } else { "nvgpu.mma.sync" })));
    };
    if ash.len() != 2 {
        return Err(VerifyMsg::plain(String::from("matrixA must be 2 dimensional vector")));
    }
    if bsh.len() != 2 {
        return Err(VerifyMsg::plain(String::from("matrixB must be 2 dimensional vector")));
    }
    if csh.len() != 2 {
        return Err(VerifyMsg::plain(String::from("matrixC must be 2 dimensional vector")));
    }
    let (m, n, k) = (shape3[0], shape3[1], shape3[2]);
    let factor = if sparse { 2 } else { 1 };
    if ash[0] * ash[1] * WARP_SIZE != m * k / factor {
        return Err(format!("expected {} warp-wide matrix A elements", m * k).into());
    }
    if bsh[0] * bsh[1] * WARP_SIZE != k * n {
        return Err(format!("expected {} warp-wide matrix B elements", k * n).into());
    }
    if csh[0] * csh[1] * WARP_SIZE != m * n {
        return Err(format!("expected {} warp-wide matrix C elements", m * n).into());
    }
    if tf32 && !float(ae, FloatKind::F32) {
        return Err(String::from("expected tf32 tensor cores only for F32 operands").into());
    }
    let (mt, nt, kt) = (m / shape_m, n / shape_n, k / shape_k);
    if ash[0] != mt * kt / factor || ash[1] != num_a {
        return Err(format!("expected matrix A to be shaped ({} x {num_a})", mt * kt).into());
    }
    if bsh[0] != kt * nt || bsh[1] != num_b {
        return Err(format!("expected matrix B to be shaped ({} x {num_b})", kt * nt).into());
    }
    if csh[0] != mt * nt || csh[1] != 2 {
        return Err(format!("expected matrix C to be shaped ({} x 2)", mt * nt).into());
    }
    Ok(())
}

/// `nvgpu.mma.sync`：`MmaSyncOp::verify`
pub struct MmaSync;

impl Constraint<(&ValueId, &ValueId, &ValueId, &Attribute<'static>, &bool)> for MmaSync {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (a, b, c, s, tf32): (&ValueId, &ValueId, &ValueId, &Attribute<'static>, &bool)) -> Result<(), crate::VerifyMsg> {
        mma_sync(ssa, *a, *b, *c, s, *tf32, false)
    }
}

/// `nvgpu.mma.sp.sync`：`MmaSparseSyncOp::verify`
pub struct MmaSparseSync;

impl Constraint<(&ValueId, &ValueId, &ValueId, &Attribute<'static>, &Option<Attribute<'static>>, &bool)> for MmaSparseSync {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (a, b, c, s, selector, tf32): (&ValueId, &ValueId, &ValueId, &Attribute<'static>, &Option<Attribute<'static>>, &bool)) -> Result<(), crate::VerifyMsg> {
        if selector.as_ref().and_then(|x| x.int_value()).unwrap_or(0) > 1 {
            return Err(String::from("sparsity selector should be 0 or 1").into());
        }
        mma_sync(ssa, *a, *b, *c, s, *tf32, true)
    }
}

/// 上游 `PredOpTrait<"matrixA and matrixB have same element type", ..>`（`mma.sync` / `mma.sp.sync`）
pub struct SameAbElement;

impl Constraint<(&ValueId, &ValueId)> for SameAbElement {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (a, b): (&ValueId, &ValueId)) -> Result<(), crate::VerifyMsg> {
        if ssa.value(*a).ty().element_type() == ssa.value(*b).ty().element_type() {
            Ok(())
        } else {
            Err(String::from("failed to verify that matrixA and matrixB have same element type").into())
        }
    }
}

/// `nvgpu.ldmatrix`：`LdMatrixOp::verify` 与 `PredOpTrait<"srcMemref and res have same element type">`
pub struct LdMatrix;

impl Constraint<(&ValueId, &Attribute<'static>, &Attribute<'static>, &Type<'static>)> for LdMatrix {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, transpose, num_tiles, res): (&ValueId, &Attribute<'static>, &Attribute<'static>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let src = ssa.value(*src).ty();
        if src.element_type() != res.element_type() {
            return Err(String::from("failed to verify that srcMemref and res have same element type").into());
        }
        let w = elem_bits(res);
        let per32 = if w > 0 { 32 / w } else { 0 };
        let rs = shape(res);
        if !shared(src) {
            return Err(VerifyMsg::plain(format!("expected nvgpu.ldmatrix srcMemref must have a memory space attribute of IntegerAttr({SHARED_MEMORY}) or gpu::AddressSpaceAttr(Workgroup)")));
        }
        if w > 32 {
            return Err(VerifyMsg::plain(String::from("nvgpu.ldmatrix works for 32b or lower")));
        }
        if transpose.as_bool() == Some(true) && w != 16 {
            return Err(VerifyMsg::plain(String::from("nvgpu.ldmatrix transpose works only at 16b granularity")));
        }
        if rs.len() != 2 {
            return Err(VerifyMsg::plain(String::from("results must be 2 dimensional vector")));
        }
        if rs[1] != per32 {
            return Err(VerifyMsg::plain(format!("expected vector register shape[1] = {per32}")));
        }
        if rs[0] != num_tiles.int().map_or(-1, |v| v as i64) {
            return Err(VerifyMsg::plain(String::from("expected vector register shape[0] and numTiles to match")));
        }
        Ok(())
    }
}

/// `nvgpu.tma.async.load` / `nvgpu.tma.async.store`：`TmaAsyncLoadOp::verify` / `TmaAsyncStoreOp::verify`
pub struct TmaAsync;

impl Constraint<(&ValueId, &ValueId, &Vec<ValueId>)> for TmaAsync {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (memref, desc, coordinates): (&ValueId, &ValueId, &Vec<ValueId>)) -> Result<(), crate::VerifyMsg> {
        let desc = ssa.value(*desc).ty();
        tma_descriptor(desc, Some(ssa.value(*memref).ty()))?;
        if coordinates.len() > MAX_TMA_TENSOR_DIMENSION {
            return Err(VerifyMsg::plain(format!("Maximum {MAX_TMA_TENSOR_DIMENSION} coordinates are supported.")));
        }
        if tensor_of(desc).is_some_and(|t| shape(&t).len() != coordinates.len()) {
            return Err(VerifyMsg::plain(String::from("number of coordinates do not match with the rank of tensor descriptor map.")));
        }
        Ok(())
    }
}

/// `nvgpu.tma.create.descriptor`：`TmaCreateDescriptorOp::verify`
pub struct TmaCreateDescriptor;

impl Constraint<(&Vec<ValueId>, &Type<'static>)> for TmaCreateDescriptor {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (box_dimensions, tensor_map): (&Vec<ValueId>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        if box_dimensions.len() > MAX_TMA_TENSOR_DIMENSION {
            return Err(VerifyMsg::plain(format!("Maximum {MAX_TMA_TENSOR_DIMENSION} coordinates are supported.")));
        }
        tma_descriptor(tensor_map, None)
    }
}

/// `nvgpu.warpgroup.generate.descriptor`：`WarpgroupGenerateDescriptorOp::verify`
pub struct WarpgroupGenerateDescriptor;

impl Constraint<(&ValueId,)> for WarpgroupGenerateDescriptor {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (tensor_map,): (&ValueId,)) -> Result<(), crate::VerifyMsg> {
        let t = ssa.value(*tensor_map).ty();
        tma_descriptor(t, None)?;
        if param(t, "swizzle").map(str::to_ascii_lowercase).as_deref() != Some("swizzle_128b") {
            return Err(VerifyMsg::plain(String::from("supports only swizzle_128b is supported for the time being")));
        }
        if !matches!(param(t, "interleave").map(str::to_ascii_lowercase).as_deref(), None | Some("none") | Some("interleave_none")) {
            return Err(VerifyMsg::plain(String::from("supports only none is supported for the time being")));
        }
        Ok(())
    }
}

/// 上游 `isAllowedWGMMADataType`
fn wgmma_types(d: &Type<'_>, a: &Type<'_>, b: &Type<'_>) -> bool {
    let f8 = |t: &Type<'_>| float(t, FloatKind::F8E5M2) || float(t, FloatKind::F8E4M3FN);
    let d32_16 = float(d, FloatKind::F32) || float(d, FloatKind::F16);
    (float(a, FloatKind::F16) && float(b, FloatKind::F16) && d32_16)
        || (float(a, FloatKind::TF32) && float(b, FloatKind::TF32) && float(d, FloatKind::F32))
        || (int(a, 16) && int(b, 16) && int(d, 32))
        || (int(a, 1) && int(b, 1) && int(d, 32))
        || (float(a, FloatKind::BF16) && float(b, FloatKind::BF16) && d32_16)
        || (f8(a) && f8(b) && d32_16)
}

/// 上游 `isAllowedSizeN`
fn wgmma_n(n: i64, a: &Type<'_>) -> bool {
    let long = (8..=256).step_by(8).any(|x| x == n);
    let short = [8, 16, 24, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256].contains(&n);
    let fl = float(a, FloatKind::BF16) || float(a, FloatKind::F16) || float(a, FloatKind::F32) || float(a, FloatKind::TF32) || float(a, FloatKind::F8E5M2) || float(a, FloatKind::F8E4M3FN);
    (fl && long) || ((int(a, 8) || int(a, 1)) && short)
}

/// `nvgpu.warpgroup.mma`：`WarpgroupMmaOp::verify`
pub struct WarpgroupMma;

impl Constraint<(&ValueId, &ValueId, &bool, &bool, &ValueId, &Type<'static>)> for WarpgroupMma {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (da, db, ta, tb, c, d): (&ValueId, &ValueId, &bool, &bool, &ValueId, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        if *ta && !*tb {
            return Err(String::from("supports non-transpose A (Row Major) and transpose B (Column Major) for the time being ").into());
        }
        let (Some(a), Some(b), Some(mc), Some(md)) = (tensor_of(ssa.value(*da).ty()), tensor_of(ssa.value(*db).ty()), fragmented(ssa.value(*c).ty()), fragmented(d)) else { return Ok(()) };
        if mc != md {
            return Err(String::from("type of matrix C and matrix D must be the same").into());
        }
        let (sa, sb, sc) = (shape(&a), shape(&b), shape(&mc));
        if sa.len() != 2 || sb.len() != 2 || sc.len() != 2 || shape(&md).len() != 2 {
            return Err(String::from("has matrices A, B, C and D, they must be 2 dimensional").into());
        }
        if sa[1] != sb[0] {
            return Err(format!("2nd dim matrix-A ({})!= 1st dim matrix-B ({} )", sa[1], sb[0]).into());
        }
        if sa[0] != sc[0] {
            return Err(format!("1st dim matrix-A ( {} )!= 1st dim matrix-C ( {} )", sa[0], sc[0]).into());
        }
        if sb[1] != sc[1] {
            return Err(format!("2nd dim matrix-B ( {} ) != 2nd dim matrix-C ( {} )", sb[1], sc[1]).into());
        }
        let (ec, ea, eb) = (mc.element_type(), a.element_type(), b.element_type());
        if !wgmma_types(ec, ea, eb) {
            return Err(format!("'{ec}' += '{ea}' * '{eb}', it is not supported.").into());
        }
        if !wgmma_n(sb[1], ea) {
            return Err(format!("has input type '{b}' n is set to {}, it is not supported", sb[1]).into());
        }
        if !float(ec, FloatKind::F32) && !float(ea, FloatKind::F16) && !float(ea, FloatKind::BF16) {
            return Err(format!("hit a limitation: '{ec}' += '{ea}' * '{eb}', it is not supported yet").into());
        }
        Ok(())
    }
}

/// `nvgpu.warpgroup.mma.store`：`WarpgroupMmaStoreOp::verify`
pub struct WarpgroupMmaStore;

impl Constraint<(&ValueId, &ValueId)> for WarpgroupMmaStore {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (matrix_d, dst): (&ValueId, &ValueId)) -> Result<(), crate::VerifyMsg> {
        let Some(v) = fragmented(ssa.value(*matrix_d).ty()) else { return Ok(()) };
        let m = ssa.value(*dst).ty();
        if !float(v.element_type(), FloatKind::F32) {
            return Err(String::from("hit a limitation: only f32 results for the time being").into());
        }
        let (vs, ms) = (shape(&v), shape(m));
        if vs.get(0) != ms.get(0) || vs.get(1) != ms.get(1) {
            let at = |s: &[i64], i: usize| s.get(i).copied().unwrap_or(0);
            return Err(format!("results [{v}][{}] values. However, destination memref[{}][{}]  does not have same size as results", at(&vs, 1), at(&ms, 0), at(&ms, 1)).into());
        }
        Ok(())
    }
}

/// `nvgpu.warpgroup.mma.init.accumulator`：`WarpgroupMmaInitAccumulatorOp::verify`
pub struct WarpgroupMmaInitAccumulator;

impl Constraint<(&Type<'static>,)> for WarpgroupMmaInitAccumulator {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (acc,): (&Type<'static>,)) -> Result<(), crate::VerifyMsg> {
        let Some(v) = fragmented(acc) else { return Ok(()) };
        let s = shape(&v);
        let (m, n) = (s.first().copied().unwrap_or(0), s.get(1).copied().unwrap_or(0));
        if m % WGMMA_SIZE_M != 0 || !wgmma_n(n, v.element_type()) {
            return Err(format!("has type {v}. It does not fit into warp-group level (wgmma) matrix multiplication instruction (or not supported yet)").into());
        }
        Ok(())
    }
}

/// `nvgpu.rcp`：`RcpOp::verify`
pub struct Rcp;

impl Constraint<(&Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)> for Rcp {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (rounding, approx, ftz): (&Option<Attribute<'static>>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        let on = |a: &Option<Attribute<'static>>| a.as_ref().and_then(Attribute::as_bool).unwrap_or(false);
        if !on(approx) || !on(ftz) {
            return Err(String::from("has a limitation. non-approx or non-ftz is not supported yet.").into());
        }
        if let Some(r) = rounding
            && rnd(Some(r)) != "none"
        {
            return Err(format!("has a limitation. {r} is not supported yet.").into());
        }
        Ok(())
    }
}

/// 舍入模式（`#nvvm.fp_rnd_mode<..>`，没写为 `default`），小写
fn rnd(a: Option<&Attribute<'_>>) -> String {
    a.and_then(|x| x.case_of("nvvm.fp_rnd_mode")).map_or_else(|| String::from("rn"), str::to_ascii_lowercase)
}

/// 上游 `verifyConversionShapes`
fn conversion_shapes(i: &Type<'_>, o: &Type<'_>) -> Result<(), crate::VerifyMsg> {
    if is_vector(i) != is_vector(o) {
        return Err(format!("input and output must both be scalars or both be vectors, got '{i}' and '{o}'").into());
    }
    if is_vector(i) && shape(i) != shape(o) {
        return Err(format!("input and output shapes must match, got '{i}' and '{o}'").into());
    }
    Ok(())
}

/// `nvgpu.truncf`：`TruncfOp::verify`
pub struct Truncf;

impl Constraint<(&ValueId, &Option<Attribute<'static>>, &Option<ValueId>, &Type<'static>)> for Truncf {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, rnd_attr, random_bits, out): (&ValueId, &Option<Attribute<'static>>, &Option<ValueId>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let i = ssa.value(*input).ty();
        let (src, dst) = (i.element_type(), out.element_type());
        let (sw, dw) = (src.bit_width().map_or(0, i64::from), dst.bit_width().map_or(0, i64::from));
        let r = rnd(rnd_attr.as_ref());
        let shown = rnd_attr.as_ref().map_or_else(|| String::from("#nvvm.fp_rnd_mode<rn>"), ToString::to_string);
        conversion_shapes(i, out)?;
        if sw <= dw {
            return Err(format!("result type '{dst}' must be narrower than operand type '{src}'").into());
        }
        if !matches!(sw, 64 | 32 | 16) {
            return Err(format!("input type must be 64/32/16 bitwidth, but got {sw}").into());
        }
        if float(dst, FloatKind::F8E8M0FNU) {
            if r != "rz" && r != "rp" {
                return Err(format!("expects RZ or RP rounding mode when result type is e8m0, but got {shown}").into());
            }
        } else if r == "rs" {
            if !(sw == 32 && dw == 16) {
                return Err(format!("RS (stochastic) rounding is only supported for f32->f16/bf16, got '{src}' -> '{dst}'").into());
            }
            if random_bits.is_none() {
                return Err(String::from("random_bits operand is required with RS rounding").into());
            }
        } else if float(src, FloatKind::F64) && dw >= 16 {
            if r != "rn" {
                return Err(format!("expects RN rounding mode for f64 input, but got {shown}").into());
            }
        } else if sw == 32 && dw == 16 {
            if r != "rn" && r != "rz" {
                return Err(format!("expects RN or RZ rounding mode for f32 to f16/bf16, but got {shown}").into());
            }
        } else if r != "rn" {
            return Err(format!("expects RN rounding mode, but got {shown}").into());
        }
        if random_bits.is_some() && r != "rs" {
            return Err(String::from("random_bits can only be used with RS rounding mode").into());
        }
        Ok(())
    }
}

/// `nvgpu.extf`：`ExtfOp::verify`
pub struct Extf;

impl Constraint<(&ValueId, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>)> for Extf {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, rnd_attr, relu, out): (&ValueId, &Option<Attribute<'static>>, &Option<Attribute<'static>>, &Type<'static>)) -> Result<(), crate::VerifyMsg> {
        let i = ssa.value(*input).ty();
        let (src, dst) = (i.element_type(), out.element_type());
        let (sw, dw) = (src.bit_width().map_or(0, i64::from), dst.bit_width().map_or(0, i64::from));
        conversion_shapes(i, out)?;
        if sw >= dw {
            return Err(format!("result type '{dst}' must be wider than operand type '{src}'").into());
        }
        if !matches!(dw, 16 | 32 | 64) {
            return Err(format!("result type must be 16, 32, or 64 bitwidth, but got {dw}").into());
        }
        if float(src, FloatKind::F8E8M0FNU) && !float(dst, FloatKind::BF16) && !float(dst, FloatKind::F32) {
            return Err(String::from("expects bf16 or f32 output type when input type is e8m0.").into());
        }
        if rnd(rnd_attr.as_ref()) != "rn" {
            let shown = rnd_attr.as_ref().map_or_else(|| String::from("#nvvm.fp_rnd_mode<rn>"), ToString::to_string);
            return Err(format!("expects RN rounding mode, but got {shown}").into());
        }
        if relu.as_ref().and_then(Attribute::as_bool) == Some(true) && float(dst, FloatKind::BF16) {
            return Err(String::from("relu is not supported for bf16 destination").into());
        }
        Ok(())
    }
}

/// nvgpu 的类型是不是 `!nvgpu.<name>`
fn nvgpu_type(ty: &Type<'_>, name: &str) -> bool {
    matches!(ty, Type::Extended(e) if &*e.name == name)
}

/// ODS `NVGPU_DeviceAsyncToken`
#[allow(non_camel_case_types)]
pub struct NVGPU_DeviceAsyncToken;

impl crate::TypeConstraint for NVGPU_DeviceAsyncToken {
    fn holds(ty: &Type<'_>) -> bool {
        nvgpu_type(ty, "nvgpu.device.async.token")
    }
    fn summary() -> String {
        String::from("device async token type")
    }
}

/// ODS `NVGPU_MBarrierGroup`
#[allow(non_camel_case_types)]
pub struct NVGPU_MBarrierGroup;

impl crate::TypeConstraint for NVGPU_MBarrierGroup {
    fn holds(ty: &Type<'_>) -> bool {
        nvgpu_type(ty, "nvgpu.mbarrier.group")
    }
    fn summary() -> String {
        String::from("mbarrier barrier type")
    }
}

/// ODS `NVGPU_MBarrierToken`（上游 summary 为空）
#[allow(non_camel_case_types)]
pub struct NVGPU_MBarrierToken;

impl crate::TypeConstraint for NVGPU_MBarrierToken {
    fn holds(ty: &Type<'_>) -> bool {
        nvgpu_type(ty, "nvgpu.mbarrier.token")
    }
    fn summary() -> String {
        String::new()
    }
}

/// ODS `NVGPU_TensorMapDescriptor`
#[allow(non_camel_case_types)]
pub struct NVGPU_TensorMapDescriptor;

impl crate::TypeConstraint for NVGPU_TensorMapDescriptor {
    fn holds(ty: &Type<'_>) -> bool {
        nvgpu_type(ty, "nvgpu.tensormap.descriptor")
    }
    fn summary() -> String {
        String::from("TensorMap descriptor")
    }
}

/// ODS `AnyTypeOf<[AnyFloat, VectorOfNonZeroRankOf<[AnyFloat]>]>`（`extf` / `truncf` 的输入输出）
#[allow(non_camel_case_types)]
pub struct NVGPU_FloatLike;

impl crate::TypeConstraint for NVGPU_FloatLike {
    fn holds(ty: &Type<'_>) -> bool {
        match ty.shaped() {
            Some(s) => s.kind == ShapedKind::Vector && ty.dims().is_some_and(|d| !d.is_empty()) && matches!(ty.element_type(), Type::Float(_)),
            None => matches!(ty, Type::Float(_)),
        }
    }

    fn summary() -> String {
        String::from("floating-point or vector of floating-point values")
    }
}

/// `truncf` 的 `sat`：NVVM 饱和模式里只许 `none` / `satfinite`
#[allow(non_camel_case_types)]
pub struct NVGPU_SatMode;

impl crate::AttrConstraint for NVGPU_SatMode {
    fn holds(a: &Attribute<'_>) -> bool {
        let t = a.to_string();
        let v = t.rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_').find(|w| !w.is_empty()).unwrap_or("");
        t.starts_with("#nvvm.sat_mode") && matches!(v, "none" | "satfinite")
    }

    fn summary() -> String {
        String::from("Describes the saturation mode whose value is one of {none, satfinite}")
    }
}
