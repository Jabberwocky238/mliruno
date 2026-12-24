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

use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{AffineExpr, AffineMap, Attribute, Dim, FloatKind, IntoStatic, OpId, ShapedKind, Ty, Type, ValueId, VectorType};
use mlirformat::dialects::{arith, memref, ub, vector, x86};
use mlirformat::SsaCfg;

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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// 整数 / 浮点元素的位宽
fn elem_bits(t: &Type<'_>) -> Option<i64> {
    match t {
        Type::Integer { width, .. } => Some(i64::from(*width)),
        Type::Float(k) => Some(match k {
            FloatKind::F16 | FloatKind::BF16 => 16,
            FloatKind::F32 => 32,
            FloatKind::F64 => 64,
            _ => return None,
        }),
        _ => None,
    }
}

/// 形状放得进 AMX 瓦片（MLIR `verifyAmxShape`）
fn amx_shape(t: &Type<'_>) -> bool {
    let (Some(shape), Some(bits)) = (t.static_shape(), elem_bits(t.element_type())) else { return false };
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
fn amx_contract(ssa: &SsaCfg<'_>, c: &vector::ContractionOp) -> bool {
    if c.kind.as_ref().is_some_and(|k| k.enum_word() != Some("add")) {
        return false;
    }
    let (lt, rt, at) = (ssa.value(c.lhs).ty(), ssa.value(c.rhs).ty(), ssa.value(c.acc).ty());
    if VectorType::try_from(at).is_err() {
        return false;
    }
    let (le, re, ae) = (lt.element_type(), rt.element_type(), at.element_type());
    let i = |t: &Type<'_>, w: u32| matches!(t, Type::Integer { width, .. } if *width == w);
    let f = |t: &Type<'_>, k: FloatKind| *t == Type::Float(k);
    let types = (i(ae, 32) && i(le, 8) && i(re, 8)) || (f(ae, FloatKind::F32) && ((f(le, FloatKind::F16) && f(re, FloatKind::F16)) || (f(le, FloatKind::BF16) && f(re, FloatKind::BF16))));
    let ranks = at.static_shape().is_some_and(|s| s.len() == 2) && lt.static_shape().is_some_and(|s| s.len() == 3) && rt.static_shape().is_some_and(|s| s.len() == 3);
    if !types || !ranks || !amx_shape(lt) || !amx_shape(rt) || !amx_shape(at) {
        return false;
    }
    let Attribute::Array(ms) = &c.indexing_maps else { return false };
    let maps: Option<Vec<AffineMap>> = ms.iter().map(|m| AffineMap::try_from(m).ok()).collect();
    let Some(maps) = maps else { return false };
    let [a, b, acc] = &maps[..] else { return false };
    let Attribute::Array(its) = &c.iterator_types else { return false };
    let reduction: Vec<bool> = its.iter().map(|t| t.enum_word() == Some("reduction")).collect();
    if a.dims != 4 || a.results.len() != 3 || b.results.len() != 3 || reduction.len() != 4 || reduction.iter().filter(|&&r| r).count() != 2 {
        return false;
    }
    let red = |d: Option<u32>| d.and_then(|d| reduction.get(d as usize).copied());
    let (Some(va), Some(vb), Some(ka), Some(kb)) = (dim_at(a, 2), dim_at(b, 2), dim_at(a, 1), dim_at(b, 0)) else { return false };
    let (Some(mc), Some(nc), Some(ma), Some(nb)) = (dim_at(acc, 0), dim_at(acc, 1), dim_at(a, 0), dim_at(b, 1)) else { return false };
    va == vb && red(Some(va)) == Some(true) && ka == kb && red(Some(ka)) == Some(true) && ma == mc && red(Some(ma)) == Some(false) && nb == nc && red(Some(nb)) == Some(false)
}

/// 维分组属性（整数不带类型）
fn groups_attr(gs: &[Vec<usize>]) -> Attribute<'static> {
    let int = |i: usize| Attribute::bare_int(i as i64);
    Attribute::Array(gs.iter().map(|g| Attribute::Array(g.iter().map(|&i| int(i)).collect())).collect())
}

