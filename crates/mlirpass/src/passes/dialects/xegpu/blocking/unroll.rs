//! 逐 op 按块展开（MLIR `XeGPUUnroll.cpp` 的 `UnrollCreateNdOp` 等与 vector 的逐元素展开）。
//!
//! 不像上游那样每个 op 先拆再拼（`extract_strided_slice` / `insert_strided_slice` 与临时 cast，最后靠折叠消掉），
//! 这里记下每个值已有的分块（[`State`]），后面的 op 直接取；没有分块的向量才现切。

use crate::analysis::{LayoutOps, fixed_vector_dims, tile_offsets};
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::{Const, Shaped, Scalar};
use mlircontext::At;
use mlirformat::dialects::{arith, memref, vector, xegpu};

use crate::passes::dialects::xegpu::common::{addi, index, mixed, split_mixed, Ofr};
use mlirformat::dialects::xegpu::{DistributeLayout as Layout, TensorDesc};
use crate::Rewriter;
use crate::behaviors::{vector_combine, ViewTypes};

/// 展开过程中记下的分块
#[derive(Default)]
pub(super) struct State {
    /// 向量值按某块形状切成的各块（行主序）
    pub(super) vecs: Vec<(ValueId, Vec<i64>, Vec<ValueId>)>,
    /// 描述符值换成的新描述符（有批维时每批一个）
    pub(super) descs: Vec<(ValueId, Vec<ValueId>)>,
    /// 已展开、最后要删的原 op（按程序顺序）
    pub(super) done: Vec<OpId>,
    /// 边算边拼好的整值（vector 类展开）
    pub(super) wholes: Vec<(ValueId, ValueId)>,
    /// 非锚点 op 反推出的结果布局（op, 第几个结果, 布局）
    pub(super) result_layouts: Vec<(OpId, usize, Layout)>,
    /// 最后要挂的 `layout_result_*`（去掉 `inst_data` 后的布局）
    pub(super) attrs: Vec<(OpId, usize, Attr)>,
}

impl State {
    fn vec(&self, v: ValueId, tile: &[i64]) -> Option<Vec<ValueId>> {
        self.vecs.iter().find(|(x, t, _)| *x == v && t == tile).map(|(_, _, p)| p.clone())
    }

    pub(super) fn desc(&self, v: ValueId) -> Option<Vec<ValueId>> {
        self.descs.iter().find(|(x, _)| *x == v).map(|(_, p)| p.clone())
    }
}

fn ints(a: Attr) -> Vec<i64> {
    a.ints().unwrap_or_default()
}

fn drop_inst(a: &Option<Attr>) -> Option<Attr> {
    a.as_ref().and_then(Layout::of).and_then(|l| l.drop_inst_data()).map(|l| l.attr())
}

/// 块形状的描述符类型（去掉 `inst_data`）
fn unrolled_desc(ty: Ty, tile: &[i64]) -> Option<Ty> {
    let mut d = TensorDesc::of(ty)?;
    d.shape = tile.to_vec();
    d.layout = d.layout.and_then(|l| l.drop_inst_data());
    Some(d.ty())
}

/// 值按 `tile` 切块后起点为 `off` 的那一块：已有这种分块直接取；形状正好就是自己；已按更大的块分过就从所在的块里切；
/// 否则从整个值切（MLIR `extractVectorsWithShapeFromValue` 的一块；上游先拼回再切，折叠后相同）
pub(super) fn piece(rw: &mut Rewriter<'_, '_>, st: &State, v: ValueId, tile: &[i64], off: &[i64], before: OpId) -> Option<ValueId> {
    let ty = rw.ty_of(v);
    let dims = fixed_vector_dims(&ty)?;
    if dims == tile {
        return Some(v);
    }
    if dims.len() != tile.len() || dims.iter().zip(tile).any(|(d, t)| *t == 0 || d % t != 0) {
        return None;
    }
    if let Some(p) = st.vec(v, tile) {
        return piece_at(&p, &dims, tile, off);
    }
    let coarse = st.vecs.iter().find(|(x, t, _)| *x == v && t.len() == tile.len() && t.iter().zip(tile).all(|(a, b)| a % b == 0));
    let (source, rel) = match coarse {
        Some((_, ct, pieces)) => {
            let base: Vec<i64> = off.iter().zip(ct).map(|(o, c)| o / c * c).collect();
            let p = piece_at(pieces, &dims, ct, &base)?;
            (p, off.iter().zip(&base).map(|(o, b)| o - b).collect::<Vec<i64>>())
        }
        None => (v, off.to_vec()),
    };
    let e = vector::ExtractStridedSliceOp {
        source,
        offsets: Attribute::int_array(&rel),
        sizes: Attribute::int_array(tile),
        strides: Attribute::int_array(&vec![1; tile.len()]),
        result: rw.ssa().cfg().interners().legacy_ty(&Type::vector(tile, &[], ty.element_type().owned())),
        ..Default::default()
    };
    Some(rw.create_value(&e, before))
}

/// 值按 `tile` 切成的各块（行主序）
pub(super) fn tiles(rw: &mut Rewriter<'_, '_>, st: &State, v: ValueId, tile: &[i64], before: OpId) -> Option<Vec<ValueId>> {
    if let Some(p) = st.vec(v, tile) {
        return Some(p);
    }
    let dims = fixed_vector_dims(rw.ty_of(v))?;
    if dims == tile {
        return Some(vec![v]);
    }
    if dims.len() != tile.len() || dims.iter().zip(tile).any(|(d, t)| *t == 0 || d % t != 0) {
        return None;
    }
    tile_offsets(&dims, tile).into_iter().map(|off| piece(rw, st, v, tile, &off, before)).collect()
}

