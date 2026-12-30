//! `VectorToAmx`：VNNI 布局的 `vector.contract` 换成 AMX 瓦片乘（MLIR 的 `-convert-vector-to-amx`，`VectorToAMX.cpp`），
//! 在贪心驱动里跑（同 `applyPatternsGreedily`）。
//!
//! - 可换的：kind 是加；累加器二维、左右三维；元素 f16×f16→f32、bf16×bf16→f32 或 i8×i8→i32；索引映射是
//!   `(m, n, k, vnni) -> (m, k, vnni) / (k, n, vnni) / (m, n)` 这种 VNNI 打包布局（迭代器 m、n 并行，k、vnni 归约）；
//!   形状放得进瓦片（至多 16 行、每行至多 64 字节，VNNI 维等于 32 / 元素位宽）。
//! - 操作数装进瓦片：由界内、次恒等的 `vector.transfer_read` 读来、内存最内几维连续时直接从原 memref 取
//!   `memref.subview`（打包的再 `collapse_shape` 最后两维）后 `x86.amx.tile_load`；否则先 `memref.alloca` 一块缓冲、
//!   `vector.transfer_write` 写进去再装。
//! - 结果：只给一个满足同样条件的 `vector.transfer_write` 用时直接 `tile_store` 到它的目标并删掉它；否则存进新缓冲
//!   再 `vector.transfer_read` 出来。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, FloatKind, OpId, ShapedKind, Ty, TypeData, ValueId, Context, AttrTrait};
use mlirformat::{AffineExpr, AffineMap, Shaped, Printer};
use mlirformat::dialects::{arith, memref, ub, vector, x86};
use mlircontext::StaticSingleAssignment;