/// 恒等布局的静态 memref
fn memref_type(shape: &[i64], elem: Type<'static>) -> Type<'static> {
    let mut t = Type::tensor(shape, elem);
    if let Type::Shaped(s) = &mut t {
        s.kind = ShapedKind::MemRef;
    }
    t
}

/// `!x86.amx.tile<行x列x元素>`
fn tile_type(rows: i64, cols: i64, elem: &Type<'_>) -> Type<'static> {
    mlirformat::Cursor::fixed_type(&alloc::format!("!x86.amx.tile<{rows}x{cols}x{elem}>"))
}

/// 在 `before` 前插 op 的小工具
struct Emit<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    before: OpId,
}

impl Emit<'_, '_, '_> {
    fn index(&mut self, k: i64) -> ValueId {
        let c = arith::Constant { value: Attribute::of_int(i128::from(k), Type::Index), result: Ty::INDEX, ..Default::default() };
        self.rw.create_value(&c, self.before)
    }

    fn ty(&self, v: ValueId) -> Type<'static> {
        self.rw.ssa().value(v).ty().clone().into_static()
    }

    /// 最后两维并成一维（MLIR `collapseLastDim`）
    fn collapse_last(&mut self, m: ValueId) -> Option<ValueId> {
        let ty = self.ty(m);
        let rank = ty.shape()?.len();
        let mut gs: Vec<Vec<usize>> = (0..rank - 2).map(|i| vec![i]).collect();
        gs.push(vec![rank - 2, rank - 1]);
        let result = ViewTypes::collapsed(&ty, &gs)?;
        Some(self.rw.create_value(&memref::CollapseShapeOp { src: m, reassociation: groups_attr(&gs), result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.before))
    }

    /// 从 `base[indices]` 取出 `vshape` 的子视图（前面补 1 维到 memref 的秩），打包的再并最后两维
    fn view(&mut self, base: ValueId, indices: &[ValueId], vshape: &[i64], packed: bool) -> Option<ValueId> {
        let mty = self.ty(base);
        let rank = mty.shape()?.len();
        let mut sizes = vec![1i64; rank - vshape.len()];
        sizes.extend_from_slice(vshape);
        let consts: Vec<Option<i64>> = indices.iter().map(|&v| self.rw.ssa().value(v).defining::<arith::Constant>().and_then(|c| attr_i64(&c.value))).collect();
        let offs: Vec<i64> = consts.iter().map(|c| c.unwrap_or(Dim::DYNAMIC)).collect();
        let dyn_offs: Vec<ValueId> = indices.iter().zip(&consts).filter(|(_, c)| c.is_none()).map(|(&v, _)| v).collect();
        let ones = vec![1i64; rank];
        let result = ViewTypes::subview(&mty, &offs, &sizes, &ones, &sizes)?;
        let sub = memref::SubViewOp {
            source: base,
            offsets: dyn_offs,
            static_offsets: Attribute::dense_i64(&offs),
            static_sizes: Attribute::dense_i64(&sizes),
            static_strides: Attribute::dense_i64(&ones),
            result: self.rw.ssa().interners().legacy_ty(&result),
            ..Default::default()
        };
        let v = self.rw.create_value(&sub, self.before);
        if packed { self.collapse_last(v) } else { Some(v) }
    }
}

fn attr_i64(a: &Attribute<'_>) -> Option<i64> {
    match a {
        a @ Attribute::Int { .. } => a.as_i64(),
        _ => None,
    }
}

/// 界内、次恒等、不带掩码的 transfer 能直接对应瓦片存取（MLIR `loadStoreFromTransfer` 的检查）
fn transfer_ok(ssa: &SsaCfg<'_>, base: ValueId, map: &Attribute<'_>, in_bounds: &Attribute<'_>, mask: &[ValueId], vshape: &[i64], packed: bool) -> bool {
    if !mask.is_empty() {
        return false;
    }
    let Ok(m) = AffineMap::try_from(map) else { return false };
    let (n, k) = (m.dims as usize, m.results.len());
    let minor = k <= n && m.results.iter().enumerate().all(|(i, e)| matches!(e, AffineExpr::Dim(d) if *d as usize == n - k + i));
    let inb = matches!(in_bounds, Attribute::Array(xs) if xs.iter().all(|x| matches!(x, Attribute::Bool(true))));
    if !minor || !inb {
        return false;
    }
    let mty = ssa.value(base).ty();
    let Some(mshape) = mty.shape().map(|s| s.iter().map(|d| if let Dim::Static(x) = d { *x } else { Dim::DYNAMIC }).collect::<Vec<i64>>()) else { return false };
    let r = mshape.len();
    if r < 2 {
        return false;
    }
    // 最内 1（打包时 2）维连续
    let Some((strides, _)) = strides_and_offset(mty) else { return false };
    let inner = if packed { 2 } else { 1 };
    let mut expect = 1i64;
    for i in (r - inner..r).rev() {
        if strides[i] != expect || mshape[i] == Dim::DYNAMIC {
            return false;
        }
        expect *= mshape[i];
    }
    let (vl, ml) = (*vshape.last().unwrap_or(&0), mshape[r - 1]);
    if ml == Dim::DYNAMIC || ml < vl {
        return false;
    }
    if packed {
        let (v2, m2) = (vshape[vshape.len() - 2], mshape[r - 2]);
        if ml != vl || m2 == Dim::DYNAMIC || m2 < v2 {
            return false;
        }
    }
    true
}