/// 边算边拼的整值（MLIR vector 展开：先建 0 常量，每块 `insert_strided_slice` 进去）
pub(super) struct Chain {
    acc: ValueId,
    full: Ty,
}

impl Chain {
    pub(super) fn new(rw: &mut Rewriter<'_, '_>, full: Ty, before: OpId) -> Option<Self> {
        let value = Attribute::from(Const::splat(Scalar::zero(full.element_type())?, full.clone()));
        let h_result = rw.ssa().cfg().interners().legacy_ty(&full);
        let acc = rw.create_value(&arith::Constant { value, result: h_result, ..Default::default() }, before);
        Some(Self { acc, full: full.clone() })
    }

    pub(super) fn push(&mut self, rw: &mut Rewriter<'_, '_>, p: ValueId, off: &[i64], before: OpId) {
        let i = vector::InsertStridedSliceOp {
            value_to_store: p,
            dest: self.acc,
            offsets: Attribute::int_array(off),
            strides: Attribute::int_array(&vec![1; off.len()]),
            result: rw.ssa().cfg().interners().legacy_ty(&self.full),
            ..Default::default()
        };
        self.acc = rw.create_value(&i, before);
    }

    /// 记下各块与拼好的整值
    pub(super) fn finish(self, st: &mut State, res: ValueId, tile: &[i64], pieces: Vec<ValueId>, op: OpId) {
        st.vecs.push((res, tile.to_vec(), pieces));
        st.wholes.push((res, self.acc));
        st.done.push(op);
    }
}

/// 各块拼回整个向量（MLIR `createVectorWithShapeFromValues`）：0 常量上逐块 `insert_strided_slice`
pub(super) fn assemble(rw: &mut Rewriter<'_, '_>, pieces: &[ValueId], full: Ty, tile: &[i64], at: At) -> Option<(ValueId, OpId)> {
    let dims = fixed_vector_dims(full)?;
    let value = Attribute::from(Const::splat(Scalar::zero(full.element_type())?, full.clone()));
    let h_result = rw.ssa().cfg().interners().legacy_ty(&full);
    let c = rw.create_at(&arith::Constant { value, result: h_result, ..Default::default() }, at);
    let mut acc = rw.ssa().op(c).result(0);
    let mut last = c;
    let strides = vec![1; tile.len()];
    for (&p, off) in pieces.iter().zip(tile_offsets(&dims, tile)) {
        let i = vector::InsertStridedSliceOp {
            value_to_store: p,
            dest: acc,
            offsets: Attribute::int_array(&off),
            strides: Attribute::int_array(&strides),
            result: rw.ssa().cfg().interners().legacy_ty(&full),
            ..Default::default()
        };
        last = rw.create_at(&i, At::After(last));
        acc = rw.ssa().op(last).result(0);
    }
    Some((acc, c))
}

/// 偏移加常数：静态的直接算出常量，动态的加一个常量（加 0 就是自己）
fn add(rw: &mut Rewriter<'_, '_>, a: Ofr, off: i64, before: OpId) -> Ofr {
    match a {
        Ofr::C(k) => Ofr::V(index(rw, k + off, before)),
        Ofr::V(v) if off == 0 => Ofr::V(v),
        Ofr::V(v) => {
            let c = index(rw, off, before);
            Ofr::V(addi(rw, v, c, before))
        }
    }
}

/// nd 访问（`load_nd` / `store_nd` / `prefetch_nd`）逐块的（描述符, 偏移）（MLIR `unrollByTile` / `unrollNdBatch`）
fn nd_tiles(rw: &mut Rewriter<'_, '_>, shape: &[i64], tile: &[i64], offsets: &[Ofr], descs: &[ValueId], before: OpId) -> Option<Vec<(ValueId, Vec<Ofr>)>> {
    let rank = shape.len();
    if offsets.len() < rank || tile.len() != rank {
        return None;
    }
    let mut out = Vec::new();
    if rank <= 2 {
        let d = *descs.first()?;
        let skip = offsets.len() - rank;
        for off in tile_offsets(shape, tile) {
            let mut full = offsets.to_vec();
            for (k, &o) in off.iter().enumerate() {
                full[skip + k] = add(rw, offsets[skip + k], o, before);
            }
            out.push((d, full));
        }
        return Some(out);
    }
    let b = rank - 2;
    let inner = &offsets[offsets.len() - 2..];
    for &d in descs {
        for off in tile_offsets(&shape[b..], &tile[b..]) {
            let mut full = vec![Ofr::C(0); b];
            for (k, &o) in off.iter().enumerate() {
                full.push(add(rw, inner[k], o, before));
            }
            out.push((d, full));
        }
    }
    Some(out)
}

