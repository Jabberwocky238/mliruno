//! `ConvertVectorToXeGPU`：vector 的访存与矩阵乘 → xegpu（MLIR `Conversion/VectorToXeGPU/VectorToXeGPU.cpp`）。
//!
//! - `vector.transfer_read` / `transfer_write`：共享内存（地址空间 3）→ `create_mem_desc` + `load_matrix` /
//!   `store_matrix`；目标芯片有 2D 块读写（`pvc` / `bmg` / `cri`）且秩不超过 2 → `create_nd_tdesc` + `load_nd` /
//!   `store_nd`（转置读另接 `vector.transpose`）；否则逐元素偏移的 `xegpu.load` / `xegpu.store`（见 [`transfer`]）；
//! - `vector.gather` / `scatter` → `xegpu.load` / `xegpu.store`，`vector.load` / `store` → 块读写（见 [`access`]）；
//! - `vector.contract`（先按 `PrepareContractToGPUMMA` 规整成行主序）→ `xegpu.dpas`（见 [`contract`]）。
//!
//! 改写前先把不在共享内存的 `memref.alloca` 搬进地址空间 3（见 [`slm`]）。规则经贪心驱动执行（同上游
//! `applyPatternsGreedily`：顺带折叠、常量去重上提）。

mod access;
mod contract;
mod slm;
mod transfer;

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, Extended, MemRefType, OpId, Str, Type, ValueId};
use mlirformat::dialects::{arith, gpu, memref, xegpu};
use mlirformat::{Exec, SsaCfg};

use crate::behaviors::{ExtractStridedMetadataConstants, ViewTypes};
use crate::passes::memref_view::StridedMetadata;
use crate::passes::Canonicalize;
use crate::{Pass, PassCx, PassError, Rewriter, RuleTable};

/// vector → xegpu
pub struct VectorToXeGPU {
    driver: Canonicalize,
}

impl Default for VectorToXeGPU {
    fn default() -> Self {
        Self::new()
    }
}

impl VectorToXeGPU {
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        rules
            .add(transfer::TransferReadLowering)
            .add(transfer::TransferWriteLowering)
            .add(access::LoadLowering)
            .add(access::ScatterLowering)
            .add(access::GatherLowering)
            .add(access::StoreLowering)
            .add(contract::ContractionLowering)
            .add(contract::PrepareContract)
            .add(contract::CombineTransferReadTranspose)
            // 上游 `ExtractStridedMetadataOp::fold`：源类型里静态的偏移 / 大小 / 步长换成常量
            .add(ExtractStridedMetadataConstants);
        // 同 `applyPatternsGreedily` 的缺省：后序、从后往前（转置先并进 transfer_read，再降级读）
        let mut driver = Canonicalize::new().top_down(false);
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl Pass for VectorToXeGPU {
    fn name(&self) -> &str {
        "convert-vector-to-xegpu"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        slm::promote_allocas(cx, ssa, op);
        self.driver.run(cx, ssa, op, exec)
    }
}

const DYNAMIC: i64 = Dim::DYNAMIC;

use transfer::out_of_bounds as transfer_out_of_bounds;

/// 静态值或 SSA 值（MLIR `OpFoldResult`）
#[derive(Clone, Copy)]
enum Ofr {
    C(i64),
    V(ValueId),
}

fn ty_of(rw: &Rewriter<'_, '_>, v: ValueId) -> Type<'static> {
    rw.ssa().value(v).ty().owned()
}

fn index(rw: &mut Rewriter<'_, '_>, k: i64, before: OpId) -> ValueId {
    rw.create_value(&arith::Constant { value: Attribute::integer(i128::from(k), Type::Index), result: Type::Index, ..Default::default() }, before)
}

/// 常量定义的 index 值取成常数（MLIR `getAsOpFoldResult`）
fn as_ofr(rw: &Rewriter<'_, '_>, v: ValueId) -> Ofr {
    let k = rw.ssa().value(v).defining::<arith::Constant>().and_then(|c| c.value.int().ok()).and_then(|i| i64::try_from(i).ok());
    k.map_or(Ofr::V(v), Ofr::C)
}

/// (动态值, 静态数组)：动态处为 `DYNAMIC`
fn split_mixed(xs: &[Ofr]) -> (Vec<ValueId>, Attribute<'static>) {
    let dynamic = xs.iter().filter_map(|x| if let Ofr::V(v) = x { Some(*v) } else { None }).collect();
    let statics: Vec<i64> = xs.iter().map(|x| if let Ofr::C(k) = x { *k } else { DYNAMIC }).collect();
    (dynamic, Attribute::dense_i64(&statics))
}

fn int_or_float(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { .. } | Type::Float(_))
}

fn extended_type(name: &str, body: String) -> Type<'static> {
    Type::Extended(Box::new(Extended { name: Str::from(String::from(name)), body: Some(Str::from(body)), params: Vec::new() }))
}