use crate::behaviors::{strides_and_offset, ViewTypes};
use crate::{Canonicalize, Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// convert-vector-to-amx
pub struct VectorToAmx {
    driver: Canonicalize,
}

impl Default for VectorToAmx {
    fn default() -> Self {
        let mut rules = RuleTable::new();
        rules.add(ContractionToAmx);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl VectorToAmx {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for VectorToAmx {
    fn name(&self) -> &str {
        "convert-vector-to-amx"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// 整数 / 浮点元素的位宽
fn elem_bits(ctx: &Context, t: Ty) -> Option<i64> {
    match ctx.ty_data(t) {
        TypeData::Integer { width, .. } => Some(i64::from(*width)),
        TypeData::Float(k) => Some(match k {
            FloatKind::F16 | FloatKind::BF16 => 16,
            FloatKind::F32 => 32,
            FloatKind::F64 => 64,
            _ => return None,
        }),
        _ => None,
    }
}

/// 形状放得进 AMX 瓦片（MLIR `verifyAmxShape`）
fn amx_shape(ctx: &Context, t: Ty) -> bool {
    let (Some(shape), Some(bits)) = (ctx.static_shape(t), elem_bits(ctx, ctx.elem(t))) else { return false };
    if shape.len() != 2 && shape.len() != 3 {
        return false;
    }
    let (rows, mut cols) = (shape[0], shape[1]);
    if shape.len() == 3 {
        let vnni = 32 / bits;
        if shape[2] != vnni {
            return false;
        }
        cols *= vnni;
    }
    rows <= 16 && cols * bits <= 64 * 8
}

/// 映射的第 `i` 个结果是哪一维
fn dim_at(m: &AffineMap, i: usize) -> Option<u32> {
    match m.results.get(i)? {
        AffineExpr::Dim(d) => Some(*d),
        _ => None,
    }
}

/// `vector.contract` 是 VNNI 打包的 AMX 乘法（MLIR `validateOperands` + `isAmxVnniLayout`）
fn amx_contract(ssa: &StaticSingleAssignment<'_>, c: &vector::ContractionOp) -> bool {
    let ctx = ssa.ctx();
    if c.kind.is_some_and(|k| k != vector::CombiningKind::add) {
        return false;
    }
    let (lt, rt, at) = (ssa.value(c.lhs).ty(), ssa.value(c.rhs).ty(), ssa.value(c.acc).ty());
    if Shaped::vector(at, ctx).is_none() {
        return false;
    }
    let (le, re, ae) = (ctx.elem(lt), ctx.elem(rt), ctx.elem(at));
    let i = |t: Ty, w: u32| matches!(ctx.ty_data(t), TypeData::Integer { width, .. } if *width == w);
    let f = |t: Ty, k: FloatKind| t == ctx.ty(TypeData::Float(k));
    let types = (i(ae, 32) && i(le, 8) && i(re, 8)) || (f(ae, FloatKind::F32) && ((f(le, FloatKind::F16) && f(re, FloatKind::F16)) || (f(le, FloatKind::BF16) && f(re, FloatKind::BF16))));
    let ranks = ctx.static_shape(at).is_some_and(|s| s.len() == 2) && ctx.static_shape(lt).is_some_and(|s| s.len() == 3) && ctx.static_shape(rt).is_some_and(|s| s.len() == 3);
    if !types || !ranks || !amx_shape(ctx, lt) || !amx_shape(ctx, rt) || !amx_shape(ctx, at) {
        return false;
    }
    let AttrData::Array(ms) = ctx.attr_data(c.indexing_maps) else { return false };
    let maps: Option<Vec<AffineMap>> = ms.iter().map(|m| AffineMap::of(*m, ctx)).collect();
    let Some(maps) = maps else { return false };
    let [a, b, acc] = &maps[..] else { return false };
    let AttrData::Array(its) = ctx.attr_data(c.iterator_types) else { return false };
    let reduction: Vec<bool> = its.iter().map(|t| vector::IteratorType::of(*t, ctx) == Some(vector::IteratorType::reduction)).collect();
    if a.dims != 4 || a.results.len() != 3 || b.results.len() != 3 || reduction.len() != 4 || reduction.iter().filter(|&&r| r).count() != 2 {
        return false;
    }
    let red = |d: Option<u32>| d.and_then(|d| reduction.get(d as usize).copied());
    let (Some(va), Some(vb), Some(ka), Some(kb)) = (dim_at(a, 2), dim_at(b, 2), dim_at(a, 1), dim_at(b, 0)) else { return false };
    let (Some(mc), Some(nc), Some(ma), Some(nb)) = (dim_at(acc, 0), dim_at(acc, 1), dim_at(a, 0), dim_at(b, 1)) else { return false };
    va == vb && red(Some(va)) == Some(true) && ka == kb && red(Some(ka)) == Some(true) && ma == mc && red(Some(ma)) == Some(false) && nb == nc && red(Some(nb)) == Some(false)
}

/// 维分组属性（整数不带类型）
fn groups_attr(ctx: &Context, gs: &[Vec<usize>]) -> Attr {
    let int = |i: usize| ctx.attr(AttrData::Int { value: i as i64, ty: None });
    ctx.attr(AttrData::Array(gs.iter().map(|g| AttrData::Array(g.iter().map(|&i| int(i)).collect())).map(|a| ctx.attr(a)).collect()))
}

/// 恒等布局的静态 memref
fn memref_type(ctx: &Context, shape: &[i64], elem: Ty) -> Ty {
    let shape: Vec<Dim> = shape.iter().map(|&n| Shaped::dim(n)).collect();
    ctx.shaped(Shaped { kind: ShapedKind::MemRef, shape: Some(&shape), elem, extras: &[] })
}

/// `!x86.amx.tile<行x列x元素>`
fn tile_type(ctx: &Context, rows: i64, cols: i64, elem: Ty) -> Ty {
    mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!x86.amx.tile<{rows}x{cols}x{elem}>", elem = Printer::type_text(ctx, elem)))
}

/// 在 `before` 前插 op 的小工具
struct Emit<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    before: OpId,
}

impl Emit<'_, '_, '_> {
    fn index(&mut self, k: i64) -> ValueId {
        let ctx = self.rw.ctx();
        let c = arith::Constant { value: ctx.attr(AttrData::int(i128::from(k), Some(Ty::INDEX))), result: Ty::INDEX, ..Default::default() };
        self.rw.create_value(&c, self.before)
    }

    fn ty(&self, v: ValueId) -> Ty {
        self.rw.ssa().value(v).ty().clone()
    }

    /// 最后两维并成一维（MLIR `collapseLastDim`）
    fn collapse_last(&mut self, m: ValueId) -> Option<ValueId> {
        let ctx = self.rw.ctx();
        let ty = self.ty(m);
        let rank = Shaped::of(ty, ctx).and_then(|s| s.shape)?.len();
        let mut gs: Vec<Vec<usize>> = (0..rank - 2).map(|i| vec![i]).collect();
        gs.push(vec![rank - 2, rank - 1]);
        let result = ViewTypes::collapsed(ctx, ty, &gs)?;
        Some(self.rw.create_value(&memref::CollapseShapeOp { src: m, reassociation: groups_attr(ctx, &gs), result: result, ..Default::default() }, self.before))
    }

    /// 从 `base[indices]` 取出 `vshape` 的子视图（前面补 1 维到 memref 的秩），打包的再并最后两维
    fn view(&mut self, base: ValueId, indices: &[ValueId], vshape: &[i64], packed: bool) -> Option<ValueId> {
        let ctx = self.rw.ctx();
        let mty = self.ty(base);
        let rank = Shaped::of(mty, ctx).and_then(|s| s.shape)?.len();
        let mut sizes = vec![1i64; rank - vshape.len()];
        sizes.extend_from_slice(vshape);
        let consts: Vec<Option<i64>> = indices.iter().map(|&v| self.rw.ssa().value(v).defining::<arith::Constant>().and_then(|c| attr_i64(ctx, c.value))).collect();
        let offs: Vec<i64> = consts.iter().map(|c| c.unwrap_or(Shaped::DYNAMIC)).collect();
        let dyn_offs: Vec<ValueId> = indices.iter().zip(&consts).filter(|(_, c)| c.is_none()).map(|(&v, _)| v).collect();
        let ones = vec![1i64; rank];
        let result = ViewTypes::subview(ctx, mty, &offs, &sizes, &ones, &sizes)?;
        let sub = memref::SubViewOp {
            source: base,
            offsets: dyn_offs,
            static_offsets: ctx.dense_i64(&offs),
            static_sizes: ctx.dense_i64(&sizes),
            static_strides: ctx.dense_i64(&ones),
            result: result,
            ..Default::default()
        };
        let v = self.rw.create_value(&sub, self.before);
        if packed { self.collapse_last(v) } else { Some(v) }
    }
}

fn attr_i64(ctx: &Context, a: Attr) -> Option<i64> {
    match ctx.attr_data(a) {
        a @ AttrData::Int { .. } => a.as_i64(),
        _ => None,
    }
}

/// 界内、次恒等、不带掩码的 transfer 能直接对应瓦片存取（MLIR `loadStoreFromTransfer` 的检查）
fn transfer_ok(ssa: &StaticSingleAssignment<'_>, base: ValueId, map: Attr, in_bounds: Attr, mask: &[ValueId], vshape: &[i64], packed: bool) -> bool {
    let ctx = ssa.ctx();
    if !mask.is_empty() {
        return false;
    }
    let Some(m) = AffineMap::of(map, ctx) else { return false };
    let (n, k) = (m.dims as usize, m.results.len());
    let minor = k <= n && m.results.iter().enumerate().all(|(i, e)| matches!(e, AffineExpr::Dim(d) if *d as usize == n - k + i));
    let inb = matches!(ctx.attr_data(in_bounds), AttrData::Array(xs) if xs.iter().all(|x| matches!(ctx.attr_data(*x), AttrData::Bool(true))));
    if !minor || !inb {
        return false;
    }
    let mty = ssa.value(base).ty();
    let Some(mshape) = Shaped::of(mty, ctx).and_then(|s| s.shape).map(|s| s.iter().map(|d| if let Dim::Static(x) = d { *x } else { Shaped::DYNAMIC }).collect::<Vec<i64>>()) else { return false };
    let r = mshape.len();
    if r < 2 {
        return false;
    }
    // 最内 1（打包时 2）维连续
    let Some((strides, _)) = strides_and_offset(ctx, mty) else { return false };
    let inner = if packed { 2 } else { 1 };
    let mut expect = 1i64;
    for i in (r - inner..r).rev() {
        if strides[i] != expect || mshape[i] == Shaped::DYNAMIC {
            return false;
        }
        expect *= mshape[i];
    }
    let (vl, ml) = (*vshape.last().unwrap_or(&0), mshape[r - 1]);
    if ml == Shaped::DYNAMIC || ml < vl {
        return false;
    }
    if packed {
        let (v2, m2) = (vshape[vshape.len() - 2], mshape[r - 2]);
        if ml != vl || m2 == Shaped::DYNAMIC || m2 < v2 {
            return false;
        }
    }
    true
}

/// 向量 `v` 装进瓦片（MLIR `loadTile`）
fn load_tile(ctx: &Context, e: &mut Emit<'_, '_, '_>, v: ValueId) -> Option<ValueId> {
    let vty = e.ty(v);
    let shape = ctx.static_shape(vty)?;
    let packed = shape.len() == 3;
    let elem = ctx.elem(vty).clone();
    let tile = tile_type(ctx, shape[0], shape[1..].iter().product(), elem);
    // 由合适的 transfer_read 读来：在它前面直接从 memref 装（同上游插在 transfer 之前）
    let read = e.rw.ssa().value(v).defining_op().and_then(|d| Some((d, e.rw.ssa().op(d).get::<vector::TransferReadOp>()?)));
    if let Some((rop, r)) = read
        && transfer_ok(e.rw.ssa(), r.base, r.permutation_map, r.in_bounds, &r.mask, &shape, packed)
    {
        let mut at = Emit { rw: &mut *e.rw, before: rop };
        if let Some(src) = at.view(r.base, &r.indices, &shape, packed) {
            let rank = Shaped::of(at.ty(src), ctx).and_then(|s| s.shape)?.len();
            let z = at.index(0);
            return Some(at.rw.create_value(&x86::TileLoadOp { base: src, indices: vec![z; rank], res: tile, ..Default::default() }, rop));
        }
    }
    let buf_ty = memref_type(ctx, &shape, elem);
    let buf_ty = buf_ty;
    let buf = e.rw.create_value(&memref::AllocaOp { memref: buf_ty, ..Default::default() }, e.before);
    let z = e.index(0);
    let id = AffineMap { dims: shape.len() as u32, syms: 0, results: (0..shape.len() as u32).map(AffineExpr::Dim).collect() };
    let w = vector::TransferWriteOp {
        value_to_store: v,
        base: buf,
        indices: vec![z; shape.len()],
        permutation_map: id.attr(ctx),
        in_bounds: ctx.attr(AttrData::Array((vec![ctx.attr(AttrData::Bool(true)); shape.len()]).into())),
        ..Default::default()
    };
    e.rw.create(&w, e.before);
    let buf = if packed { e.collapse_last(buf)? } else { buf };
    Some(e.rw.create_value(&x86::TileLoadOp { base: buf, indices: vec![z, z], res: tile, ..Default::default() }, e.before))
}

/// VNNI 的 `vector.contract` → AMX 瓦片乘（MLIR `ContractionToAMX`）
struct ContractionToAmx;

impl<'a> Rule<'a> for ContractionToAmx {
    type Root = vector::ContractionOp;

    fn rewrite(&self, c: &vector::ContractionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !amx_contract(rw.ssa(), c) {
            return false;
        }
        let mut e = Emit { rw, before: op };
        let (Some(lhs), Some(rhs), Some(acc)) = (load_tile(ctx, &mut e, c.lhs), load_tile(ctx, &mut e, c.rhs), load_tile(ctx, &mut e, c.acc)) else { return false };
        let res = e.ty(acc);
        let res_ty = c.result.clone();
        let float = matches!(ctx.ty_data(ctx.elem(res_ty)), TypeData::Float(_));
        let mul = if float {
            e.rw.create_value(&x86::TileMulFOp { lhs, rhs, acc, res, ..Default::default() }, op)
        } else {
            e.rw.create_value(&x86::TileMulIOp { lhs, rhs, acc, res, ..Default::default() }, op)
        };
        let shape = ctx.static_shape(res_ty).unwrap_or_default();
        // 只给一个合适的 transfer_write 用：直接存到它的目标
        let out = e.rw.ssa().op(op).results()[0];
        let uses = e.rw.ssa().value(out).uses().to_vec();
        if let [u] = &uses[..]
            && let Some(w) = e.rw.ssa().op(u.op).get::<vector::TransferWriteOp>()
            && w.value_to_store == out
            && w.result.is_empty()
            && transfer_ok(e.rw.ssa(), w.base, w.permutation_map, w.in_bounds, &w.mask, &shape, false)
        {
            let wop = u.op;
            e.before = wop;
            if let Some(dst) = e.view(w.base, &w.indices, &shape, false) {
                let z = e.index(0);
                let rank = Shaped::of(e.ty(dst), ctx).and_then(|s| s.shape).map_or(2, |s| s.len());
                e.rw.create(&x86::TileStoreOp { base: dst, indices: vec![z; rank], val: mul, ..Default::default() }, wop);
                e.rw.erase(wop);
                e.rw.erase(op);
                return true;
            }
            e.before = op;
        }
        // 存进新缓冲再读出来（MLIR `storeTile`）
        let elem = ctx.elem(res_ty).clone();
        let h1 = memref_type(ctx, &shape, elem.clone());
        let buf = e.rw.create_value(&memref::AllocaOp { memref: h1, ..Default::default() }, op);
        let z = e.index(0);
        e.rw.create(&x86::TileStoreOp { base: buf, indices: vec![z, z], val: mul, ..Default::default() }, op);
        let h1 = elem;
        let pad = e.rw.create_value(&ub::PoisonOp { result: h1, ..Default::default() }, op);
        let id = AffineMap { dims: 2, syms: 0, results: vec![AffineExpr::Dim(0), AffineExpr::Dim(1)] };
        let r = vector::TransferReadOp {
            base: buf,
            indices: vec![z, z],
            padding: pad,
            permutation_map: id.attr(ctx),
            in_bounds: ctx.attr(AttrData::Array((vec![ctx.attr(AttrData::Bool(true)); 2]).into())),
            vector: c.result.clone(),
            ..Default::default()
        };
        let v = e.rw.create_value(&r, op);
        e.rw.replace(op, &[v]);
        true
    }
}