/// `create_nd_tdesc`：两维的换成块形状的描述符；有批维（源是 memref）时每批先 `memref.subview` 再建
#[inline(never)]
pub(super) fn create_nd(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(c) = rw.ssa().op(op).get::<xegpu::CreateNdDescOp>() else { return false };
    let Some(shape) = TensorDesc::of(rw.ssa().cfg().interners().legacy_type(c.tensor_desc)).map(|d| d.shape) else { return false };
    let Some(new_ty) = unrolled_desc(rw.ssa().cfg().interners().legacy_type(c.tensor_desc), tile) else { return false };
    let src_ty = rw.ty_of(c.source);
    let rank = shape.len();
    if rank <= 2 || Shaped::memref(src_ty).is_err() {
        let tensor_desc_ty = rw.ssa().cfg().interners().legacy_ty(&new_ty);
        let n = rw.create_value(&xegpu::CreateNdDescOp { tensor_desc: tensor_desc_ty, ..c.clone() }, op);
        st.descs.push((rw.ssa().op(op).result(0), vec![n]));
        st.done.push(op);
        return true;
    }
    let b = rank - 2;
    let mut block = tile[..b].to_vec();
    block.extend_from_slice(&shape[b..]);
    let ones = vec![1; rank];
    let mut descs = Vec::new();
    for off in tile_offsets(&shape, &block) {
        let Some(sub_ty) = ViewTypes::subview(&src_ty, &off, &block, &ones, &block) else { return false };
        let sv = memref::SubViewOp {
            source: c.source,
            static_offsets: Attribute::dense_i64(&off),
            static_sizes: Attribute::dense_i64(&block),
            static_strides: Attribute::dense_i64(&ones),
            result: rw.ssa().cfg().interners().legacy_ty(&sub_ty),
            ..Default::default()
        };
        let sv = rw.create_value(&sv, op);
        descs.push(rw.create_value(&xegpu::CreateNdDescOp { source: sv, tensor_desc: rw.ssa().cfg().interners().legacy_ty(&new_ty), ..Default::default() }, op));
    }
    st.descs.push((rw.ssa().op(op).result(0), descs));
    st.done.push(op);
    true
}

