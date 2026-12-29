//! 各 op 的分发规则（MLIR `WgToSg*` 各 pattern）。每条规则：布局不是工作组级就不动；否则按 `sg_data` 建本子组的
//! 若干块，记下原值到各块的对应，原 op 留到最后删。

use crate::analysis::{LayoutOps, fixed_vector_dims};
use crate::consts::IrBuild;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, ShapedKind, Traits, Ty, TypeData, ValueId};
use mlirformat::{Const, Scalar, Shaped};
use mlirformat::dialects::{arith, gpu, memref, vector, xegpu};
use mlircontext::{At, Mapping};

use crate::passes::dialects::xegpu::common::{Ofr, mixed, split_mixed};
use mlirformat::dialects::xegpu::{DistributeLayout as Layout, LayoutAttr, TensorDesc};
use super::coords::{self, Bin, as_ofr};
use super::Cx;
use crate::behaviors::vector_combine;

fn ints(a: Attr) -> Vec<i64> {
    a.ints().unwrap_or_default()
}

fn of(a: Option<Attr>) -> Option<Layout> {
    a.and_then(Layout::of)
}

fn wg(a: Option<Attr>) -> Option<Layout> {
    of(a).filter(Layout::for_workgroup)
}

/// 去掉 `sg_layout`、`sg_data` 后的布局属性
fn drop_sg(l: Option<&Layout>) -> Option<Attr> {
    l.and_then(Layout::drop_sg_layout_and_data).map(|l| l.attr())
}

fn ty(c: &Cx<'_, '_, '_>, v: ValueId) -> Ty {
    c.rw.ssa().value(v).ty().owned()
}

