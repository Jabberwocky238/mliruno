//! 逐 op 按块展开（MLIR `XeGPUUnroll.cpp` 的 `UnrollCreateNdOp` 等与 vector 的逐元素展开）。
//!
//! 不像上游那样每个 op 先拆再拼（`extract_strided_slice` / `insert_strided_slice` 与临时 cast，最后靠折叠消掉），
//! 这里记下每个值已有的分块（[`State`]），后面的 op 直接取；没有分块的向量才现切。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, Const, MemRefType, OpId, Scalar, Type, ValueId};
use mlirformat::At;
use mlirformat::dialects::{arith, memref, vector, xegpu};

use super::super::common::{addi, fixed_dims, index, mixed, split_mixed, tile_offsets, Ofr};
use super::super::layout::{Layout, TensorDesc};
use crate::Rewriter;
use crate::behaviors::ViewTypes;

/// 展开过程中记下的分块
#[derive(Default)]
pub(super) struct State {
    /// 向量值按某块形状切成的各块（行主序）
    pub(super) vecs: Vec<(ValueId, Vec<i64>, Vec<ValueId>)>,
    /// 描述符值换成的新描述符（有批维时每批一个）
    pub(super) descs: Vec<(ValueId, Vec<ValueId>)>,
    /// 已展开、最后要删的原 op（按程序顺序）
    pub(super) done: Vec<OpId>,
}

impl State {
    fn vec(&self, v: ValueId, tile: &[i64]) -> Option<Vec<ValueId>> {
        self.vecs.iter().find(|(x, t, _)| *x == v && t == tile).map(|(_, _, p)| p.clone())
    }

    pub(super) fn desc(&self, v: ValueId) -> Option<Vec<ValueId>> {
        self.descs.iter().find(|(x, _)| *x == v).map(|(_, p)| p.clone())
    }
}

fn ty_of(rw: &Rewriter<'_, '_>, v: ValueId) -> Type<'static> {
    rw.ssa().value(v).ty().owned()
}

fn ints(a: &Attribute<'_>) -> Vec<i64> {
    a.dense_values().or_else(|| a.int_values()).unwrap_or_default()
}