fn desc_shape(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<Vec<i64>> {
    Some(TensorDesc::of(rw.ssa().value(v).ty())?.shape)
}

/// `load_nd` 逐块读
#[inline(never)]
pub(super) fn load_nd(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(l) = rw.ssa().op(op).get::<xegpu::LoadNdOp>() else { return false };
    let (Some(shape), Some(descs)) = (desc_shape(rw, l.tensor_desc), st.desc(l.tensor_desc)) else { return false };
    let offsets = mixed(&ints(&l.const_offsets), &l.offsets);
    let Some(parts) = nd_tiles(rw, &shape, tile, &offsets, &descs, op) else { return false };
    let value = Type::vector(tile, &[], rw.ssa().cfg().interners().legacy_type(l.value).element_type().owned());
    let layout = drop_inst(&l.layout);
    let mut out = Vec::new();
    for (d, offs) in parts {
        let (dynamic, statics) = split_mixed(&offs);
        let n = xegpu::LoadNdOp { tensor_desc: d, offsets: dynamic, const_offsets: statics, value: rw.ssa().cfg().interners().legacy_ty(&value), layout: layout.clone(), ..l.clone() };
        out.push(rw.create_value(&n, op));
    }
    st.vecs.push((rw.ssa().op(op).result(0), tile.to_vec(), out));
    st.done.push(op);
    true
}

/// `store_nd` 逐块写
#[inline(never)]
pub(super) fn store_nd(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(s) = rw.ssa().op(op).get::<xegpu::StoreNdOp>() else { return false };
    let (Some(shape), Some(descs)) = (desc_shape(rw, s.tensor_desc), st.desc(s.tensor_desc)) else { return false };
    let Some(values) = tiles(rw, st, s.value, tile, op) else { return false };
    let offsets = mixed(&ints(&s.const_offsets), &s.offsets);
    let Some(parts) = nd_tiles(rw, &shape, tile, &offsets, &descs, op) else { return false };
    if parts.len() != values.len() {
        return false;
    }
    let layout = drop_inst(&s.layout);
    for ((d, offs), v) in parts.into_iter().zip(values) {
        let (dynamic, statics) = split_mixed(&offs);
        let n = xegpu::StoreNdOp { value: v, tensor_desc: d, offsets: dynamic, const_offsets: statics, layout: layout.clone(), ..s.clone() };
        rw.create(&n, op);
    }
    st.done.push(op);
    true
}

/// `prefetch_nd` 逐块预取
#[inline(never)]
pub(super) fn prefetch_nd(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(p) = rw.ssa().op(op).get::<xegpu::PrefetchNdOp>() else { return false };
    let (Some(shape), Some(descs)) = (desc_shape(rw, p.tensor_desc), st.desc(p.tensor_desc)) else { return false };
    let offsets = mixed(&ints(&p.const_offsets), &p.offsets);
    let Some(parts) = nd_tiles(rw, &shape, tile, &offsets, &descs, op) else { return false };
    let layout = drop_inst(&p.layout);
    for (d, offs) in parts {
        let (dynamic, statics) = split_mixed(&offs);
        rw.create(&xegpu::PrefetchNdOp { tensor_desc: d, offsets: dynamic, const_offsets: statics, layout: layout.clone(), ..p.clone() }, op);
    }
    st.done.push(op);
    true
}

/// `dpas` 按 `[批.., M, K, N]` 分块：每个 (批, i, j) 沿 K 累加（MLIR `UnrollDpasOp`）
#[inline(never)]
pub(super) fn dpas(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(d) = rw.ssa().op(op).get::<xegpu::DpasOp>() else { return false };
    if tile.len() < 3 {
        return false;
    }
    let r = tile.len();
    let (m, k, n) = (tile[r - 3], tile[r - 2], tile[r - 1]);
    let batch = &tile[..r - 3];
    let block = |x: i64, y: i64| {
        let mut b = batch.to_vec();
        b.extend([x, y]);
        b
    };
    let (ab, bb, cb) = (block(m, k), block(k, n), block(m, n));
    let (Some(a_shape), Some(b_shape)) = (fixed_vector_dims(rw.ty_of(d.lhs)), fixed_vector_dims(rw.ty_of(d.rhs))) else { return false };
    let Some(av) = tiles(rw, st, d.lhs, &ab, op) else { return false };
    let Some(bv) = tiles(rw, st, d.rhs, &bb, op) else { return false };
    let cv = match d.acc {
        Some(c) => match tiles(rw, st, c, &cb, op) {
            Some(v) => Some(v),
            None => return false,
        },
        None => None,
    };
    if av.len() == 1 && bv.len() == 1 && cv.as_ref().is_none_or(|c| c.len() == 1) {
        return false;
    }
    let nb = batch.len();
    let (mi, ki, ni) = (a_shape[nb] / m, a_shape[nb + 1] / k, b_shape[nb + 1] / n);
    let bi: i64 = (0..nb).map(|i| a_shape[i] / batch[i]).product();
    let res_ty = Type::vector(&cb, &[], rw.ssa().cfg().interners().legacy_type(d.result).element_type().owned());
    let res_h = rw.ssa().cfg().interners().legacy_ty(&res_ty);
    let (la, lb, lc) = (drop_inst(&d.layout_a), drop_inst(&d.layout_b), drop_inst(&d.layout_cd));
    let mut out = Vec::new();
    for bt in 0..bi {
        for i in 0..mi {
            for j in 0..ni {
                let mut acc = cv.as_ref().map(|c| c[(bt * mi * ni + i * ni + j) as usize]);
                for kk in 0..ki {
                    let a = av[(bt * mi * ki + i * ki + kk) as usize];
                    let b = bv[(bt * ki * ni + kk * ni + j) as usize];
                    let x = xegpu::DpasOp { lhs: a, rhs: b, acc, layout_a: la.clone(), layout_b: lb.clone(), layout_cd: lc.clone(), result: res_h, ..d.clone() };
                    acc = Some(rw.create_value(&x, op));
                }
                if let Some(a) = acc {
                    out.push(a);
                }
            }
        }
    }
    st.vecs.push((rw.ssa().op(op).result(0), cb, out));
    st.done.push(op);
    true
}

/// 逐元素 op：每块切出各向量操作数、克隆一份、拼进整值（MLIR `UnrollElementwisePattern`）
#[inline(never)]
pub(super) fn elementwise(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let res = rw.ssa().op(op).result(0);
    let res_ty = rw.ty_of(res);
    let Some(dims) = fixed_vector_dims(&res_ty) else { return false };
    let operands = rw.ssa().op(op).operands().to_vec();
    let mut vec_ops = Vec::new();
    for (i, &v) in operands.iter().enumerate() {
        match fixed_vector_dims(rw.ty_of(v)) {
            Some(d) if d == dims => vec_ops.push(i),
            Some(_) => return false,
            None => {}
        }
    }
    let Some(mut chain) = Chain::new(rw, &res_ty, op) else { return false };
    let t = Type::vector(tile, &[], res_ty.element_type().owned());
    let mut out = Vec::new();
    for off in tile_offsets(&dims, tile) {
        let mut ps = Vec::new();
        for &i in &vec_ops {
            let Some(p) = piece(rw, st, operands[i], tile, &off, op) else { return false };
            ps.push((i, p));
        }
        let mut map = mlircontext::Mapping::default();
        let c = rw.clone(op, &mut map, At::Before(op));
        for (i, p) in ps {
            rw.set_operand(c, i, p);
        }
        let r = rw.ssa().op(c).result(0);
        let h_ty = rw.ssa().cfg().interners().legacy_ty(&t);
        rw.set_result_type(c, r, h_ty);
        let ls: Vec<(usize, Attr)> = st.result_layouts.iter().filter(|(o, _, _)| *o == op).filter_map(|(_, i, l)| Some((*i, l.drop_inst_data()?.attr()))).collect();
        for (i, a) in ls {
            st.attrs.push((c, i, a));
        }
        chain.push(rw, r, &off, op);
        out.push(r);
    }
    chain.finish(st, res, tile, out, op);
    true
}

/// 整个形状按 `tile` 切块后，起点为 `off` 的那一块（行主序下标）
fn piece_at(pieces: &[ValueId], dims: &[i64], tile: &[i64], off: &[i64]) -> Option<ValueId> {
    let mut k = 0i64;
    for d in 0..dims.len() {
        k = k * (dims[d] / tile[d]) + off[d] / tile[d];
    }
    pieces.get(usize::try_from(k).ok()?).copied()
}

/// `#vector.kind<add>` → `add`
fn kind_name(a: Attr) -> Option<alloc::string::String> {
    a.case_of("vector.kind").map(alloc::string::String::from)
}

/// `multi_reduction`：保留维逐块；每块先把归约维上的各块按 `kind` 合并，再对一块做归约（MLIR `UnrollMultiReductionOp`）
#[inline(never)]
pub(super) fn multi_reduction(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(m) = rw.ssa().op(op).get::<vector::MultiDimReductionOp>() else { return false };
    let Some(src) = fixed_vector_dims(rw.ty_of(m.source)) else { return false };
    if tile.len() != src.len() || src.iter().zip(tile).any(|(s, t)| *t == 0 || s % t != 0) {
        return false;
    }
    // 归约成标量：逐块归约、累加值串起来（MLIR vector `UnrollMultiReductionPattern`）
    if fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(m.dest)).is_none() {
        let mut acc = m.acc;
        for off in tile_offsets(&src, tile) {
            let Some(p) = piece(rw, st, m.source, tile, &off, op) else { return false };
            acc = rw.create_value(&vector::MultiDimReductionOp { source: p, acc, ..m.clone() }, op);
        }
        rw.replace_all_uses(rw.ssa().op(op).result(0), acc);
        st.done.push(op);
        return true;
    }
    let Some(kind) = kind_name(&m.kind) else { return false };
    let red = ints(&m.reduction_dims);
    let kept: Vec<usize> = (0..src.len()).filter(|d| !red.contains(&(*d as i64))).collect();
    let rdims: Vec<usize> = (0..src.len()).filter(|d| red.contains(&(*d as i64))).collect();
    let kept_shape: Vec<i64> = kept.iter().map(|&d| src[d]).collect();
    let kept_tile: Vec<i64> = kept.iter().map(|&d| tile[d]).collect();
    let counts: Vec<i64> = rdims.iter().map(|&d| src[d] / tile[d]).collect();
    let ones = vec![1; rdims.len()];
    let dest_ty = rw.ssa().cfg().interners().legacy_type(m.dest).clone();
    let dest = Type::vector(&kept_tile, &[], dest_ty.element_type().owned());
    let Some(mut chain) = Chain::new(rw, &dest_ty, op) else { return false };
    let mut out = Vec::new();
    for koff in tile_offsets(&kept_shape, &kept_tile) {
        let mut base = vec![0; src.len()];
        for (i, &d) in kept.iter().enumerate() {
            base[d] = koff[i];
        }
        let mut parts = Vec::new();
        for ridx in tile_offsets(&counts, &ones) {
            let mut off = base.clone();
            for (i, &d) in rdims.iter().enumerate() {
                off[d] = ridx[i] * tile[d];
            }
            let Some(p) = piece(rw, st, m.source, tile, &off, op) else { return false };
            parts.push(p);
        }
        let mut reduced = parts[0];
        for &p in &parts[1..] {
            let Some(v) = vector_combine(rw, &kind, reduced, p, None, None, op) else { return false };
            reduced = v;
        }
        let Some(acc) = piece(rw, st, m.acc, &kept_tile, &koff, op) else { return false };
        let dest_ty = rw.ssa().cfg().interners().legacy_ty(&dest);
        let n = rw.create_value(&vector::MultiDimReductionOp { source: reduced, acc, dest: dest_ty, ..m.clone() }, op);
        chain.push(rw, n, &koff, op);
        out.push(n);
    }
    chain.finish(st, rw.ssa().op(op).result(0), &kept_tile, out, op);
    true
}