/// 改写一个 op；不归这里管或不合条件时返回 `false`
pub(super) fn convert(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let r = c.rw.ssa().op(op);
    let ok = if r.is::<xegpu::CreateNdDescOp>() {
        create_nd(c, op)
    } else if r.is::<xegpu::LoadNdOp>() {
        load_nd(c, op)
    } else if r.is::<xegpu::StoreNdOp>() {
        store_nd(c, op)
    } else if r.is::<xegpu::PrefetchNdOp>() {
        prefetch_nd(c, op)
    } else if r.is::<xegpu::DpasOp>() {
        dpas(c, op)
    } else if r.is::<xegpu::DpasMxOp>() {
        dpas_mx(c, op)
    } else if r.is::<vector::BroadcastOp>() {
        broadcast(c, op)
    } else if r.is::<xegpu::ConvertLayoutOp>() {
        convert_layout(c, op)
    } else if r.is::<arith::Constant>() {
        constant(c, op)
    } else if r.is::<xegpu::LoadGatherOp>() {
        load_gather(c, op)
    } else if r.is::<xegpu::StoreScatterOp>() {
        store_scatter(c, op)
    } else if r.is::<xegpu::LoadMatrixOp>() {
        load_matrix(c, op)
    } else if r.is::<xegpu::StoreMatrixOp>() {
        store_matrix(c, op)
    } else if r.is::<vector::StepOp>() {
        step(c, op)
    } else if r.is::<vector::ShapeCastOp>() {
        unary(c, op, |c, s, t| c.rw.create_value(&vector::ShapeCastOp { source: s, result: c.rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    } else if r.is::<vector::BitCastOp>() {
        unary(c, op, |c, s, t| c.rw.create_value(&vector::BitCastOp { source: s, result: c.rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    } else if let Some(t) = r.get::<vector::TransposeOp>() {
        let perm = t.permutation.clone();
        c.info.opnd(op, 0).is_some_and(Layout::for_workgroup)
            && unary(c, op, move |c, s, t| c.rw.create_value(&vector::TransposeOp { vector: s, permutation: perm.clone(), result: c.rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    } else if r.is::<vector::MultiDimReductionOp>() {
        multi_reduction(c, op)
    } else if r.is::<vector::ConstantMaskOp>() || r.is::<vector::CreateMaskOp>() {
        mask(c, op)
    } else if r.is::<vector::InterleaveOp>() {
        interleave(c, op)
    } else if r.is::<vector::DeinterleaveOp>() {
        deinterleave(c, op)
    } else {
        elementwise(c, op)
    };
    if ok {
        c.st.done(op);
    }
    ok
}

/// 本子组的各块偏移（MLIR `genOffsetsList`）：子组号（按 `sg_id_range` 调整）拆出各块坐标，右对齐加到原偏移上
fn offsets_list(c: &mut Cx<'_, '_, '_>, op: OpId, layout: &Layout, orig: &[Ofr], shape: &[i64]) -> Option<Vec<Vec<Ofr>>> {
    if orig.is_empty() || !layout.for_workgroup() {
        return None;
    }
    let id = coords::sg_id(c.rw, op, Some(layout), op)?;
    let cs = coords::coords(c.rw, layout, id, shape, op)?;
    let mut out = Vec::new();
    for sg in cs {
        let sg: Vec<Ofr> = sg.iter().map(|&v| as_ofr(c.rw, v)).collect();
        out.push(coords::add_right_aligned(c.rw, &sg, orig, op));
    }
    Some(out)
}

fn create_nd(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(cn) = c.rw.ssa().op(op).get::<xegpu::CreateNdDescOp>() else { return false };
    let res = c.rw.ssa().op(op).result(0);
    let Some(l) = c.info.wg(res).cloned() else { return false };
    let Some(mut d) = TensorDesc::of(c.rw.ssa().cfg().interners().legacy_type(cn.tensor_desc)) else { return false };
    let (sub, n) = l.sg_shape_and_count(&d.shape);
    d.shape = sub;
    d.layout = l.drop_sg_layout_and_data();
    let t = d.ty();
    let ps = (0..n).map(|_| c.rw.create_value(&xegpu::CreateNdDescOp { tensor_desc: c.rw.ssa().cfg().interners().legacy_ty(&t), ..cn.clone() }, op)).collect();
    c.st.set(res, ps);
    true
}

/// `load_nd` / `store_nd` / `prefetch_nd` 共用：描述符布局、原偏移、各块偏移
fn nd_offsets(c: &mut Cx<'_, '_, '_>, op: OpId, desc: ValueId, statics: Attr, dynamic: &[ValueId]) -> Option<Vec<Vec<Ofr>>> {
    let l = c.info.wg(desc)?.clone();
    let orig = mixed(&ints(statics), dynamic);
    let shape = TensorDesc::of(&ty(c, desc))?.shape;
    offsets_list(c, op, &l, &orig, &shape)
}

fn load_nd(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(l) = c.rw.ssa().op(op).get::<xegpu::LoadNdOp>() else { return false };
    let Some(offs) = nd_offsets(c, op, l.tensor_desc, &l.const_offsets, &l.offsets) else { return false };
    let layout = drop_sg(of(l.layout.as_ref()).as_ref());
    let elem = c.rw.ssa().cfg().interners().legacy_type(l.value).element_type().owned();
    let mut ps = Vec::new();
    for (d, off) in c.st.pieces(l.tensor_desc).into_iter().zip(offs) {
        let Some(dt) = TensorDesc::of(&ty(c, d)) else { return false };
        let (dynamic, statics) = split_mixed(&off);
        let n = xegpu::LoadNdOp {
            tensor_desc: d,
            offsets: dynamic,
            const_offsets: statics,
            packed: false,
            transpose: None,
            layout: layout.clone(),
            value: c.rw.ssa().cfg().interners().legacy_ty(&Type::vector(&dt.shape, &[], elem.clone())),
            ..l.clone()
        };
        ps.push(c.rw.create_value(&n, op));
    }
    c.st.set(c.rw.ssa().op(op).result(0), ps);
    true
}

fn store_nd(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(s) = c.rw.ssa().op(op).get::<xegpu::StoreNdOp>() else { return false };
    let Some(offs) = nd_offsets(c, op, s.tensor_desc, &s.const_offsets, &s.offsets) else { return false };
    let layout = drop_sg(of(s.layout.as_ref()).as_ref());
    for ((v, d), off) in c.st.pieces(s.value).into_iter().zip(c.st.pieces(s.tensor_desc)).zip(offs) {
        let (dynamic, statics) = split_mixed(&off);
        c.rw.create(&xegpu::StoreNdOp { value: v, tensor_desc: d, offsets: dynamic, const_offsets: statics, layout: layout.clone(), ..s.clone() }, op);
    }
    true
}

fn prefetch_nd(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(p) = c.rw.ssa().op(op).get::<xegpu::PrefetchNdOp>() else { return false };
    let Some(offs) = nd_offsets(c, op, p.tensor_desc, &p.const_offsets, &p.offsets) else { return false };
    let layout = drop_sg(of(p.layout.as_ref()).as_ref());
    for (d, off) in c.st.pieces(p.tensor_desc).into_iter().zip(offs) {
        let (dynamic, statics) = split_mixed(&off);
        c.rw.create(&xegpu::PrefetchNdOp { tensor_desc: d, offsets: dynamic, const_offsets: statics, layout: layout.clone(), ..p.clone() }, op);
    }
    true
}

/// `dpas` 结果块形状：`[批.., a 的行, b 的列]`
fn dpas_shape(c: &Cx<'_, '_, '_>, a: ValueId, b: ValueId) -> Option<Vec<i64>> {
    let (a, b) = (fixed_vector_dims(&ty(c, a))?, fixed_vector_dims(&ty(c, b))?);
    let mut s = a[..a.len().checked_sub(2)?].to_vec();
    s.push(a[a.len() - 2]);
    s.push(*b.last()?);
    Some(s)
}

fn dpas(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(d) = c.rw.ssa().op(op).get::<xegpu::DpasOp>() else { return false };
    if fixed_vector_dims(c.rw.ssa().cfg().interners().legacy_type(d.result)).is_none_or(|r| r.len() < 2) || wg(d.layout_cd.as_ref()).is_none() {
        return false;
    }
    let (Some(la), Some(lb), Some(lc)) = (of(d.layout_a.as_ref()), of(d.layout_b.as_ref()), of(d.layout_cd.as_ref())) else { return false };
    let accs = d.acc.map(|a| c.st.pieces(a));
    let mut i = 0;
    let mut ps = Vec::new();
    for a in c.st.pieces(d.lhs) {
        for b in c.st.pieces(d.rhs) {
            let acc = accs.as_ref().and_then(|x| x.get(i).copied());
            if accs.is_some() {
                i += 1;
            }
            let Some(shape) = dpas_shape(c, a, b) else { return false };
            let n = xegpu::DpasOp {
                lhs: a,
                rhs: b,
                acc,
                layout_a: drop_sg(Some(&la)),
                layout_b: drop_sg(Some(&lb)),
                layout_cd: drop_sg(Some(&lc)),
                result: c.rw.ssa().cfg().interners().legacy_ty(&Type::vector(&shape, &[], c.rw.ssa().cfg().interners().legacy_type(d.result).element_type().owned())),
                ..Default::default()
            };
            ps.push(c.rw.create_value(&n, op));
        }
    }
    c.st.set(c.rw.ssa().op(op).result(0), ps);
    true
}

fn dpas_mx(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(d) = c.rw.ssa().op(op).get::<xegpu::DpasMxOp>() else { return false };
    if fixed_vector_dims(c.rw.ssa().cfg().interners().legacy_type(d.result)).is_none_or(|r| r.len() < 2) || wg(d.layout_cd.as_ref()).is_none() {
        return false;
    }
    let ls = [&d.layout_a, &d.layout_b, &d.layout_cd, &d.layout_a_scale, &d.layout_b_scale].map(|x| of(x.as_ref()));
    if ls.iter().any(Option::is_none) {
        return false;
    }
    let accs = d.acc.map(|a| c.st.pieces(a));
    let sa = d.scale_a.map(|a| c.st.pieces(a));
    let sb = d.scale_b.map(|a| c.st.pieces(a));
    let mut i = 0;
    let mut ps = Vec::new();
    for (ia, a) in c.st.pieces(d.a).into_iter().enumerate() {
        for (ib, b) in c.st.pieces(d.b).into_iter().enumerate() {
            let acc = accs.as_ref().and_then(|x| x.get(i).copied());
            if accs.is_some() {
                i += 1;
            }
            let Some(shape) = dpas_shape(c, a, b) else { return false };
            let n = xegpu::DpasMxOp {
                a,
                b,
                acc,
                scale_a: sa.as_ref().and_then(|x| x.get(ia).copied()),
                scale_b: sb.as_ref().and_then(|x| x.get(ib).copied()),
                layout_a: drop_sg(ls[0].as_ref()),
                layout_b: drop_sg(ls[1].as_ref()),
                layout_cd: drop_sg(ls[2].as_ref()),
                layout_a_scale: drop_sg(ls[3].as_ref()),
                layout_b_scale: drop_sg(ls[4].as_ref()),
                result: c.rw.ssa().cfg().interners().legacy_ty(&Type::vector(&shape, &[], c.rw.ssa().cfg().interners().legacy_type(d.result).element_type().owned())),
                ..Default::default()
            };
            ps.push(c.rw.create_value(&n, op));
        }
    }
    c.st.set(c.rw.ssa().op(op).result(0), ps);
    true
}

/// 结果的工作组布局与子组块类型、块数
fn result_split(c: &Cx<'_, '_, '_>, op: OpId) -> Option<(Layout, Vec<i64>, Ty, usize)> {
    let res = c.rw.ssa().op(op).result(0);
    let l = c.info.wg(res)?.clone();
    let t = ty(c, res);
    let dims = fixed_vector_dims(&t)?;
    let (sub, n) = l.sg_shape_and_count(&dims);
    let nt = Type::vector(&sub, &[], t.element_type().owned());
    Some((l, sub, nt, n))
}

fn broadcast(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(b) = c.rw.ssa().op(op).get::<vector::BroadcastOp>() else { return false };
    let Some((_, _, nt, n)) = result_split(c, op) else { return false };
    let src = c.st.pieces(b.source);
    let mut ps = Vec::new();
    for _ in 0..n / src.len().max(1) {
        for &s in &src {
            ps.push(c.rw.create_value(&vector::BroadcastOp { source: s, vector: c.rw.ssa().cfg().interners().legacy_ty(&nt), ..Default::default() }, op));
        }
    }
    c.st.set(c.rw.ssa().op(op).result(0), ps);
    true
}

/// 结果逐块、源逐块一一对应的 op（`shape_cast`、`bitcast`、`transpose`）
fn unary(c: &mut Cx<'_, '_, '_>, op: OpId, mut make: impl FnMut(&mut Cx<'_, '_, '_>, ValueId, Ty) -> ValueId) -> bool {
    let Some((_, _, nt, _)) = result_split(c, op) else { return false };
    let src = c.rw.ssa().op(op).operand(0);
    if fixed_vector_dims(&ty(c, src)).is_none() {
        return false;
    }
    let ps = c.st.pieces(src).into_iter().map(|s| make(c, s, nt.clone())).collect();
    c.st.set(c.rw.ssa().op(op).result(0), ps);
    true
}

fn interleave(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(i) = c.rw.ssa().op(op).get::<vector::InterleaveOp>() else { return false };
    let Some((_, _, nt, _)) = result_split(c, op) else { return false };
    let ps = c.st.pieces(i.lhs).into_iter().zip(c.st.pieces(i.rhs)).map(|(l, r)| c.rw.create_value(&vector::InterleaveOp { lhs: l, rhs: r, result: c.rw.ssa().cfg().interners().legacy_ty(&nt), ..Default::default() }, op)).collect();
    c.st.set(c.rw.ssa().op(op).result(0), ps);
    true
}

fn deinterleave(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(d) = c.rw.ssa().op(op).get::<vector::DeinterleaveOp>() else { return false };
    let res = c.rw.ssa().op(op).results().to_vec();
    if c.info.wg(res[0]).is_none() && c.st.conv.get(&d.source).is_none() {
        return false;
    }
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for s in c.st.pieces(d.source) {
        let Some(mut dims) = fixed_vector_dims(&ty(c, s)) else { return false };
        if let Some(x) = dims.last_mut() {
            *x /= 2;
        }
        let t = Type::vector(&dims, &[], c.rw.ssa().cfg().interners().legacy_type(d.res1).element_type().owned());
        let n = c.rw.create(&vector::DeinterleaveOp { source: s, res1: c.rw.ssa().cfg().interners().legacy_ty(&t), res2: c.rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op);
        a.push(c.rw.ssa().op(n).result(0));
        b.push(c.rw.ssa().op(n).result(1));
    }
    c.st.set(res[0], a);
    c.st.set(res[1], b);
    true
}

/// 逐元素 op（MLIR `WgToSgElementwiseOp`）：各操作数块数相同，逐块克隆、去掉布局属性
fn elementwise(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let r = c.rw.ssa().op(op);
    let d = r.data();
    if !matches!(r.name().split('.').next(), Some("arith" | "math")) || r.results().len() != 1 || !c.pass.ctx().has_trait(d, Traits::ELEMENTWISE) {
        return false;
    }
    let res = r.result(0);
    let Some(shape) = fixed_vector_dims(&ty(c, res)) else { return false };
    let operands = r.operands().to_vec();
    if operands.iter().any(|&v| fixed_vector_dims(&ty(c, v)).as_ref() != Some(&shape)) {
        return false;
    }
    let Some((_, _, nt, _)) = result_split(c, op) else { return false };
    let mut lists: Vec<Vec<ValueId>> = operands.iter().map(|&v| c.st.pieces(v)).collect();
    // 方言转换先试着折叠非法 op：可交换 op 的常量操作数换到右边（MLIR `foldCommutative`）
    let konst = |c: &Cx<'_, '_, '_>, v: ValueId| c.rw.ssa().value(v).defining_op().is_some_and(|d| c.pass.ctx().has_trait(c.rw.ssa().op(d).data(), Traits::CONSTANT_LIKE));
    if operands.len() == 2 && c.pass.ctx().has_trait(d, Traits::IS_COMMUTATIVE) && konst(c, operands[0]) && !konst(c, operands[1]) {
        lists.swap(0, 1);
    }
    let n = lists.first().map_or(0, Vec::len);
    if lists.iter().any(|l| l.len() != n) {
        return false;
    }
    let mut ps = Vec::new();
    for i in 0..n {
        let k = c.rw.clone(op, &mut Mapping::default(), At::Before(op));
        for (j, l) in lists.iter().enumerate() {
            c.rw.set_operand(k, j, l[i]);
        }
        let kr = c.rw.ssa().op(k).result(0);
        let h_ty = c.rw.ssa().cfg().interners().legacy_ty(&nt);
        c.rw.set_result_type(k, kr, h_ty);
        c.st.strip.push(k);
        ps.push(kr);
    }
    c.st.set(res, ps);
    true
}

/// `memref<字节数xi8, 3>`（共享本地内存）
fn slm_type(bytes: i64) -> Ty {
    TypeData::Shaped(Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(vec![Dim::from(bytes)]), elem: Box::new(Ty::I8), extras: vec![Attribute::integer(3, Ty::I64)] }))
}

/// `!xegpu.mem_desc<形状x元素>`
fn mem_desc_type(shape: &[i64], elem: Ty) -> Ty {
    xegpu::MemDesc { shape: shape.to_vec(), elem: elem.to_static(), mem_layout: None }.ty()
}

fn elem_bytes(t: Ty) -> Option<i64> {
    Some(i64::from(t.bit_width()?) / 8)
}

/// 共享本地内存的 `alloca` + `create_mem_desc`
fn slm(c: &mut Cx<'_, '_, '_>, shape: &[i64], elem: Ty, op: OpId) -> Option<ValueId> {
    let bytes = shape.iter().product::<i64>() * elem_bytes(elem)?;
    let slm = c.rw.ssa().cfg().interners().legacy_ty(&slm_type(bytes));
    let a = c.rw.create_value(&memref::AllocaOp { memref: slm, ..Default::default() }, op);
    Some(c.rw.create_value(&xegpu::CreateMemDescOp { source: a, mem_desc: c.rw.ssa().cfg().interners().legacy_ty(&mem_desc_type(shape, elem)), ..Default::default() }, op))
}

fn dyn_offsets(vs: &[ValueId]) -> (Vec<ValueId>, Attr) {
    let xs: Vec<Ofr> = vs.iter().map(|&v| Ofr::V(v)).collect();
    split_mixed(&xs)
}

fn convert_layout(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(cl) = c.rw.ssa().op(op).get::<xegpu::ConvertLayoutOp>() else { return false };
    let (Some(input), Some(target)) = (wg(Some(&cl.input_layout)), wg(Some(&cl.target_layout))) else { return false };
    let res = c.rw.ssa().op(op).result(0);
    let Some(shape) = fixed_vector_dims(c.rw.ssa().cfg().interners().legacy_type(cl.result)) else {
        c.st.set(res, vec![cl.source]);
        return true;
    };
    if input.sg_compatible(&target, &shape) {
        let (i, t) = (input.drop_sg_layout_and_data(), target.drop_sg_layout_and_data());
        let mut ps = c.st.pieces(cl.source);
        if let (Some(i), Some(t)) = (i, t) {
            for p in &mut ps {
                let pt = ty(c, *p);
                *p = c.rw.create_value(&xegpu::ConvertLayoutOp { source: *p, input_layout: i.attr(), target_layout: t.attr(), result: c.rw.ssa().cfg().interners().legacy_ty(&pt), ..Default::default() }, op);
            }
        }
        c.st.set(res, ps);
        return true;
    }
    let elem = c.rw.ssa().cfg().interners().legacy_type(cl.result).element_type().owned();
    let Some(md) = slm(c, &shape, &elem, op) else { return false };
    let id = c.rw.create_value(&gpu::SubgroupIdOp { result: Ty::INDEX, ..Default::default() }, op);
    let Some(stores) = coords::coords(c.rw, &input, id, &shape, op) else { return false };
    for (src, cs) in c.st.pieces(cl.source).into_iter().zip(stores) {
        let (dynamic, statics) = dyn_offsets(&cs);
        c.rw.create(&xegpu::StoreMatrixOp { data: src, mem_desc: md, offsets: dynamic, const_offsets: statics, ..Default::default() }, op);
    }
    c.rw.create(&gpu::BarrierOp::default(), op);
    let Some(loads) = coords::coords(c.rw, &target, id, &shape, op) else { return false };
    let lt = Type::vector(&target.sg_data(), &[], elem);
    let layout = drop_sg(Some(&target));
    let mut ps = Vec::new();
    for cs in loads {
        let (dynamic, statics) = dyn_offsets(&cs);
        ps.push(c.rw.create_value(&xegpu::LoadMatrixOp { mem_desc: md, offsets: dynamic, const_offsets: statics, layout: layout.clone(), res: c.rw.ssa().cfg().interners().legacy_ty(&lt), ..Default::default() }, op));
    }
    c.st.set(res, ps);
    true
}

fn constant(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(k) = c.rw.ssa().op(op).get::<arith::Constant>() else { return false };
    let Some(wg_shape) = fixed_vector_dims(c.rw.ssa().cfg().interners().legacy_type(k.result)) else { return false };
    let Some((l, sub, nt, n)) = result_split(c, op) else { return false };
    let Ok(cv) = Const::try_from(&k.value) else { return false };
    if !cv.elements {
        return false;
    }
    let res = c.rw.ssa().op(op).result(0);
    if cv.is_splat() {
        let a = Attribute::from(Const::splat(cv.values[0], nt.clone()));
        let ps = (0..n).map(|_| c.rw.create_value(&arith::Constant { value: a.clone(), result: c.rw.ssa().cfg().interners().legacy_ty(&nt), ..Default::default() }, op)).collect();
        c.st.set(res, ps);
        return true;
    }
    if sub == wg_shape {
        let v = c.rw.create_value(&arith::Constant { value: k.value.clone(), result: k.result.clone(), ..Default::default() }, op);
        c.st.set(res, vec![v]);
        return true;
    }
    if *c.rw.ssa().cfg().interners().legacy_type(k.result).element_type() != Ty::INDEX || wg_shape.len() > 2 {
        return false;
    }
    let vals: Option<Vec<i64>> = cv.values.iter().map(|s| s.int().map(|x| x.signed() as i64)).collect();
    let Some(vals) = vals else { return false };
    let (rows, cols) = if wg_shape.len() == 1 { (1, wg_shape[0]) } else { (wg_shape[0], wg_shape[1]) };
    let at = |r: i64, q: i64| vals[(r * cols + q) as usize];
    let col_stride = if cols > 1 { at(0, 1) - at(0, 0) } else { 0 };
    let row_stride = if rows > 1 { at(1, 0) - at(0, 0) } else { 0 };
    for r in 0..rows {
        for q in 0..cols {
            if (q > 0 && cols > 1 && at(r, q) - at(r, q - 1) != col_stride) || (r > 0 && rows > 1 && at(r, q) - at(r - 1, q) != row_stride) {
                return false;
            }
        }
    }
    let (tr, tc) = if sub.len() == 1 { (1, sub[0]) } else { (sub[0], sub[sub.len() - 1]) };
    let base_vals: Vec<Scalar> = (0..tr).flat_map(|r| (0..tc).map(move |q| (r, q))).map(|(r, q)| cv.values[(r * cols + q) as usize]).collect();
    let base_attr = Attribute::from(Const { ty: nt.clone(), values: base_vals, elements: true });
    let base = c.rw.create_value(&arith::Constant { value: base_attr, result: c.rw.ssa().cfg().interners().legacy_ty(&nt), ..Default::default() }, op);
    let id = c.rw.create_value(&gpu::SubgroupIdOp { result: Ty::INDEX, ..Default::default() }, op);
    let Some(offs) = coords::coords(c.rw, &l, id, &wg_shape, op) else { return false };
    let mut strides = vec![c.rw.index_const(col_stride, At::Before(op))];
    if rows > 1 {
        strides.insert(0, c.rw.index_const(row_stride, At::Before(op)));
    }
    let mut ps = Vec::new();
    for o in offs {
        let mut acc = c.rw.index_const(0, At::Before(op));
        for (i, &s) in strides.iter().enumerate() {
            let m = coords::bin(c.rw, Bin::Mul, o[i], s, op);
            acc = coords::bin(c.rw, Bin::Add, acc, m, op);
        }
        let b = c.rw.create_value(&vector::BroadcastOp { source: acc, vector: c.rw.ssa().cfg().interners().legacy_ty(&nt), ..Default::default() }, op);
        let h = c.rw.ssa().cfg().interners().legacy_ty(&nt);
        ps.push(c.rw.create_value(&arith::AddI { lhs: base, rhs: b, result: h, ..Default::default() }, op));
    }
    c.st.set(res, ps);
    true
}

fn chunk_attr(a: Option<Attr>) -> Attr {
    let k = a.and_then(|a| a.as_i64()).map_or(1, i128::from);
    Attribute::integer(k, Ty::I64)
}

/// `load` / `store` 的偏移与遮罩都已分好块且形状相同
fn gathered(c: &Cx<'_, '_, '_>, offsets: ValueId, mask: ValueId) -> Option<(Vec<ValueId>, Vec<ValueId>)> {
    let (o, m) = (c.st.pieces(offsets), c.st.pieces(mask));
    let (ot, mt) = (fixed_vector_dims(&ty(c, *o.first()?))?, fixed_vector_dims(&ty(c, *m.first()?))?);
    (ot == mt).then_some((o, m))
}

fn load_gather(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(l) = c.rw.ssa().op(op).get::<xegpu::LoadGatherOp>() else { return false };
    let Some(layout) = wg(l.layout.as_ref()) else { return false };
    let Some(shape) = fixed_vector_dims(c.rw.ssa().cfg().interners().legacy_type(l.value)) else { return false };
    let Some((os, ms)) = gathered(c, l.offsets, l.mask) else { return false };
    let nt = Type::vector(&layout.sg_shape_and_count(&shape).0, &[], c.rw.ssa().cfg().interners().legacy_type(l.value).element_type().owned());
    let new_layout = drop_sg(Some(&layout));
    let mut ps = Vec::new();
    for (o, m) in os.into_iter().zip(ms) {
        let n = xegpu::LoadGatherOp { offsets: o, mask: m, chunk_size: Some(chunk_attr(l.chunk_size.as_ref())), layout: new_layout.clone(), contiguity: None, value: c.rw.ssa().cfg().interners().legacy_ty(&nt), ..l.clone() };
        ps.push(c.rw.create_value(&n, op));
    }
    c.st.set(c.rw.ssa().op(op).result(0), ps);
    true
}

fn store_scatter(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(s) = c.rw.ssa().op(op).get::<xegpu::StoreScatterOp>() else { return false };
    let Some(layout) = wg(s.layout.as_ref()) else { return false };
    if fixed_vector_dims(&ty(c, s.value)).is_none() {
        return false;
    }
    let Some((os, ms)) = gathered(c, s.offsets, s.mask) else { return false };
    let new_layout = drop_sg(Some(&layout));
    for ((v, o), m) in c.st.pieces(s.value).into_iter().zip(os).zip(ms) {
        let n = xegpu::StoreScatterOp { value: v, offsets: o, mask: m, chunk_size: Some(chunk_attr(s.chunk_size.as_ref())), layout: new_layout.clone(), contiguity: None, ..s.clone() };
        c.rw.create(&n, op);
    }
    true
}

fn load_matrix(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(l) = c.rw.ssa().op(op).get::<xegpu::LoadMatrixOp>() else { return false };
    let Some(layout) = wg(l.layout.as_ref()) else { return false };
    let Some(shape) = fixed_vector_dims(c.rw.ssa().cfg().interners().legacy_type(l.res)) else { return false };
    let orig = mixed(&ints(&l.const_offsets), &l.offsets);
    let Some(offs) = offsets_list(c, op, &layout, &orig, &shape) else { return false };
    let nt = Type::vector(&layout.sg_shape_and_count(&shape).0, &[], c.rw.ssa().cfg().interners().legacy_type(l.res).element_type().owned());
    let new_layout = drop_sg(Some(&layout));
    let mut ps = Vec::new();
    for off in offs {
        let (dynamic, statics) = split_mixed(&off);
        ps.push(c.rw.create_value(&xegpu::LoadMatrixOp { mem_desc: l.mem_desc, offsets: dynamic, const_offsets: statics, subgroup_block_io: false, layout: new_layout.clone(), res: c.rw.ssa().cfg().interners().legacy_ty(&nt), ..Default::default() }, op));
    }
    c.st.set(c.rw.ssa().op(op).result(0), ps);
    true
}

fn store_matrix(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(s) = c.rw.ssa().op(op).get::<xegpu::StoreMatrixOp>() else { return false };
    let Some(layout) = wg(s.layout.as_ref()) else { return false };
    let Some(shape) = fixed_vector_dims(&ty(c, s.data)) else { return false };
    let orig = mixed(&ints(&s.const_offsets), &s.offsets);
    let Some(offs) = offsets_list(c, op, &layout, &orig, &shape) else { return false };
    let new_layout = drop_sg(Some(&layout));
    for (v, off) in c.st.pieces(s.data).into_iter().zip(offs) {
        let (dynamic, statics) = split_mixed(&off);
        c.rw.create(&xegpu::StoreMatrixOp { data: v, mem_desc: s.mem_desc, offsets: dynamic, const_offsets: statics, subgroup_block_io: false, layout: new_layout.clone(), ..Default::default() }, op);
    }
    true
}

fn step(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(s) = c.rw.ssa().op(op).get::<vector::StepOp>() else { return false };
    let Some(shape) = fixed_vector_dims(c.rw.ssa().cfg().interners().legacy_type(s.result)) else { return false };
    let Some((l, _, nt, _)) = result_split(c, op) else { return false };
    let id = c.rw.create_value(&gpu::SubgroupIdOp { result: Ty::INDEX, ..Default::default() }, op);
    let Some(offs) = coords::coords(c.rw, &l, id, &shape, op) else { return false };
    let steps = c.rw.create_value(&vector::StepOp { result: c.rw.ssa().cfg().interners().legacy_ty(&nt), ..Default::default() }, op);
    let mut ps = Vec::new();
    for o in offs {
        let b = c.rw.create_value(&vector::BroadcastOp { source: o[0], vector: c.rw.ssa().cfg().interners().legacy_ty(&nt), ..Default::default() }, op);
        let h = c.rw.ssa().cfg().interners().legacy_ty(&nt);
        ps.push(c.rw.create_value(&arith::AddI { lhs: steps, rhs: b, result: h, ..Default::default() }, op));
    }
    c.st.set(c.rw.ssa().op(op).result(0), ps);
    true
}

fn mask(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let r = c.rw.ssa().op(op);
    let res = r.result(0);
    let Some(shape) = fixed_vector_dims(&ty(c, res)) else { return false };
    let Some((l, sub, nt, _)) = result_split(c, op) else { return false };
    let sizes: Vec<ValueId> = match (r.get::<vector::ConstantMaskOp>(), r.get::<vector::CreateMaskOp>()) {
        (Some(cm), _) => ints(&cm.mask_dim_sizes).into_iter().map(|k| c.rw.index_const(k, At::Before(op))).collect(),
        (_, Some(cm)) => cm.mask_dim_sizes.clone(),
        _ => return false,
    };
    let id = c.rw.create_value(&gpu::SubgroupIdOp { result: Ty::INDEX, ..Default::default() }, op);
    let Some(offs) = coords::coords(c.rw, &l, id, &shape, op) else { return false };
    let mut ps = Vec::new();
    for o in offs {
        let mut dims = Vec::new();
        for (i, &w) in sizes.iter().enumerate() {
            let dim = c.rw.index_const(sub[i], At::Before(op));
            let adj = coords::bin(c.rw, Bin::Sub, w, o[i], op);
            let zero = c.rw.index_const(0, At::Before(op));
            let nn = c.rw.create_value(&arith::MaxSI { lhs: adj, rhs: zero, result: Ty::INDEX, ..Default::default() }, op);
            dims.push(c.rw.create_value(&arith::MinSI { lhs: nn, rhs: dim, result: Ty::INDEX, ..Default::default() }, op));
        }
        ps.push(c.rw.create_value(&vector::CreateMaskOp { mask_dim_sizes: dims, result: c.rw.ssa().cfg().interners().legacy_ty(&nt), ..Default::default() }, op));
    }
    c.st.set(res, ps);
    true
}

/// 按 `kind` 合并（MLIR `makeArithReduction`，用 `createOrFold`）：`acc` 是会被折掉的单位元常量时直接得 `a`
fn combine(c: &mut Cx<'_, '_, '_>, kind: &str, a: ValueId, acc: ValueId, op: OpId) -> Option<ValueId> {
    let k = c.rw.ssa().value(acc).defining::<arith::Constant>().and_then(|k| Const::try_from(&k.value).ok());
    if let Some(k) = k.filter(|k| !k.values.is_empty() && k.values.iter().all(|v| *v == k.values[0])) {
        let v = k.values[0];
        let f = v.float().map(|f| f.to_f64());
        let i = v.int();
        let ident = match kind {
            // arith 各 op 的折叠：`addf x, -0.0`、`mulf x, 1.0`、`maximumf x, -inf`、`minimumf x, +inf` 等
            "add" => f.is_some_and(|x| x == 0.0 && x.is_sign_negative()) || i.is_some_and(|x| x.is_zero()),
            "mul" => f == Some(1.0) || i.is_some_and(|x| x.is_one()),
            "maximumf" | "maxnumf" => f == Some(f64::NEG_INFINITY),
            "minimumf" | "minnumf" => f == Some(f64::INFINITY),
            "or" | "xor" => i.is_some_and(|x| x.is_zero()),
            "and" => i.is_some_and(|x| x.is_all_ones()),
            _ => false,
        };
        if ident {
            return Some(a);
        }
    }
    vector_combine(c.rw, kind, a, acc, None, None, op)
}

/// 归约的中性元（MLIR `createReductionNeutralValue`）
fn neutral(c: &mut Cx<'_, '_, '_>, ty: Ty, kind: &str, op: OpId) -> Option<ValueId> {
    let elem = ty.element_type().owned();
    let elem = if fixed_vector_dims(ty).is_some() { elem } else { ty.clone() };
    let lit = match kind {
        "add" | "xor" | "or" | "maxui" => "0",
        "mul" | "and" => "1",
        "minnumf" | "minimumf" => "inf",
        "maxnumf" | "maximumf" => "-inf",
        _ => return None,
    };
    let s = Scalar::parse(lit, &elem)?;
    let value = if fixed_vector_dims(ty).is_some() { Attribute::from(Const::splat(s, ty.clone())) } else { Attribute::from(Const { ty: ty.clone(), values: vec![s], elements: false }) };
    Some(c.rw.create_value(&arith::Constant { value, result: c.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() }, op))
}

fn multi_reduction(c: &mut Cx<'_, '_, '_>, op: OpId) -> bool {
    let Some(m) = c.rw.ssa().op(op).get::<vector::MultiDimReductionOp>() else { return false };
    let res = c.rw.ssa().op(op).result(0);
    let Some(layout) = c.info.wg(res).cloned() else { return false };
    let Layout::Slice(parent, _) = &layout else { return false };
    let (sg_layout, sg_data) = (parent.sg_layout(), parent.sg_data());
    let Some(src_shape) = fixed_vector_dims(&ty(c, m.source)) else { return false };
    let Some(kind) = m.kind.case_of("vector.kind").map(String::from) else { return false };
    let red = ints(&m.reduction_dims);
    let srcs = c.st.pieces(m.source);
    let Some(sg_src) = fixed_vector_dims(&ty(c, srcs[0])) else { return false };
    let elem = c.rw.ssa().cfg().interners().legacy_type(m.dest).element_type().owned();
    let scalar = fixed_vector_dims(c.rw.ssa().cfg().interners().legacy_type(m.dest)).is_none();
    let dst = match fixed_vector_dims(c.rw.ssa().cfg().interners().legacy_type(m.dest)) {
        Some(d) => Type::vector(&layout.sg_shape_and_count(&d).0, &[], elem.clone()),
        None => c.rw.ssa().cfg().interners().legacy_type(m.dest).clone(),
    };
    let elem = if scalar { c.rw.ssa().cfg().interners().legacy_type(m.dest).clone() } else { elem };
    let mut locals = Vec::new();
    for &s in &srcs {
        let Some(n) = neutral(c, &dst, &kind, op) else { return false };
        locals.push(c.rw.create_value(&vector::MultiDimReductionOp { source: s, acc: n, dest: c.rw.ssa().cfg().interners().legacy_ty(&dst), ..m.clone() }, op));
    }
    let cross: Vec<i64> = red.iter().copied().filter(|&d| sg_layout[d as usize] > 1 && sg_data[d as usize] < src_shape[d as usize]).collect();
    let accs = c.st.pieces(m.acc);
    if cross.is_empty() {
        let mut ps = Vec::new();
        for l in locals {
            let Some(v) = combine(c, &kind, l, accs[0], op) else { return false };
            ps.push(v);
        }
        c.st.set(res, ps);
        return true;
    }
    let mut store_shape = sg_src.clone();
    for &d in &red {
        store_shape[d as usize] = 1;
    }
    let st_ty = Type::vector(&store_shape, &[], elem.clone());
    let data: Vec<ValueId> = locals
        .iter()
        .map(|&l| {
            if scalar {
                c.rw.create_value(&vector::BroadcastOp { source: l, vector: c.rw.ssa().cfg().interners().legacy_ty(&st_ty), ..Default::default() }, op)
            } else {
                c.rw.create_value(&vector::ShapeCastOp { source: l, result: c.rw.ssa().cfg().interners().legacy_ty(&st_ty), ..Default::default() }, op)
            }
        })
        .collect();
    let mut slm_shape = src_shape.clone();
    let mut slm_data = sg_data.clone();
    for &d in &red {
        slm_shape[d as usize] = sg_layout[d as usize];
        slm_data[d as usize] = 1;
    }
    let plain = |data: &[i64]| Layout::Plain(LayoutAttr { sg_layout: Some(sg_layout.clone()), sg_data: Some(data.to_vec()), ..LayoutAttr::default() });
    let Some(md) = slm(c, &slm_shape, &elem, op) else { return false };
    let id = c.rw.create_value(&gpu::SubgroupIdOp { result: Ty::INDEX, ..Default::default() }, op);
    let Some(stores) = coords::coords(c.rw, &plain(&slm_data), id, &slm_shape, op) else { return false };
    for (v, cs) in data.into_iter().zip(stores) {
        let (dynamic, statics) = dyn_offsets(&cs);
        c.rw.create(&xegpu::StoreMatrixOp { data: v, mem_desc: md, offsets: dynamic, const_offsets: statics, ..Default::default() }, op);
    }
    c.rw.create(&gpu::BarrierOp::default(), op);
    let mut load_shape = sg_src;
    for &d in &red {
        load_shape[d as usize] = slm_shape[d as usize];
        slm_data[d as usize] = slm_shape[d as usize];
    }
    let Some(loads) = coords::coords(c.rw, &plain(&slm_data), id, &slm_shape, op) else { return false };
    let lt = Type::vector(&load_shape, &[], elem);
    let loaded: Vec<ValueId> = loads
        .into_iter()
        .map(|cs| {
            let (dynamic, statics) = dyn_offsets(&cs);
            c.rw.create_value(&xegpu::LoadMatrixOp { mem_desc: md, offsets: dynamic, const_offsets: statics, res: c.rw.ssa().cfg().interners().legacy_ty(&lt), ..Default::default() }, op)
        })
        .collect();
    let Some(n) = neutral(c, &dst, &kind, op) else { return false };
    let mut ps = Vec::new();
    for (i, x) in loaded.into_iter().enumerate() {
        let f = c.rw.create_value(&vector::MultiDimReductionOp { source: x, acc: n, dest: c.rw.ssa().cfg().interners().legacy_ty(&dst), ..m.clone() }, op);
        let Some(v) = combine(c, &kind, f, accs[i.min(accs.len() - 1)], op) else { return false };
        ps.push(v);
    }
    c.st.set(res, ps);
    true
}