fn drop_inst(a: &Option<Attribute<'static>>) -> Option<Attribute<'static>> {
    a.as_ref().and_then(Layout::of_attr).and_then(|l| l.drop_inst_data()).map(|l| l.attr())
}

/// 块形状的描述符类型（去掉 `inst_data`）
fn unrolled_desc(ty: &Type<'_>, tile: &[i64]) -> Option<Type<'static>> {
    let mut d = TensorDesc::parse(ty)?;
    d.shape = tile.to_vec();
    d.layout = d.layout.and_then(|l| l.drop_inst_data());
    Some(d.ty())
}

/// 值按 `tile` 切成的各块：已有分块直接取；形状正好就是自己；否则逐块 `extract_strided_slice`（MLIR
/// `extractVectorsWithShapeFromValue`）
pub(super) fn tiles(rw: &mut Rewriter<'_, '_>, st: &State, v: ValueId, tile: &[i64], before: OpId) -> Option<Vec<ValueId>> {
    if let Some(p) = st.vec(v, tile) {
        return Some(p);
    }
    let ty = ty_of(rw, v);
    let dims = fixed_dims(&ty)?;
    if dims == tile {
        return Some(vec![v]);
    }
    if dims.len() != tile.len() || dims.iter().zip(tile).any(|(d, t)| *t == 0 || d % t != 0) {
        return None;
    }
    let piece = Type::vector(tile, &[], ty.element_type().owned());
    let strides = vec![1; tile.len()];
    let out = tile_offsets(&dims, tile)
        .into_iter()
        .map(|off| {
            let e = vector::ExtractStridedSliceOp {
                source: v,
                offsets: Attribute::int_array(&off),
                sizes: Attribute::int_array(tile),
                strides: Attribute::int_array(&strides),
                result: piece.clone(),
                ..Default::default()
            };
            rw.create_value(&e, before)
        })
        .collect();
    Some(out)
}

/// 各块拼回整个向量（MLIR `createVectorWithShapeFromValues`）：0 常量上逐块 `insert_strided_slice`
pub(super) fn assemble(rw: &mut Rewriter<'_, '_>, pieces: &[ValueId], full: &Type<'static>, tile: &[i64], at: At) -> Option<ValueId> {
    let dims = fixed_dims(full)?;
    let value = Attribute::from(Const::splat(Scalar::zero(full.element_type())?, full.clone()));
    let c = rw.create_at(&arith::Constant { value, result: full.clone(), ..Default::default() }, at);
    let mut acc = rw.ssa().op(c).result(0);
    let mut last = c;
    let strides = vec![1; tile.len()];
    for (&p, off) in pieces.iter().zip(tile_offsets(&dims, tile)) {
        let i = vector::InsertStridedSliceOp {
            value_to_store: p,
            dest: acc,
            offsets: Attribute::int_array(&off),
            strides: Attribute::int_array(&strides),
            result: full.clone(),
            ..Default::default()
        };
        last = rw.create_at(&i, At::After(last));
        acc = rw.ssa().op(last).result(0);
    }
    Some(acc)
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
pub(super) fn create_nd(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(c) = rw.ssa().op(op).get::<xegpu::CreateNdDescOp>() else { return false };
    let Some(shape) = TensorDesc::parse(&c.tensor_desc).map(|d| d.shape) else { return false };
    let Some(new_ty) = unrolled_desc(&c.tensor_desc, tile) else { return false };
    let src_ty = ty_of(rw, c.source);
    let rank = shape.len();
    if rank <= 2 || MemRefType::try_from(&src_ty).is_err() {
        let n = rw.create_value(&xegpu::CreateNdDescOp { tensor_desc: new_ty, ..c.clone() }, op);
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
            result: sub_ty,
            ..Default::default()
        };
        let sv = rw.create_value(&sv, op);
        descs.push(rw.create_value(&xegpu::CreateNdDescOp { source: sv, tensor_desc: new_ty.clone(), ..Default::default() }, op));
    }
    st.descs.push((rw.ssa().op(op).result(0), descs));
    st.done.push(op);
    true
}

fn desc_shape(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<Vec<i64>> {
    Some(TensorDesc::parse(rw.ssa().value(v).ty())?.shape)
}

/// `load_nd` 逐块读
pub(super) fn load_nd(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let Some(l) = rw.ssa().op(op).get::<xegpu::LoadNdOp>() else { return false };
    let (Some(shape), Some(descs)) = (desc_shape(rw, l.tensor_desc), st.desc(l.tensor_desc)) else { return false };
    let offsets = mixed(&ints(&l.const_offsets), &l.offsets);
    let Some(parts) = nd_tiles(rw, &shape, tile, &offsets, &descs, op) else { return false };
    let value = Type::vector(tile, &[], l.value.element_type().owned());
    let layout = drop_inst(&l.layout);
    let mut out = Vec::new();
    for (d, offs) in parts {
        let (dynamic, statics) = split_mixed(&offs);
        let n = xegpu::LoadNdOp { tensor_desc: d, offsets: dynamic, const_offsets: statics, value: value.clone(), layout: layout.clone(), ..l.clone() };
        out.push(rw.create_value(&n, op));
    }
    st.vecs.push((rw.ssa().op(op).result(0), tile.to_vec(), out));
    st.done.push(op);
    true
}

/// `store_nd` 逐块写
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
    let (Some(a_shape), Some(b_shape)) = (fixed_dims(&ty_of(rw, d.lhs)), fixed_dims(&ty_of(rw, d.rhs))) else { return false };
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
    let res_ty = Type::vector(&cb, &[], d.result.element_type().owned());
    let (la, lb, lc) = (drop_inst(&d.layout_a), drop_inst(&d.layout_b), drop_inst(&d.layout_cd));
    let mut out = Vec::new();
    for bt in 0..bi {
        for i in 0..mi {
            for j in 0..ni {
                let mut acc = cv.as_ref().map(|c| c[(bt * mi * ni + i * ni + j) as usize]);
                for kk in 0..ki {
                    let a = av[(bt * mi * ki + i * ki + kk) as usize];
                    let b = bv[(bt * ki * ni + kk * ni + j) as usize];
                    let x = xegpu::DpasOp { lhs: a, rhs: b, acc, layout_a: la.clone(), layout_b: lb.clone(), layout_cd: lc.clone(), result: res_ty.clone(), ..d.clone() };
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

/// 逐元素 op：每块克隆一份，向量操作数取对应块（MLIR `UnrollElementwisePattern`）
pub(super) fn elementwise(rw: &mut Rewriter<'_, '_>, st: &mut State, op: OpId, tile: &[i64]) -> bool {
    let res = rw.ssa().op(op).result(0);
    let res_ty = ty_of(rw, res);
    let Some(dims) = fixed_dims(&res_ty) else { return false };
    let operands = rw.ssa().op(op).operands().to_vec();
    let mut per: Vec<Option<Vec<ValueId>>> = Vec::new();
    for &v in &operands {
        let t = ty_of(rw, v);
        per.push(match fixed_dims(&t) {
            Some(d) if d == dims => match tiles(rw, st, v, tile, op) {
                Some(p) => Some(p),
                None => return false,
            },
            Some(_) => return false,
            None => None,
        });
    }
    let n = tile_offsets(&dims, tile).len();
    let mut out = Vec::new();
    for k in 0..n {
        let mut map = mlirformat::Mapping::default();
        let c = rw.clone(op, &mut map, At::Before(op));
        for (i, p) in per.iter().enumerate() {
            if let Some(p) = p {
                rw.set_operand(c, i, p[k]);
            }
        }
        let r = rw.ssa().op(c).result(0);
        let t = Type::vector(tile, &[], res_ty.element_type().owned());
        rw.set_result_type(c, r, t);
        out.push(r);
    }
    st.vecs.push((res, tile.to_vec(), out));
    st.done.push(op);
    true
}