/// `transpose`：结果逐块，取源里对应的（按排列换位的）一块转置（MLIR `UnrollTransposePattern`）
#[inline(never)]
pub(super) fn transpose(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(t) = rw.ssa().op(op).get::<vector::TransposeOp>() else { return false };
    let Some(res) = fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(t.result)) else { return false };
    let perm = ints(&t.permutation);
    if perm.len() != tile.len() || res.iter().zip(tile).any(|(s, t)| *t == 0 || s % t != 0) {
        return false;
    }
    let mut src_tile = vec![0; perm.len()];
    for (i, &p) in perm.iter().enumerate() {
        src_tile[p as usize] = tile[i];
    }
    let res_ty = rw.ssa().cfg().interners().legacy_type(t.result).clone();
    let res_tile_ty = Type::vector(tile, &[], res_ty.element_type().owned());
    let Some(mut chain) = Chain::new(rw, &res_ty, op) else { return false };
    let mut out = Vec::new();
    for off in tile_offsets(&res, tile) {
        let mut soff = vec![0; perm.len()];
        for (i, &p) in perm.iter().enumerate() {
            soff[p as usize] = off[i];
        }
        let Some(p) = piece(rw, st, t.vector, &src_tile, &soff, op) else { return false };
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&res_tile_ty);
        let n = rw.create_value(&vector::TransposeOp { vector: p, result: result_ty, ..t.clone() }, op);
        chain.push(rw, n, &off, op);
        out.push(n);
    }
    chain.finish(st, rw.ssa().op(op).result(0), tile, out, op);
    true
}

/// `broadcast`：结果逐块，标量直接广播；向量源取对应块（源里大小 1 的维取整维）再广播（MLIR `UnrollBroadcastPattern`）
#[inline(never)]
pub(super) fn broadcast(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(b) = rw.ssa().op(op).get::<vector::BroadcastOp>() else { return false };
    let Some(res) = fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(b.vector)) else { return false };
    if tile.len() != res.len() || res.iter().zip(tile).any(|(s, t)| *t == 0 || s % t != 0) {
        return false;
    }
    let src_dims = fixed_vector_dims(rw.ty_of(b.source));
    let full = rw.ssa().cfg().interners().legacy_type(b.vector).clone();
    let ty = Type::vector(tile, &[], full.element_type().owned());
    let Some(mut chain) = Chain::new(rw, &full, op) else { return false };
    let mut out = Vec::new();
    for off in tile_offsets(&res, tile) {
        let source = match &src_dims {
            None => b.source,
            Some(s) => {
                let diff = res.len() - s.len();
                let st_tile: Vec<i64> = s.iter().enumerate().map(|(d, &n)| if n == 1 { 1 } else { tile[diff + d] }).collect();
                let soff: Vec<i64> = s.iter().enumerate().map(|(d, &n)| if n == 1 { 0 } else { off[diff + d] }).collect();
                let Some(p) = piece(rw, st, b.source, &st_tile, &soff, op) else { return false };
                p
            }
        };
        let vector_ty = rw.ssa().cfg().interners().legacy_ty(&ty);
        let n = rw.create_value(&vector::BroadcastOp { source, vector: vector_ty, ..b.clone() }, op);
        chain.push(rw, n, &off, op);
        out.push(n);
    }
    chain.finish(st, rw.ssa().op(op).result(0), tile, out, op);
    true
}

