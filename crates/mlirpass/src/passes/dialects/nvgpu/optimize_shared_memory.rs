//! `nvgpu-optimize-shared-memory`（MLIR `OptimizeSharedMemory.cpp`）：共享内存（地址空间 3 / workgroup）上的二维以上
//! 缓冲，读写最内维的下标与次内维的若干位异或，打散到不同 bank，避免冲突。读写只能是 `memref.load/store`、
//! `vector.load/store`、`nvgpu.ldmatrix`（读）、`nvgpu.device_async_copy`（写）；有 `memref.subview` 时不做。

use crate::consts::CtxBuild;
use functable::MultiThreadExecutor;
use mlirformat::{ApInt, Shaped};
use crate::consts::ConstQuery;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::dialects::{arith, memref, nvgpu, vector};
use mlircontext::StaticSingleAssignment;

use crate::behaviors::MemEffects;
use mlirformat::AccessKind;
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

const LINE_BYTES: i64 = 128;
const VECTOR_BITS: i64 = 128;

/// nvgpu-optimize-shared-memory
pub struct NvgpuOptimizeSharedMemory {
    behaviors: Behaviors,
}

impl Default for NvgpuOptimizeSharedMemory {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl NvgpuOptimizeSharedMemory {
    pub fn new() -> Self {
        Self::default()
    }
}

/// 共享内存地址空间（MLIR `NVGPUDialect::hasSharedMemoryAddressSpace`）
fn shared(ctx: &Context, ty: Ty) -> bool {
    let Some(s) = Shaped::of(ty, ctx).filter(|s| s.kind == mlircontext::ShapedKind::MemRef) else { return false };
    match s.memory_space(ctx).map(|x| ctx.attr_data(x)) {
        Some(a @ AttrData::Int { .. }) => ctx.attr_data(a).as_i64() == Some(3),
        Some(a) => a.case_of("gpu.address_space") == Some("workgroup"),
        None => false,
    }
}

fn log2(x: i64) -> i64 {
    63 - i64::from(x.max(1).leading_zeros())
}

fn index(rw: &mut Rewriter<'_, '_>, k: i64, before: OpId) -> ValueId {
    let ctx = rw.ctx();
    rw.create_value(&arith::Constant { value: ctx.integer(i128::from(k), Ty::INDEX), result: Ty::INDEX, ..Default::default() }, before)
}

/// 最内维下标异或上次内维的几位（MLIR `permuteVectorOffset`）
fn permute(rw: &mut Rewriter<'_, '_>, idx: &[ValueId], dims: &[i64], bits: i64, before: OpId) -> ValueId {
    let (src, tgt) = (dims.len() - 2, dims.len() - 1);
    let every = (LINE_BYTES / ((dims[tgt] * bits) / 8).max(1)).max(1);
    let n = log2(VECTOR_BITS / bits);
    let m = log2(dims[tgt]);
    let mut mask = (1i64 << (m - n)) - 1;
    if every > 1 {
        mask <<= log2(every);
    }
    let c = index(rw, mask, before);
    let mut v = rw.create_value(&arith::AndI { lhs: idx[src], rhs: c, result: Ty::INDEX, ..Default::default() }, before);
    let shift = |rw: &mut Rewriter<'_, '_>, v: ValueId, k: i64, left: bool| {
        let c = index(rw, k, before);
        // createOrFold：两边都是常量时折成常量
        if let (Some(a), Some(b)) = (rw.ssa().const_int(v).and_then(ApInt::as_i64), rw.ssa().const_int(c).and_then(ApInt::as_i64)) {
            return index(rw, if left { a << b } else { ((a as u64) >> b) as i64 }, before);
        }
        if left {
            rw.create_value(&arith::ShLI { lhs: v, rhs: c, result: Ty::INDEX, ..Default::default() }, before)
        } else {
            rw.create_value(&arith::ShRUI { lhs: v, rhs: c, result: Ty::INDEX, ..Default::default() }, before)
        }
    };
    if every > 1 {
        let sh = n - log2(every);
        if sh > 0 {
            v = shift(rw, v, sh, true);
        } else if sh < 0 {
            v = shift(rw, v, -sh, false);
        }
    } else {
        v = shift(rw, v, n, true);
    }
    rw.create_value(&arith::XOrI { lhs: idx[tgt], rhs: v, result: Ty::INDEX, ..Default::default() }, before)
}

/// 读写这块共享内存的下标（读 / 写之外的访问为 `Err`）
fn indices(ssa: &StaticSingleAssignment<'_>, o: OpId, mem: ValueId) -> Result<Option<(bool, Vec<ValueId>)>, ()> {
    let r = ssa.op(o);
    if let Some(l) = r.get::<memref::LoadOp>().filter(|l| l.memref == mem) {
        return Ok(Some((false, l.indices)));
    }
    if let Some(l) = r.get::<vector::LoadOp>().filter(|l| l.base == mem) {
        return Ok(Some((false, l.indices)));
    }
    if let Some(l) = r.get::<nvgpu::LdMatrixOp>().filter(|l| l.src_memref == mem) {
        return Ok(Some((false, l.indices)));
    }
    if let Some(s) = r.get::<memref::StoreOp>().filter(|s| s.memref == mem) {
        return Ok(Some((true, s.indices)));
    }
    if let Some(s) = r.get::<vector::StoreOp>().filter(|s| s.base == mem) {
        return Ok(Some((true, s.indices)));
    }
    if let Some(c) = r.get::<nvgpu::DeviceAsyncCopyOp>() {
        if c.dst == mem {
            return Ok(Some((true, c.dst_indices)));
        }
        if c.src == mem {
            return Err(());
        }
    }
    Ok(None)
}

fn set_indices(rw: &mut Rewriter<'_, '_>, o: OpId, idx: Vec<ValueId>) {
    let r = rw.ssa().op(o);
    if let Some(l) = r.get::<memref::LoadOp>() {
        rw.update(o, &memref::LoadOp { indices: idx, ..l });
    } else if let Some(l) = r.get::<vector::LoadOp>() {
        rw.update(o, &vector::LoadOp { indices: idx, ..l });
    } else if let Some(l) = r.get::<nvgpu::LdMatrixOp>() {
        rw.update(o, &nvgpu::LdMatrixOp { indices: idx, ..l });
    } else if let Some(s) = r.get::<memref::StoreOp>() {
        rw.update(o, &memref::StoreOp { indices: idx, ..s });
    } else if let Some(s) = r.get::<vector::StoreOp>() {
        rw.update(o, &vector::StoreOp { indices: idx, ..s });
    } else if let Some(c) = r.get::<nvgpu::DeviceAsyncCopyOp>() {
        rw.update(o, &nvgpu::DeviceAsyncCopyOp { dst_indices: idx, ..c });
    }
}

/// MLIR `optimizeSharedMemoryReadsAndWrites`；不能做时为 `false`
fn optimize(cx: PassCx<'_>, rw: &mut Rewriter<'_, '_>, root: OpId, mem: ValueId) -> bool {
    let ctx = rw.ctx();
    let ty = rw.ssa().value(mem).ty();
    if !shared(ctx, ty) {
        return false;
    }
    let Some(dims) = Shaped::dims_of(ty, ctx) else { return false };
    let Some(bits) = ctx.bit_width(ctx.elem(ty)).map(i64::from) else { return false };
    if dims.is_empty() {
        return false;
    }
    let all: Vec<OpId> = rw.ssa().op(root).preorder().collect();
    if all.iter().any(|&o| rw.ssa().op(o).is::<memref::SubViewOp>()) {
        return false;
    }
    let row = dims[dims.len() - 1];
    if row == Shaped::DYNAMIC || row == 0 {
        return false;
    }
    let rows_per_line = (8 * LINE_BYTES / bits) / row;
    let group = 1i64 << (7 - log2(VECTOR_BITS / 8));
    if rows_per_line >= group {
        return false;
    }
    let (mut reads, mut writes) = (Vec::new(), Vec::new());
    for &o in &all {
        match indices(rw.ssa(), o, mem) {
            Err(()) => return false,
            Ok(Some((w, idx))) => {
                if idx.len() < 2 {
                    return false;
                }
                if w { writes.push(o) } else { reads.push(o) }
            }
            Ok(None) => {
                // 其余读写这块内存的 op：不认识，整个不做
                if rw.ssa().op(o).operands().contains(&mem)
                    && let Some(es) = rw.dialects().effects(cx.ctx(), rw.ssa(), o)
                    && es.iter().any(|e| e.addr == Some(mem) && matches!(e.kind, AccessKind::Read | AccessKind::Write))
                {
                    return false;
                }
            }
        }
    }
    if reads.is_empty() || writes.is_empty() {
        return false;
    }
    for o in writes.into_iter().rev().chain(reads.into_iter().rev()) {
        let Ok(Some((_, mut idx))) = indices(rw.ssa(), o, mem) else { continue };
        let t = idx.len() - 1;
        idx[t] = permute(rw, &idx, &dims, bits, o);
        set_indices(rw, o, idx);
    }
    true
}

impl Pass for NvgpuOptimizeSharedMemory {
    fn name(&self) -> &str {
        "nvgpu-optimize-shared-memory"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let allocs: Vec<ValueId> = ssa.op(op).preorder().filter_map(|o| ssa.op(o).get::<memref::AllocOp>().filter(|a| shared(ctx, a.memref)).map(|_| ssa.op(o).results()[0])).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for m in allocs {
            if !optimize(cx, &mut rw, op, m) {
                break;
            }
        }
        Ok(())
    }
}