fn shape_text(shape: &[i64], elem: &Type<'_>) -> String {
    let mut s = String::new();
    for d in shape {
        if *d == DYNAMIC {
            s.push_str("?x");
        } else {
            s.push_str(&format!("{d}x"));
        }
    }
    format!("{s}{elem}")
}

/// `!xegpu.tensor_desc<..>`（数组长 1、全局内存；`boundary_check` 默认 true，为 false 时写出）
fn tensor_desc(shape: &[i64], elem: &Type<'_>, boundary_check: bool) -> Type<'static> {
    let mut body = format!("<{}", shape_text(shape, elem));
    if !boundary_check {
        body.push_str(", #xegpu.block_tdesc_attr<boundary_check = false>");
    }
    body.push('>');
    extended_type("xegpu.tensor_desc", body)
}

/// `!xegpu.mem_desc<..>`
fn mem_desc(shape: &[i64], elem: &Type<'_>) -> Type<'static> {
    extended_type("xegpu.mem_desc", format!("<{}>", shape_text(shape, elem)))
}

/// 共享内存（MLIR `XeGPUDialect::isSharedMemory`）：地址空间 3、`#xegpu.memory_space<slm>`、`#xevm.addr_space<shared>`、
/// `#gpu.address_space<workgroup>`
fn shared_memory(ty: &Type<'_>) -> bool {
    let Ok(m) = MemRefType::try_from(ty) else { return false };
    match m.memory_space() {
        None => false,
        Some(Attribute::Int { lit, .. }) => lit.trim() == "3",
        Some(Attribute::Extended { ext, .. }) => {
            let body = ext.body.as_deref().unwrap_or("");
            matches!((&*ext.name, body.trim()), ("xegpu.memory_space", "<slm>") | ("xevm.addr_space", "<shared>") | ("gpu.address_space", "<workgroup>"))
        }
        _ => false,
    }
}

/// 外层 `gpu.module` 的 `#xevm.target` 的芯片名（MLIR `xegpu::getChipStr`；没写 `chip` 时为默认 `bmg`）
fn chip(rw: &Rewriter<'_, '_>, op: OpId) -> Option<String> {
    let m = rw.ssa().op(op).ancestors().find(|&p| rw.ssa().op(p).get::<gpu::GPUModuleOp>().is_some())?;
    let g = rw.ssa().op(m).get::<gpu::GPUModuleOp>()?;
    let Some(Attribute::Array(targets)) = &g.targets else { return None };
    targets.iter().find_map(|t| match t {
        Attribute::Extended { ext, .. } if &*ext.name == "xevm.target" => {
            let body = ext.body.as_deref().unwrap_or("");
            Some(match body.find("chip = \"") {
                Some(i) => body[i + 8..].split('"').next().unwrap_or("").into(),
                None => String::from("bmg"),
            })
        }
        _ => None,
    })
}

/// 芯片有 2D 块读写
fn block_io(chip: Option<&str>) -> bool {
    matches!(chip, Some("pvc" | "bmg" | "cri"))
}

/// `src` 的 `extract_strided_metadata`，返回 (op 的结果：基址, 偏移, 大小.., 步长..)
fn metadata(rw: &mut Rewriter<'_, '_>, src: ValueId, before: OpId) -> Option<(ValueId, ValueId, Vec<ValueId>, Vec<ValueId>)> {
    let (op, rank) = StridedMetadata::op(src, &ty_of(rw, src))?;
    let m = rw.create(&op, before);
    let rs = rw.ssa().op(m).results().to_vec();
    Some((rs[0], rs[1], rs[2..2 + rank].to_vec(), rs[2 + rank..2 + 2 * rank].to_vec()))
}

/// 把 n 维 memref 降到 `target` 维：前面几维按给的偏移取大小 1 的子视图（MLIR `convertMemrefAndOffsetsToTargetRank`）
fn to_target_rank(rw: &mut Rewriter<'_, '_>, src: ValueId, offsets: Vec<Ofr>, target: usize, before: OpId) -> Option<(ValueId, Vec<Ofr>)> {
    let ty = ty_of(rw, src);
    let shape = ty.dims()?;
    let rank = shape.len();
    if rank <= target {
        return Some((src, offsets));
    }
    let combined = rank - target;
    let (_, _, sizes_v, _) = metadata(rw, src, before)?;
    let mut sub_offsets = offsets[..combined].to_vec();
    let mut sub_sizes = alloc::vec![Ofr::C(1); combined];
    let mut result_shape = Vec::new();
    for i in combined..rank {
        sub_offsets.push(Ofr::C(0));
        if shape[i] == DYNAMIC {
            sub_sizes.push(Ofr::V(sizes_v[i]));
        } else {
            sub_sizes.push(Ofr::C(shape[i]));
        }
        result_shape.push(shape[i]);
    }
    let stat = |xs: &[Ofr]| xs.iter().map(|x| if let Ofr::C(k) = x { *k } else { DYNAMIC }).collect::<Vec<i64>>();
    let result = ViewTypes::subview(&ty, &stat(&sub_offsets), &stat(&sub_sizes), &alloc::vec![1; rank], &result_shape)?;
    let (offs, static_offsets) = split_mixed(&sub_offsets);
    let (sizes, static_sizes) = split_mixed(&sub_sizes);
    let sv = memref::SubViewOp { source: src, offsets: offs, sizes, strides: Vec::new(), static_offsets, static_sizes, static_strides: Attribute::dense_i64(&alloc::vec![1; rank]), result, ..Default::default() };
    let v = rw.create_value(&sv, before);
    Some((v, offsets[combined..].to_vec()))
}

/// `xegpu.create_nd_tdesc`：静态 memref 直接传；否则传 i64 基址（加上偏移字节数）与大小、步长（MLIR `createNdDescriptor`）
fn nd_desc(rw: &mut Rewriter<'_, '_>, desc: Type<'static>, src: ValueId, before: OpId) -> Option<ValueId> {
    let ty = ty_of(rw, src);
    let m = MemRefType::try_from(&ty).ok()?;
    let (strides, offset) = m.strides_and_offset()?;
    let shape = ty.dims()?;
    let dynamic = shape.contains(&DYNAMIC) || offset == DYNAMIC || strides.contains(&DYNAMIC);
    if !dynamic {
        return Some(rw.create_value(&xegpu::CreateNdDescOp { source: src, tensor_desc: desc, ..Default::default() }, before));
    }
    let (base, off, sizes_v, strides_v) = metadata(rw, src, before)?;
    let addr = rw.create_value(&memref::ExtractAlignedPointerAsIndexOp { source: base, aligned_pointer: Type::Index, ..Default::default() }, before);
    let bytes = i64::from(ty.element_type().bit_width()? / 8);
    let k = index(rw, bytes, before);
    let off_bytes = rw.create_value(&arith::MulI { lhs: off, rhs: k, result: Type::Index, ..Default::default() }, before);
    let adj = rw.create_value(&arith::AddI { lhs: addr, rhs: off_bytes, result: Type::Index, ..Default::default() }, before);
    let ptr = rw.create_value(&arith::IndexCast { input: adj, out: Type::int(64), ..Default::default() }, before);
    // `getConstifiedMixedSizes` / `Strides`：类型里静态的取常数
    let mixed = |vals: &[ValueId], stat: &[i64]| -> Vec<Ofr> { vals.iter().zip(stat).map(|(&v, &s)| if s == DYNAMIC { Ofr::V(v) } else { Ofr::C(s) }).collect() };
    let (shape_d, const_shape) = split_mixed(&mixed(&sizes_v, &shape));
    let (strides_d, const_strides) = split_mixed(&mixed(&strides_v, &strides));
    let op = xegpu::CreateNdDescOp { source: ptr, shape: shape_d, strides: strides_d, const_shape: Some(const_shape), const_strides: Some(const_strides), tensor_desc: desc, ..Default::default() };
    Some(rw.create_value(&op, before))
}

/// memref 的各步长与偏移的值（MLIR `computeMemrefMeta`）：静态形状且步长、偏移都静态时建常量，否则取 `extract_strided_metadata`
fn memref_meta(rw: &mut Rewriter<'_, '_>, base: ValueId, before: OpId) -> Option<(Vec<ValueId>, ValueId)> {
    let ty = ty_of(rw, base);
    let shape = ty.dims()?;
    let mut strides = Vec::new();
    let mut offset = None;
    if !shape.contains(&DYNAMIC) {
        let (ss, off) = MemRefType::try_from(&ty).ok()?.strides_and_offset()?;
        if !ss.contains(&DYNAMIC) {
            for s in ss {
                strides.push(index(rw, s, before));
            }
        }
        if off != DYNAMIC {
            offset = Some(index(rw, off, before));
        }
    }
    if strides.is_empty() || offset.is_none() {
        let (_, off, _, ss) = metadata(rw, base, before)?;
        if strides.is_empty() {
            strides = ss;
        }
        offset.get_or_insert(off);
    }
    Some((strides, offset?))
}

/// memref 的 i64 基址（MLIR `memrefToIndexPtr`）
fn index_ptr(rw: &mut Rewriter<'_, '_>, base: ValueId, before: OpId) -> ValueId {
    let p = rw.create_value(&memref::ExtractAlignedPointerAsIndexOp { source: base, aligned_pointer: Type::Index, ..Default::default() }, before);
    rw.create_value(&arith::IndexCast { input: p, out: Type::int(64), ..Default::default() }, before)
}

/// 1D / 2D 向量、元素与 memref 元素都是整数或浮点（MLIR `storeLoadPreconditions`）
fn store_load_ok(vec: &Type<'_>, mem: &Type<'_>) -> bool {
    let rank = vec.dims().map_or(0, |d| d.len());
    (rank == 1 || rank == 2) && int_or_float(vec.element_type()) && int_or_float(mem.element_type())
}