/// gather / scatter 的偏移与掩码逐块：`chunk_size` > 1 时按去掉最后一维的块切，每块再按块内 chunk 加偏移
fn gather_parts(rw: &mut Rewriter<'_, '_>, st: &State, offsets: ValueId, mask: ValueId, tile: &[i64], chunk: i64, op: OpId) -> Option<(Vec<ValueId>, Vec<ValueId>, i64)> {
    if chunk <= 1 {
        // 同上游：先切遮罩再切偏移
        let m = tiles(rw, st, mask, tile, op)?;
        let o = tiles(rw, st, offsets, tile, op)?;
        return Some((o, m, 1));
    }
    let base_tile = &tile[..tile.len().checked_sub(1)?];
    let blocked = *tile.last()?;
    let n = chunk / blocked;
    let base_m = tiles(rw, st, mask, base_tile, op)?;
    let base_o = tiles(rw, st, offsets, base_tile, op)?;
    let mut os = Vec::new();
    let mut ms = Vec::new();
    for (bo, bm) in base_o.into_iter().zip(base_m) {
        let oty = rw.ty_of(bo);
        for i in 0..n {
            ms.push(bm);
            let inc = index(rw, i * blocked, op);
            let oty_h = rw.ssa().cfg().interners().legacy_ty(&oty);
            let incv = rw.create_value(&vector::BroadcastOp { source: inc, vector: oty_h, ..Default::default() }, op);
            os.push(rw.create_value(&arith::AddI { lhs: bo, rhs: incv, result: oty_h, ..Default::default() }, op));
        }
    }
    Some((os, ms, blocked))
}

fn chunk_attr(c: i64) -> Attr {
    Attribute::integer(i128::from(c), Ty::I64)
}

/// `xegpu.load`（gather）逐块（MLIR `UnrollLoadGatherOp`）
#[inline(never)]
pub(super) fn load_gather(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(l) = rw.ssa().op(op).get::<xegpu::LoadGatherOp>() else { return false };
    let chunk = crate::analysis::chunk_size(l.chunk_size.as_ref());
    let Some((os, ms, c)) = gather_parts(rw, st, l.offsets, l.mask, tile, chunk, op) else { return false };
    let value = Type::vector(tile, &[], rw.ssa().cfg().interners().legacy_type(l.value).element_type().owned());
    let layout = drop_inst(&l.layout);
    let mut out = Vec::new();
    for (o, m) in os.into_iter().zip(ms) {
        let n = xegpu::LoadGatherOp { offsets: o, mask: m, chunk_size: Some(chunk_attr(c)), layout: layout.clone(), contiguity: None, value: rw.ssa().cfg().interners().legacy_ty(&value), ..l.clone() };
        out.push(rw.create_value(&n, op));
    }
    st.vecs.push((rw.ssa().op(op).result(0), tile.to_vec(), out));
    st.done.push(op);
    true
}

/// `xegpu.store`（scatter）逐块（MLIR `UnrollStoreScatterOp`）
#[inline(never)]
pub(super) fn store_scatter(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(s) = rw.ssa().op(op).get::<xegpu::StoreScatterOp>() else { return false };
    let chunk = crate::analysis::chunk_size(s.chunk_size.as_ref());
    let Some((os, ms, c)) = gather_parts(rw, st, s.offsets, s.mask, tile, chunk, op) else { return false };
    let Some(vs) = tiles(rw, st, s.value, tile, op) else { return false };
    let layout = drop_inst(&s.layout);
    for ((v, o), m) in vs.into_iter().zip(os).zip(ms) {
        let n = xegpu::StoreScatterOp { value: v, offsets: o, mask: m, chunk_size: Some(chunk_attr(c)), layout: layout.clone(), contiguity: None, ..s.clone() };
        rw.create(&n, op);
    }
    st.done.push(op);
    true
}

/// 矩阵访问的偏移逐块加上块起点（MLIR `addElementwise`）
fn matrix_offsets(rw: &mut Rewriter<'_, '_>, base: &[Ofr], off: &[i64], op: OpId) -> (Vec<ValueId>, Attr) {
    let skip = base.len().saturating_sub(off.len());
    let mut full = base.to_vec();
    for (k, &o) in off.iter().enumerate() {
        if let Some(b) = base.get(skip + k) {
            full[skip + k] = add(rw, *b, o, op);
        }
    }
    split_mixed(&full)
}

/// `load_matrix` 逐块
#[inline(never)]
pub(super) fn load_matrix(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(l) = rw.ssa().op(op).get::<xegpu::LoadMatrixOp>() else { return false };
    let Some(shape) = fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(l.res)) else { return false };
    if shape.len() != tile.len() {
        return false;
    }
    let base = mixed(&ints(&l.const_offsets), &l.offsets);
    let res = Type::vector(tile, &[], rw.ssa().cfg().interners().legacy_type(l.res).element_type().owned());
    let layout = drop_inst(&l.layout);
    let mut out = Vec::new();
    for off in tile_offsets(&shape, tile) {
        let (dynamic, statics) = matrix_offsets(rw, &base, &off, op);
        out.push(rw.create_value(&xegpu::LoadMatrixOp { offsets: dynamic, const_offsets: statics, layout: layout.clone(), res: rw.ssa().cfg().interners().legacy_ty(&res), ..l.clone() }, op));
    }
    st.vecs.push((rw.ssa().op(op).result(0), tile.to_vec(), out));
    st.done.push(op);
    true
}

