//! `AmdgpuMaskedloadToLoad`：`vector.maskedload` / `maskedstore` 换成普通 load / store（MLIR 的
//! `-amdgpu-maskedload-to-load`，`MaskedloadToLoad.cpp`），在贪心驱动里跑（同 `applyPatternsGreedily`）。
//!
//! - 从 fat raw buffer（`#amdgpu.address_space<fat_raw_buffer>`）读：越界读是安全的（读到 0），所以掩码是广播来的
//!   标量时直接 `vector.load` + `arith.select`；否则只在"末尾越界且不按字对齐"时保留 maskedload（打上
//!   `amdgpu.buffer_maskedload_needs_mask` 免得再换），其余走 load + select，用 `scf.if` 分开；
//! - 别的 memref：掩码是广播来的标量 `%p` 时换成 `scf.if %p` 里的整读 / 整写。

use mlircontext::AttrTrait;
use mlirformat::dialects::amdgpu;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, OpId, Ty, ValueId, Context};
use mlirformat::{AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::{arith, scf, vector};
use mlircontext::{At, StaticSingleAssignment};

use crate::behaviors::strides_and_offset;
use crate::passes::affine_apply::{ComposedApply, Ofr};
use crate::passes::memref_view::StridedMetadata;
use crate::{Canonicalize, Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// 已改写过、必须保留掩码的 maskedload 上的标记
const NEEDS_MASK: &str = "amdgpu.buffer_maskedload_needs_mask";

/// amdgpu-maskedload-to-load
pub struct AmdgpuMaskedloadToLoad {
    driver: Canonicalize,
}

impl Default for AmdgpuMaskedloadToLoad {
    fn default() -> Self {
        let mut rules = RuleTable::new();
        rules.add(BufferMaskedLoad).add(FullMaskedLoad).add(FullMaskedStore);
        let mut driver = Canonicalize::new().top_down(false);
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl AmdgpuMaskedloadToLoad {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for AmdgpuMaskedloadToLoad {
    fn name(&self) -> &str {
        "amdgpu-maskedload-to-load"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// memref 在 fat raw buffer 地址空间里（MLIR `hasBufferAddressSpace`）
fn in_buffer(ctx: &Context, ty: Ty) -> bool {
    let Some(s) = Shaped::of(ty, ctx).filter(|s| s.kind == mlircontext::ShapedKind::MemRef) else { return false };
    s.memory_space(ctx).is_some_and(|a| amdgpu::AddressSpace::of(a, ctx) == Some(amdgpu::AddressSpace::fat_raw_buffer))
}

/// 掩码是标量广播来的时给出那个标量（MLIR `matchFullMask`）
fn full_mask(rw: &Rewriter<'_, '_>, mask: ValueId) -> Option<ValueId> {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let b = ssa.op(ssa.value(mask).defining_op()?).get::<vector::BroadcastOp>()?;
    Shaped::of(ssa.value(b.source).ty(), ctx).is_none().then_some(b.source)
}

fn value(rw: &Rewriter<'_, '_>, o: OpId) -> ValueId {
    rw.ssa().op(o).results()[0]
}

/// `vector.load` 整读，`select` 时再按掩码与 passthru 合并（MLIR `createVectorLoadForMaskedLoad`）
fn load(rw: &mut Rewriter<'_, '_>, r: &vector::MaskedLoadOp, select: bool, at: At) -> ValueId {
    let result_ty = r.result;
    let l = rw.create_at(&vector::LoadOp { base: r.base, indices: r.indices.clone(), result: result_ty, ..Default::default() }, at);
    let l = value(rw, l);
    if !select {
        return l;
    }
    let result_ty = r.result;
    let s = rw.create_at(&arith::Select { condition: r.mask, true_value: l, false_value: r.pass_thru, result: result_ty, ..Default::default() }, at);
    value(rw, s)
}

/// `scf.if cond` 的两个块（`results` 为结果类型）；返回 if 与 then / else 块（无结果时 else 不建块）
fn if_op(rw: &mut Rewriter<'_, '_>, cond: ValueId, results: Vec<Ty>, before: OpId) -> (OpId, mlircontext::BlockId, Option<mlircontext::BlockId>) {
    let with_else = !results.is_empty();
    let results_ty: Vec<Ty> = (&results).iter().map(|t| t).copied().collect();
    let o = rw.create(&scf::If { condition: cond, results: results_ty, ..Default::default() }, before);
    let regions = rw.ssa().op(o).regions().to_vec();
    let t = rw.add_block(regions[0]);
    let e = with_else.then(|| rw.add_block(regions[1]));
    (o, t, e)
}

fn yield_(rw: &mut Rewriter<'_, '_>, vs: Vec<ValueId>, b: mlircontext::BlockId) {
    rw.create_at(&scf::YieldOp { results: vs, ..Default::default() }, At::End(b));
}

/// fat raw buffer 上的 maskedload
struct BufferMaskedLoad;

impl<'a> Rule<'a> for BufferMaskedLoad {
    type Root = vector::MaskedLoadOp;

    fn rewrite(&self, r: &vector::MaskedLoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if r.attrs.iter().any(|a| ctx.sym_str(a.0) == NEEDS_MASK) {
            return false;
        }
        let base_ty = rw.ty_of(r.base);
        if !in_buffer(ctx, base_ty) {
            return false;
        }
        if full_mask(rw, r.mask).is_some() {
            let v = load(rw, r, true, At::Before(op));
            rw.replace(op, &[v]);
            return true;
        }
        let (Some((meta, rank)), Some((static_strides, _)), Some(shape)) = (StridedMetadata::op(rw.ssa(), r.base, base_ty), strides_and_offset(ctx, base_ty), Shaped::dims_of(base_ty, ctx)) else { return false };
        let n = ctx.element_count(r.result).unwrap_or(1) as i64;
        let bits = i64::from(ctx.bit_width(ctx.elem(r.result)).unwrap_or(32));
        let m = rw.create(&meta, op);
        let res = rw.ssa().op(m).results().to_vec();
        let pick = |s: i64, v: ValueId| if s == Shaped::DYNAMIC { Ofr::V(v) } else { Ofr::C(s) };
        let sizes: Vec<Ofr> = (0..rank).map(|i| pick(shape[i], res[2 + i])).collect();
        let strides: Vec<Ofr> = (0..rank).map(|i| pick(static_strides[i], res[2 + rank + i])).collect();
        // MLIR `getLinearizedMemRefOffsetAndSize`（源、目标位宽相同，缩放因子 1）
        let syms = 2 * rank as u32;
        let mut add_mul = AffineExpr::Const(0);
        let mut offs = Vec::with_capacity(2 * rank);
        for i in 0..rank {
            add_mul = add_mul.add(AffineExpr::Sym(2 * i as u32).mul(AffineExpr::Sym(2 * i as u32 + 1)));
            offs.push(Ofr::V(r.indices[i]));
            offs.push(strides[i]);
        }
        let mut b = ComposedApply::new(rw, op);
        let linear = b.apply(ctx, &AffineMap { dims: 0, syms, results: vec![add_mul.floor_div(AffineExpr::Const(1))] }, &offs);
        let products = (0..rank).map(|i| AffineExpr::Sym(2 * i as u32).mul(AffineExpr::Sym(2 * i as u32 + 1)).floor_div(AffineExpr::Const(1))).collect();
        let vals: Vec<Ofr> = (0..rank).flat_map(|i| [strides[i], sizes[i]]).collect();
        let size = b.max(ctx, &AffineMap { dims: 0, syms, results: products }, &vals);
        // delta = 总大小 - 线性下标；越界（delta < 向量长度）且不按 32 位字对齐时才要掩码
        let vsize = b.value(ctx, Ofr::C(n));
        let linear = b.value(ctx, linear);
        let total = b.value(ctx, size);
        let rw = b.rw();
        let at = At::Before(op);
        let delta = rw.create_at(&arith::SubI { lhs: total, rhs: linear, result: Ty::INDEX, ..Default::default() }, at);
        let delta = value(rw, delta);
        let oob = rw.create_at(&arith::CmpI { predicate: arith::CmpIPredicate::ult, lhs: delta, rhs: vsize, result: Ty::I1, ..Default::default() }, at);
        let oob = value(rw, oob);
        let mut b = ComposedApply::new(rw, op);
        let per_word = b.value(ctx, Ofr::C((32 + bits - 1) / bits));
        let rw = b.rw();
        let rem = rw.create_at(&arith::RemUI { lhs: delta, rhs: per_word, result: Ty::INDEX, ..Default::default() }, at);
        let rem = value(rw, rem);
        let zero = ComposedApply::new(rw, op).value(ctx, Ofr::C(0));
        let unaligned = rw.create_at(&arith::CmpI { predicate: arith::CmpIPredicate::ne, lhs: rem, rhs: zero, result: Ty::I1, ..Default::default() }, at);
        let unaligned = value(rw, unaligned);
        let cond = rw.create_at(&arith::AndI { lhs: oob, rhs: unaligned, result: Ty::I1, ..Default::default() }, at);
        let cond = value(rw, cond);
        let (iff, t, e) = if_op(rw, cond, vec![r.result.clone()], op);
        let mut attrs = r.attrs.clone();
        attrs.push((ctx.sym(&NEEDS_MASK), Attr::UNIT));
        let keep = rw.create_at(&vector::MaskedLoadOp { attrs, ..r.clone() }, At::End(t));
        let keep = value(rw, keep);
        yield_(rw, vec![keep], t);
        let e = e.expect("有结果时建了 else 块");
        let l = load(rw, r, true, At::End(e));
        yield_(rw, vec![l], e);
        let v = value(rw, iff);
        rw.replace(op, &[v]);
        true
    }
}

/// 别的 memref 上、掩码是广播标量的 maskedload
struct FullMaskedLoad;

impl<'a> Rule<'a> for FullMaskedLoad {
    type Root = vector::MaskedLoadOp;

    fn rewrite(&self, r: &vector::MaskedLoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if in_buffer(ctx, rw.ssa().value(r.base).ty()) {
            return false;
        }
        let Some(cond) = full_mask(rw, r.mask) else { return false };
        let (iff, t, e) = if_op(rw, cond, vec![r.result.clone()], op);
        let l = load(rw, r, false, At::End(t));
        yield_(rw, vec![l], t);
        yield_(rw, vec![r.pass_thru], e.expect("有结果时建了 else 块"));
        let v = value(rw, iff);
        rw.replace(op, &[v]);
        true
    }
}

/// 掩码是广播标量的 maskedstore
struct FullMaskedStore;

impl<'a> Rule<'a> for FullMaskedStore {
    type Root = vector::MaskedStoreOp;

    fn rewrite(&self, r: &vector::MaskedStoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(cond) = full_mask(rw, r.mask) else { return false };
        let (_, t, _) = if_op(rw, cond, Vec::new(), op);
        rw.create_at(&vector::StoreOp { value_to_store: r.value_to_store, base: r.base, indices: r.indices.clone(), ..Default::default() }, At::End(t));
        yield_(rw, Vec::new(), t);
        rw.erase(op);
        true
    }
}