/// 向量 `v` 装进瓦片（MLIR `loadTile`）
fn load_tile(e: &mut Emit<'_, '_, '_>, v: ValueId) -> Option<ValueId> {
    let vty = e.ty(v);
    let shape = vty.static_shape()?;
    let packed = shape.len() == 3;
    let elem = vty.element_type().clone().into_static();
    let tile = tile_type(shape[0], shape[1..].iter().product(), &elem);
    // 由合适的 transfer_read 读来：在它前面直接从 memref 装（同上游插在 transfer 之前）
    let read = e.rw.ssa().value(v).defining_op().and_then(|d| Some((d, e.rw.ssa().op(d).get::<vector::TransferReadOp>()?)));
    if let Some((rop, r)) = read
        && transfer_ok(e.rw.ssa(), r.base, &r.permutation_map, &r.in_bounds, &r.mask, &shape, packed)
    {
        let mut at = Emit { rw: &mut *e.rw, before: rop };
        if let Some(src) = at.view(r.base, &r.indices, &shape, packed) {
            let rank = at.ty(src).shape()?.len();
            let z = at.index(0);
            return Some(at.rw.create_value(&x86::TileLoadOp { base: src, indices: vec![z; rank], res: at.rw.ssa().interners().legacy_ty(&tile), ..Default::default() }, rop));
        }
    }
    let buf_ty = memref_type(&shape, elem);
    let buf_ty = e.rw.ssa().interners().legacy_ty(&buf_ty);
    let buf = e.rw.create_value(&memref::AllocaOp { memref: buf_ty, ..Default::default() }, e.before);
    let z = e.index(0);
    let id = AffineMap { dims: shape.len() as u32, syms: 0, results: (0..shape.len() as u32).map(AffineExpr::Dim).collect() };
    let w = vector::TransferWriteOp {
        value_to_store: v,
        base: buf,
        indices: vec![z; shape.len()],
        permutation_map: Attribute::from(&id),
        in_bounds: Attribute::Array(vec![Attribute::Bool(true); shape.len()]),
        ..Default::default()
    };
    e.rw.create(&w, e.before);
    let buf = if packed { e.collapse_last(buf)? } else { buf };
    Some(e.rw.create_value(&x86::TileLoadOp { base: buf, indices: vec![z, z], res: e.rw.ssa().interners().legacy_ty(&tile), ..Default::default() }, e.before))
}

/// VNNI 的 `vector.contract` → AMX 瓦片乘（MLIR `ContractionToAMX`）
struct ContractionToAmx;

impl<'a> Rule<'a> for ContractionToAmx {
    type Root = vector::ContractionOp;

    fn rewrite(&self, c: &vector::ContractionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !amx_contract(rw.ssa(), c) {
            return false;
        }
        let mut e = Emit { rw, before: op };
        let (Some(lhs), Some(rhs), Some(acc)) = (load_tile(&mut e, c.lhs), load_tile(&mut e, c.rhs), load_tile(&mut e, c.acc)) else { return false };
        let res = e.rw.ssa().interners().legacy_ty(&e.ty(acc));
        let res_ty = e.rw.ssa().interners().legacy_type(c.result).clone();
        let float = matches!(res_ty.element_type(), Type::Float(_));
        let mul = if float {
            e.rw.create_value(&x86::TileMulFOp { lhs, rhs, acc, res, ..Default::default() }, op)
        } else {
            e.rw.create_value(&x86::TileMulIOp { lhs, rhs, acc, res, ..Default::default() }, op)
        };
        let shape = res_ty.static_shape().unwrap_or_default();
        // 只给一个合适的 transfer_write 用：直接存到它的目标
        let out = e.rw.ssa().op(op).result(0);
        let uses = e.rw.ssa().value(out).uses().to_vec();
        if let [u] = &uses[..]
            && let Some(w) = e.rw.ssa().op(u.op).get::<vector::TransferWriteOp>()
            && w.value_to_store == out
            && w.result.is_empty()
            && transfer_ok(e.rw.ssa(), w.base, &w.permutation_map, &w.in_bounds, &w.mask, &shape, false)
        {
            let wop = u.op;
            e.before = wop;
            if let Some(dst) = e.view(w.base, &w.indices, &shape, false) {
                let z = e.index(0);
                let rank = e.ty(dst).shape().map_or(2, |s| s.len());
                e.rw.create(&x86::TileStoreOp { base: dst, indices: vec![z; rank], val: mul, ..Default::default() }, wop);
                e.rw.erase(wop);
                e.rw.erase(op);
                return true;
            }
            e.before = op;
        }
        // 存进新缓冲再读出来（MLIR `storeTile`）
        let elem = res_ty.element_type().clone().into_static();
        let h1 = e.rw.ssa().interners().legacy_ty(&memref_type(&shape, elem.clone()));
        let buf = e.rw.create_value(&memref::AllocaOp { memref: h1, ..Default::default() }, op);
        let z = e.index(0);
        e.rw.create(&x86::TileStoreOp { base: buf, indices: vec![z, z], val: mul, ..Default::default() }, op);
        let h1 = e.rw.ssa().interners().legacy_ty(&elem);
        let pad = e.rw.create_value(&ub::PoisonOp { result: h1, ..Default::default() }, op);
        let id = AffineMap { dims: 2, syms: 0, results: vec![AffineExpr::Dim(0), AffineExpr::Dim(1)] };
        let r = vector::TransferReadOp {
            base: buf,
            indices: vec![z, z],
            padding: pad,
            permutation_map: Attribute::from(&id),
            in_bounds: Attribute::Array(vec![Attribute::Bool(true); 2]),
            vector: c.result.clone(),
            ..Default::default()
        };
        let v = e.rw.create_value(&r, op);
        e.rw.replace(op, &[v]);
        true
    }
}