/// `store_matrix` 逐块
#[inline(never)]
pub(super) fn store_matrix(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(s) = rw.ssa().op(op).get::<xegpu::StoreMatrixOp>() else { return false };
    let Some(shape) = fixed_vector_dims(rw.ty_of(s.data)) else { return false };
    let Some(vs) = tiles(rw, st, s.data, tile, op) else { return false };
    let base = mixed(&ints(&s.const_offsets), &s.offsets);
    let layout = drop_inst(&s.layout);
    for (v, off) in vs.into_iter().zip(tile_offsets(&shape, tile)) {
        let (dynamic, statics) = matrix_offsets(rw, &base, &off, op);
        rw.create(&xegpu::StoreMatrixOp { data: v, offsets: dynamic, const_offsets: statics, layout: layout.clone(), ..s.clone() }, op);
    }
    st.done.push(op);
    true
}

/// `create_mask`：每块的各维大小为 `min(max(原大小 - 起点, 0), 块大小)`（MLIR `UnrollCreateMaskPattern`）
#[inline(never)]
pub(super) fn create_mask(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(c) = rw.ssa().op(op).get::<vector::CreateMaskOp>() else { return false };
    let Some(shape) = fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(c.result)) else { return false };
    if shape.len() != tile.len() || c.mask_dim_sizes.len() != tile.len() {
        return false;
    }
    let ty = Type::vector(tile, &[], Ty::I1);
    let h3 = rw.ssa().cfg().interners().legacy_type(c.result).clone();
    let Some(mut chain) = Chain::new(rw, &h3, op) else { return false };
    let mut out = Vec::new();
    for off in tile_offsets(&shape, tile) {
        let mut sizes = Vec::new();
        for (i, &orig) in c.mask_dim_sizes.iter().enumerate() {
            let o = index(rw, off[i], op);
            let adj = rw.create_value(&arith::SubI { lhs: orig, rhs: o, result: Ty::INDEX, ..Default::default() }, op);
            let zero = index(rw, 0, op);
            let dim = index(rw, tile[i], op);
            let nn = rw.create_value(&arith::MaxSI { lhs: adj, rhs: zero, result: Ty::INDEX, ..Default::default() }, op);
            sizes.push(rw.create_value(&arith::MinSI { lhs: nn, rhs: dim, result: Ty::INDEX, ..Default::default() }, op));
        }
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&ty);
        let n = rw.create_value(&vector::CreateMaskOp { mask_dim_sizes: sizes, result: result_ty, ..Default::default() }, op);
        chain.push(rw, n, &off, op);
        out.push(n);
    }
    chain.finish(st, rw.ssa().op(op).result(0), tile, out, op);
    true
}

/// `constant_mask`：每块的各维大小静态算出（MLIR `UnrollConstantMaskPattern`）
#[inline(never)]
pub(super) fn constant_mask(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(c) = rw.ssa().op(op).get::<vector::ConstantMaskOp>() else { return false };
    let Some(shape) = fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(c.result)) else { return false };
    let dims = ints(&c.mask_dim_sizes);
    if shape.len() != tile.len() || dims.len() != tile.len() {
        return false;
    }
    let ty = Type::vector(tile, &[], Ty::I1);
    let h2 = rw.ssa().cfg().interners().legacy_type(c.result).clone();
    let Some(mut chain) = Chain::new(rw, &h2, op) else { return false };
    let mut out = Vec::new();
    for off in tile_offsets(&shape, tile) {
        let sizes: Vec<i64> = dims.iter().enumerate().map(|(i, &d)| (d - off[i]).max(0).min(tile[i])).collect();
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&ty);
        let n = rw.create_value(&vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&sizes), result: result_ty, ..Default::default() }, op);
        chain.push(rw, n, &off, op);
        out.push(n);
    }
    chain.finish(st, rw.ssa().op(op).result(0), tile, out, op);
    true
}

/// `step`：一个块大小的 `step`，各块加上起点（MLIR `UnrollStepPattern`）
#[inline(never)]
pub(super) fn step(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(s) = rw.ssa().op(op).get::<vector::StepOp>() else { return false };
    let Some(shape) = fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(s.result)) else { return false };
    if shape.len() != 1 || tile.len() != 1 {
        return false;
    }
    let elem = rw.ssa().cfg().interners().legacy_type(s.result).element_type().owned();
    let ty = Type::vector(tile, &[], elem.clone());
    let h1 = rw.ssa().cfg().interners().legacy_type(s.result).clone();
    let Some(mut chain) = Chain::new(rw, &h1, op) else { return false };
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&ty);
    let base = rw.create_value(&vector::StepOp { result: result_ty, ..Default::default() }, op);
    let mut out = Vec::new();
    for off in tile_offsets(&shape, tile) {
        let Some(k) = elem.int_width().map(|(w, _)| Scalar::Int(mlirformat::ApInt::new(w, i128::from(off[0])))) else { return false };
        let value = Attribute::from(Const::splat(k, ty.clone()));
        let h_result = rw.ssa().cfg().interners().legacy_ty(&ty);
        let c = rw.create_value(&arith::Constant { value, result: h_result, ..Default::default() }, op);
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&ty);
        let n = rw.create_value(&arith::AddI { lhs: base, rhs: c, result: result_ty, ..Default::default() }, op);
        chain.push(rw, n, &off, op);
        out.push(n);
    }
    chain.finish(st, rw.ssa().op(op).result(0), tile, out, op);
    true
}

/// `convert_layout`：标量直接用源；两边去掉 `inst_data` 后布局不同才逐块转换，否则就是源（MLIR `UnrollConvertLayoutOp`）
#[inline(never)]
pub(super) fn convert_layout(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(c) = rw.ssa().op(op).get::<xegpu::ConvertLayoutOp>() else { return false };
    let res = rw.ssa().op(op).result(0);
    let (Some(input), Some(target)) = (Layout::of(&c.input_layout), Layout::of(&c.target_layout)) else { return false };
    let Some(shape) = fixed_vector_dims(rw.ssa().cfg().interners().legacy_type(c.result)) else {
        rw.replace_all_uses(res, c.source);
        st.done.push(op);
        return true;
    };
    if input.inst_data().is_empty() || target.inst_data().is_empty() || shape.len() != tile.len() {
        return false;
    }
    match (input.drop_inst_data(), target.drop_inst_data()) {
        (Some(i), Some(t)) if i != t => {
            let Some(pieces) = tiles(rw, st, c.source, tile, op) else { return false };
            let ty = Type::vector(tile, &[], rw.ssa().cfg().interners().legacy_type(c.result).element_type().owned());
            let out = pieces
                .into_iter()
                .map(|p| rw.create_value(&xegpu::ConvertLayoutOp { source: p, input_layout: i.attr(), target_layout: t.attr(), result: rw.ssa().cfg().interners().legacy_ty(&ty), ..c.clone() }, op))
                .collect();
            st.vecs.push((res, tile.to_vec(), out));
        }
        _ => rw.replace_all_uses(res, c.source),
    }
    st.done.push(op);
    true
}

/// `dpas_mx` 按 `[批.., M, K, N, S]` 分块，同 `dpas`，另带两个缩放（MLIR `UnrollDpasMxOp`）
#[inline(never)]
pub(super) fn dpas_mx(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(d) = rw.ssa().op(op).get::<xegpu::DpasMxOp>() else { return false };
    if tile.len() < 4 {
        return false;
    }
    let r = tile.len();
    let (m, k, n, sc) = (tile[r - 4], tile[r - 3], tile[r - 2], tile[r - 1]);
    let batch = &tile[..r - 4];
    let block = |x: i64, y: i64| {
        let mut b = batch.to_vec();
        b.extend([x, y]);
        b
    };
    let (Some(a_shape), Some(b_shape)) = (fixed_vector_dims(rw.ty_of(d.a)), fixed_vector_dims(rw.ty_of(d.b))) else { return false };
    let get = |rw: &mut Rewriter<'_, '_>, v: Option<ValueId>, t: Vec<i64>| -> Option<Option<Vec<ValueId>>> {
        match v {
            None => Some(None),
            Some(v) => tiles(rw, st, v, &t, op).map(Some),
        }
    };
    let Some(Some(av)) = get(rw, Some(d.a), block(m, k)) else { return false };
    let Some(Some(bv)) = get(rw, Some(d.b), block(k, n)) else { return false };
    let Some(cv) = get(rw, d.acc, block(m, n)) else { return false };
    let Some(sav) = get(rw, d.scale_a, block(m, sc)) else { return false };
    let Some(sbv) = get(rw, d.scale_b, block(sc, n)) else { return false };
    let nb = batch.len();
    let (mi, ki, ni) = (a_shape[nb] / m, a_shape[nb + 1] / k, b_shape[nb + 1] / n);
    let bi: i64 = (0..nb).map(|i| a_shape[i] / batch[i]).product();
    let cb = block(m, n);
    let res_ty = Type::vector(&cb, &[], rw.ssa().cfg().interners().legacy_type(d.result).element_type().owned());
    let new = xegpu::DpasMxOp {
        layout_a: drop_inst(&d.layout_a),
        layout_b: drop_inst(&d.layout_b),
        layout_cd: drop_inst(&d.layout_cd),
        layout_a_scale: drop_inst(&d.layout_a_scale),
        layout_b_scale: drop_inst(&d.layout_b_scale),
        result: rw.ssa().cfg().interners().legacy_ty(&res_ty),
        ..d.clone()
    };
    let at = |x: i64| x as usize;
    let mut out = Vec::new();
    for bt in 0..bi {
        for i in 0..mi {
            for j in 0..ni {
                let mut acc = cv.as_ref().map(|c| c[at(bt * mi * ni + i * ni + j)]);
                for kk in 0..ki {
                    let ai = at(bt * mi * ki + i * ki + kk);
                    let bj = at(bt * ki * ni + kk * ni + j);
                    let x = xegpu::DpasMxOp {
                        a: av[ai],
                        b: bv[bj],
                        acc,
                        scale_a: sav.as_ref().map(|s| s[ai]),
                        scale_b: sbv.as_ref().map(|s| s[bj]),
                        ..new.clone()
                    };
                    acc = Some(rw.create_value(&x, op));
                }
                if let Some(a) = acc {
                    out.push(a);
                }
            }
        }
    }
    st.vecs.push((rw.ssa().op(op).result(0), cb, out));
    st.done.push(op);
    true
}
