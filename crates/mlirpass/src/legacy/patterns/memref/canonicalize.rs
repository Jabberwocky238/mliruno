use crate::patterns::slice::ofr_constify;
use crate::patterns::slice::ofr_dropped;
use crate::patterns::slice::ofr_statics;
use crate::patterns::slice::ofr_subview_type;
use crate::patterns::slice::ofr_fold_list;
use crate::patterns::slice::ofr_in_bounds;
use alloc::vec::Vec;

use mlirformat::{arith, memref, Attribute, Dim, ShapedKind, StridedLayout, Type};

use mlirformat::interfaces::types::Ofr;
use crate::{Body, Def, Fold, Folded, MemrefLayout, OpId, ValueId};

impl<'a> Body<'a> {
    pub fn dims_of(&self, v: ValueId) -> Option<Vec<i64>> {
        self[v].ty.dims()
    }

    pub fn mixed_osz(&self, op: OpId) -> [Vec<Ofr>; 3] {
        self.slice_lists(op)
    }

    pub fn subview_dropped_dims(&self, op: OpId) -> Vec<bool> {
        let Some(res) = self.dims_of(self[op].results[0]) else { return Vec::new() };
        let orig: Vec<i64> = self.mixed_osz(op)[1].iter().map(|s| self.ofr_int(*s).unwrap_or(Dim::DYNAMIC)).collect();
        let mut dropped = alloc::vec![false; orig.len()];
        let mut j = 0;
        for (i, o) in orig.iter().enumerate() {
            if j < res.len() && *o == res[j] {
                j += 1;
                continue;
            }
            dropped[i] = true;
        }
        dropped
    }
}

fn fold_transpose<'a>(b: &mut Body<'a>, op: OpId) -> Fold<'a> {
    let (src, res) = (b[op].operands()[0], b[op].results[0]);
    let Some(perm) = b.affine_map(op, "permutation") else { return Fold::Failed };
    if perm.is_identity() && b[src].ty == b[res].ty {
        return Folded::Value(src).into();
    }
    let Some(inner) = b.def_of::<memref::TransposeOp>(src) else { return Fold::Failed };
    let Some(other) = b.affine_map(inner, "permutation") else { return Fold::Failed };
    let composed = perm.compose(&other);
    let input = b[inner].operands()[0];
    b.set_operand(op, 0, input);
    b[op].set("permutation", Attribute::from(&composed));
    Fold::InPlace
}

fn in_place<'a>(changed: bool) -> Fold<'a> {
    if changed { Fold::InPlace } else { Fold::Failed }
}

fn fold_dim<'a>(b: &mut Body<'a>, op: OpId) -> Fold<'a> {
    let Some(index) = b.ofr_int(Ofr::V(b[op].operands()[1])) else { return Fold::Failed };
    let src = b[op].operands()[0];
    let Some(dims) = b.dims_of(src).filter(|_| b.is_ranked_memref(src)) else { return Fold::Failed };
    if index < 0 || index as usize >= dims.len() {
        return Fold::Failed;
    }
    let i = index as usize;
    if dims[i] != Dim::DYNAMIC {
        return Folded::Attr(Attribute::index(dims[i])).into();
    }
    let dyn_index = dims[..i].iter().filter(|d| **d == Dim::DYNAMIC).count();
    if let Def::Result(d, _) = b[src].def {
        if b[d].is::<memref::AllocOp>() || b[d].is::<memref::AllocaOp>() { return Folded::Value(b[d].operands()[dyn_index]).into() } else if b[d].is::<memref::ViewOp>() { return Folded::Value(b[d].operands()[2 + dyn_index]).into() } else if b[d].is::<memref::SubViewOp>() {
                let dropped = b.subview_dropped_dims(d);
                let mut ri = 0;
                let mut si = 0;
                for (k, dr) in dropped.iter().enumerate() {
                    if *dr {
                        continue;
                    }
                    if ri == i {
                        si = k;
                        break;
                    }
                    ri += 1;
                }
                if let Ofr::V(v) = b.mixed_osz(d)[1][si] {
                    return Folded::Value(v).into();
                }
                return Fold::Failed;
            } else {}
    }
    in_place(b.fold_memref_cast(op, None))
}

fn fold_reinterpret_cast<'a>(b: &mut Body<'a>, op: OpId) -> Fold<'a> {
    let src = b[op].operands()[0];
    let prev = if let Some(p) = b.def_of::<memref::ReinterpretCastOp>(src) {
        Some(b[p].operands()[0])
    } else if let Some(p) = b.def_of::<memref::CastOp>(src) {
        Some(b[p].operands()[0])
    } else if let Some(p) = b.def_of::<memref::SubViewOp>(src) {
        b.mixed_osz(p)[0].iter().all(|o| b.ofr_int(*o) == Some(0)).then(|| b[p].operands()[0])
    } else {
        None
    };
    if let Some(p) = prev {
        b.set_operand(op, 0, p);
        return Fold::InPlace;
    }
    let res = b[op].results[0];
    let static_shape = b.dims_of(res).is_some_and(|d| !d.contains(&Dim::DYNAMIC));
    if static_shape && b[src].ty == b[res].ty && b.dense_i64(op, "static_offsets").first() == Some(&0) {
        return Folded::Value(src).into();
    }
    Fold::Failed
}

fn fold_subview<'a>(b: &mut Body<'a>, op: OpId) -> Fold<'a> {
    let (src, res) = (b[op].operands()[0], b[op].results[0]);
    let static_layout = |t: &Type<'_>| match t {
        Type::Shaped(s) => s.strides_and_offset().is_some_and(|(st, o)| !st.contains(&Dim::DYNAMIC) && o != Dim::DYNAMIC) || !s.extras.iter().any(|a| matches!(a, Attribute::Builtin { name, .. } if name == "strided")),
        _ => false,
    };
    let static_shape = b.dims_of(res).is_some_and(|d| !d.contains(&Dim::DYNAMIC));
    if b[src].ty == b[res].ty && static_shape && static_layout(&b[res].ty) {
        return Folded::Value(src).into();
    }
    if let Some(p) = b.def_of::<memref::SubViewOp>(src) {
        let [offs, sizes, strides] = b.mixed_osz(op);
        let psizes = &b.mixed_osz(p)[1];
        let zero = offs.iter().all(|o| b.ofr_int(*o) == Some(0));
        let one = strides.iter().all(|o| b.ofr_int(*o) == Some(1));
        if zero && one && sizes == *psizes && b[src].ty == b[res].ty {
            return Folded::Value(src).into();
        }
    }
    Fold::Failed
}

fn fold_extract_strided_metadata<'a>(b: &mut Body<'a>, op: OpId) -> Fold<'a> {
    let src = b[op].operands()[0];
    let Type::Shaped(s) = b[src].ty.clone() else { return Fold::Failed };
    let Some((strides, offset)) = s.strides_and_offset() else { return Fold::Failed };
    let dims = b.dims_of(src).unwrap_or_default();
    let rank = dims.len();
    let results = b[op].results.clone();
    let mut known: Vec<(ValueId, i64)> = Vec::new();
    let mut constify = |v: ValueId, st: i64| {
        if st != Dim::DYNAMIC {
            known.push((v, st));
        } else if let Some(c) = b.ofr_int(Ofr::V(v)) {
            known.push((v, c));
        }
    };
    constify(results[1], offset);
    for i in 0..rank {
        constify(results[2 + i], dims[i]);
    }
    for i in 0..rank {
        constify(results[2 + rank + i], strides[i]);
    }
    let mut changed = false;
    for (v, c) in known {
        if b[v].uses.is_empty() {
            continue;
        }
        let k = b.emit(arith::Constant { value: Attribute::index(c), result: Type::Index, ..Default::default() });
        b.insert_before(k, op);
        let kv = b[k].results[0];
        for u in b[v].uses.clone().into_iter().rev() {
            b.set_operand(u.op, u.index as usize, kv);
            changed = true;
        }
    }
    if let Some(c) = b.def_of::<memref::CastOp>(src)
        && b.is_ranked_memref(b[c].operands()[0])
    {
        let s = b[c].operands()[0];
        b.set_operand(op, 0, s);
        changed = true;
    }
    in_place(changed)
}

pub struct MemrefCanon;

#[crate::patterns]
impl MemrefCanon {
    #[rewrite(memref::AllocaScopeOp)]
    fn alloca_scope_inliner<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::AllocaScopeOp<'a>) -> bool {
        let b = &*rw.body;
        let children = |o: OpId| -> Vec<OpId> { b[o].regions().iter().flat_map(|r| &b[*r].blocks).flat_map(|k| b.ops(*k)).collect() };
        let mut work: Vec<OpId> = children(op);
        let mut potential = false;
        while let Some(o) = work.pop() {
            let itself = !b.has(o, mlirformat::Trait::HasRecursiveMemoryEffects) && (!b.has(o, mlirformat::Trait::MemoryEffectOpInterface) || b[o].is::<memref::AllocaOp>());
            if itself {
                potential = true;
                break;
            }
            if !b.has(o, mlirformat::Trait::AutomaticAllocationScope) {
                work.extend(children(o));
            }
        }
        if potential {
            let Some(parent) = b.parent_op(op) else { return false };
            let block = b[op].parent.expect("placed");
            let ops = &b.block_ops(block);
            let last = ops.len() >= 2 && ops[ops.len() - 2] == op;
            if !b.has(parent, mlirformat::Trait::AutomaticAllocationScope) || !last {
                return false;
            }
        }
        let block = b[b[op].regions()[0]].blocks[0];
        let term = b.last_op(block).expect("terminator");
        let results = b[term].operands();
        let parent = b[op].parent.expect("placed");
        rw.inline_block_before(block, parent, Some(op), &[]);
        rw.replace_op(op, &results);
        rw.erase_op(term);
        true
    }

    #[rewrite(memref::AllocaScopeOp)]
    fn alloca_scope_hoister<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::AllocaScopeOp<'a>) -> bool {
        let b = &*rw.body;
        let auto = |o: OpId| b.has(o, mlirformat::Trait::AutomaticAllocationScope);
        let last = |o: OpId| {
            let Some(block) = b[o].parent else { return false };
            let ops = b.block_ops(block);
            let one = b[block].parent.is_some_and(|r| b[r].blocks.len() == 1);
            one && ops.len() >= 2 && ops[ops.len() - 2] == o && ops.last().is_some_and(|t| b.might_have(*t, mlirformat::Trait::IsTerminator))
        };
        let mut up = op;
        let has_scope = loop {
            match b.parent_op(up) {
                Some(p) if auto(p) => break true,
                Some(p) => up = p,
                None => break false,
            }
        };
        let Some(mut outer) = b.parent_op(op) else { return false };
        if !has_scope || auto(outer) || !last(op) || !last(outer) {
            return false;
        }
        loop {
            let Some(p) = b.parent_op(outer) else { return false };
            if auto(p) {
                break;
            }
            outer = p;
            if !last(outer) {
                return false;
            }
        }
        let inside = |v: ValueId| {
            let mut r = b.value_block(v).and_then(|k| b[k].parent);
            while let Some(region) = r {
                if b[region].parent == outer {
                    return true;
                }
                r = b[b[region].parent].parent.and_then(|k| b[k].parent);
            }
            false
        };
        let hoist: Vec<OpId> = b.ops_in(op).into_iter().filter(|a| b[*a].is::<memref::AllocaOp>() && !b[*a].operands().iter().any(|v| inside(*v))).collect();
        if hoist.is_empty() {
            return false;
        }
        rw.set_before(outer);
        for a in hoist {
            let mut map = crate::Mapping::default();
            let c = rw.clone(a, &mut map);
            let rs = rw.body[c].results.clone();
            rw.replace_op(a, &rs);
        }
        true
    }

    #[rewrite(memref::ViewOp)]
    fn view_op_shape_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ViewOp<'a>) -> bool {
        let b = &*rw.body;
        let rt = b[b[op].results[0]].ty.clone();
        let Type::Shaped(s) = &rt else { return false };
        let sizes = &b[op].operands()[2..];
        let mut next = sizes.iter();
        let mut dynamic = Vec::new();
        let Some(shape) = s.shape.as_ref().map(|dims| dims.iter().map(|d| match d {
            Dim::Dynamic => {
                let v = *next.next().expect("a size per dynamic dim");
                match b.ofr_int(Ofr::V(v)).filter(|c| *c >= 0) {
                    Some(c) => Dim::Static(c),
                    None => {
                        dynamic.push(v);
                        Dim::Dynamic
                    }
                }
            }
            d => d.clone(),
        }).collect::<Vec<_>>()) else { return false };
        if dynamic.len() == sizes.len() {
            return false;
        }
        let ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { shape: Some(shape), ..*s.clone() }));
        let mut ops = b[op].operands()[..2].to_vec();
        ops.extend(dynamic);
        rw.set_before(op);
        let new = { let o_: &[ValueId] = &ops; rw.emit(memref::ViewOp { source: o_[0], byte_shift: o_[1], sizes: o_[2..].to_vec(), source_ty: rw.body[o_[0]].ty.clone(), byte_shift_ty: Type::Index, sizes_ty: Type::Index, result: ty, ..Default::default() }) };
        let new = rw.body[new].results[0];
        rw.replace_by(op, memref::CastOp { source: new, source_ty: rw.body[new].ty.clone(), dest: rt, ..Default::default() });
        true
    }

    #[rewrite(memref::ViewOp)]
    fn view_op_memref_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ViewOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(c) = b.def_of::<memref::CastOp>(b[op].operands()[0]) else { return false };
        let mut ops = b[op].operands();
        ops[0] = b[c].operands()[0];
        let rt = b[b[op].results[0]].ty.clone();
        { let o_: &[ValueId] = &ops; rw.replace_by(op, memref::ViewOp { source: o_[0], byte_shift: o_[1], sizes: o_[2..].to_vec(), source_ty: rw.body[o_[0]].ty.clone(), byte_shift_ty: Type::Index, sizes_ty: Type::Index, result: rt, ..Default::default() }) };
        true
    }

    #[rewrite(memref::SubViewOp)]
    fn sub_view_constant_arguments<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::SubViewOp<'a>) -> bool {
        let b = &*rw.body;
        let [mut o, mut s, mut t] = b.slice_lists(op);
        let sizes = s.clone();
        let changed = [ofr_fold_list(b, &mut o, true, false), ofr_fold_list(b, &mut s, true, false), ofr_fold_list(b, &mut t, false, false)];
        if !changed.contains(&true) {
            return false;
        }
        let src = b[op].operands()[0];
        let (Type::Shaped(st), rt) = (b[src].ty.clone(), b[b[op].results[0]].ty.clone()) else { return false };
        let dims = |t: &Type<'_>| t.shape().map(|d| d.iter().map(|d| if let Dim::Static(n) = d { *n } else { Dim::DYNAMIC }).collect::<Vec<_>>()).unwrap_or_default();
        if !ofr_in_bounds(&dims(&b[src].ty), &o, &s, &t) {
            return false;
        }
        let Some(ty) = ofr_subview_type(&st, &o, &s, &t, &ofr_dropped(&sizes, &dims(&rt))) else { return false };
        let lists = [o, s, t];
        rw.set_before(op);
        let new = rw.emit(crate::patterns::slice::subview(&rw.body, src, &lists, ty));
        let new = rw.body[new].results[0];
        rw.replace_by(op, memref::CastOp { source: new, source_ty: rw.body[new].ty.clone(), dest: rt, ..Default::default() });
        true
    }

    #[rewrite(memref::SubViewOp)]
    fn trivial_sub_view_op_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::SubViewOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let (st, rt) = (b[src].ty.clone(), b[b[op].results[0]].ty.clone());
        let (Some(shape), Some(rshape)) = (st.shape(), rt.shape()) else { return false };
        let [o, s, t] = b.slice_lists(op);
        let trivial = shape.len() == rshape.len()
            && o.iter().all(|x| matches!(x, Ofr::C(0)))
            && t.iter().all(|x| matches!(x, Ofr::C(1)))
            && s.iter().zip(shape).all(|(x, d)| matches!((x, d), (Ofr::C(n), Dim::Static(m)) if n == m));
        if !trivial {
            return false;
        }
        if st == rt {
            rw.replace_op(op, &[src]);
        } else {
            rw.replace_by(op, memref::CastOp { source: src, source_ty: rw.body[src].ty.clone(), dest: rt, ..Default::default() });
        }
        true
    }

    #[rewrite(memref::SubViewOp)]
    fn sub_view_op_mem_ref_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, sv: memref::SubViewOp<'a>) -> bool {
        let b = &*rw.body;
        if b[op].operands().iter().any(|v| b.const_index(*v).is_some()) {
            return false;
        }
        let Some(cast) = b.def_of::<memref::CastOp>(b[op].operands()[0]) else { return false };
        let (from, cur) = (b[cast].operands()[0], b[op].operands()[0]);
        if !crate::memref_cast_foldable(&b[from].ty, &b[cur].ty) {
            return false;
        }
        let Type::Shaped(st) = b[from].ty.clone() else { return false };
        let rt = b[b[op].results[0]].ty.clone();
        let [o, s, t] = b.slice_lists(op);
        let dims = rt.shape().map(|d| d.iter().map(|d| if let Dim::Static(n) = d { *n } else { Dim::DYNAMIC }).collect::<Vec<_>>()).unwrap_or_default();
        let Some(ty) = ofr_subview_type(&st, &o, &s, &t, &ofr_dropped(&s, &dims)) else { return false };
        let source_ty = b[from].ty.clone();
        rw.set_before(op);
        let new = rw.put(memref::SubViewOp { source: from, source_ty, result: ty, ..sv });
        rw.replace_by(op, memref::CastOp { source: new, source_ty: rw.body[new].ty.clone(), dest: rt, ..Default::default() });
        true
    }

    #[rewrite(memref::AllocOp)]
    fn simplify_alloc_const<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, a: memref::AllocOp<'a>) -> bool { simplify_alloc_const(rw, op, a) }

    #[rewrite(memref::AllocOp)]
    fn simplify_dead_alloc<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::AllocOp<'a>) -> bool { simplify_dead_alloc(rw, op) }

    #[rewrite(memref::AllocaOp)]
    fn simplify_alloca_const<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, a: memref::AllocaOp<'a>) -> bool { simplify_alloc_const(rw, op, a) }

    #[rewrite(memref::AllocaOp)]
    fn simplify_dead_alloca<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::AllocaOp<'a>) -> bool { simplify_dead_alloc(rw, op) }

    #[rewrite(memref::ReallocOp)]
    fn simplify_dead_realloc<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ReallocOp<'a>) -> bool { simplify_dead_alloc(rw, op) }

    #[rewrite(memref::CopyOp)]
    fn fold_empty_copy<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::CopyOp<'a>) -> bool {
        let b = &*rw.body;
        let empty = |v: &ValueId| b[*v].ty.shape().is_some_and(|d| d.contains(&Dim::Static(0)));
        if !b[op].operands().iter().any(empty) {
            return false;
        }
        rw.erase_op(op);
        true
    }

    #[rewrite(memref::CopyOp)]
    fn fold_self_copy<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::CopyOp<'a>) -> bool {
        if rw.body[op].operands()[0] != rw.body[op].operands()[1] {
            return false;
        }
        rw.erase_op(op);
        true
    }

    #[rewrite(memref::DimOp)]
    fn dim_of_mem_ref_reshape<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::DimOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(reshape) = b.def_of::<memref::ReshapeOp>(b[op].operands()[0]) else { return false };
        let idx = b[op].operands()[1];
        let rblock = b[reshape].parent;
        let idx_block = match b[idx].def {
            Def::Result(d, _) => b[d].parent,
            Def::Arg(blk, _) => Some(blk),
        };
        if idx_block == rblock {
            if let Some(d) = b.def_op(idx) && b.is_before(reshape, d) {
                return false;
            }
        } else if b[op].parent != rblock {
            let (Some(ib), Some(rb)) = (idx_block, rblock) else { return false };
            let (Some(ir), Some(mut r)) = (b[ib].parent, b[rb].parent) else { return false };
            let mut ancestor = false;
            while let Some(up) = b[b[r].parent].parent.and_then(|blk| b[blk].parent) {
                if up == ir {
                    ancestor = true;
                    break;
                }
                r = up;
            }
            if !ancestor {
                return false;
            }
        }
        let shape = b[reshape].operands()[1];
        let elem = b[shape].ty.element_type().clone();
        let ty = b[b[op].results[0]].ty.clone();
        rw.set_after(reshape);
        let load = rw.emit(memref::LoadOp { memref: shape, indices: alloc::vec![idx], memref_ty: rw.body[shape].ty.clone(), indices_ty: Type::Index, result: elem.clone(), ..Default::default() });
        let mut v = rw.body[load].results[0];
        if elem != ty {
            let c = rw.emit(arith::IndexCast { input: v, in_ty: rw.body[v].ty.clone(), out: ty, ..Default::default() });
            v = rw.body[c].results[0];
        }
        rw.replace_op(op, &[v]);
        true
    }

    #[rewrite(memref::CollapseShapeOp)]
    fn collapse_shape_op_mem_ref_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: memref::CollapseShapeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cast) = b.def_of::<memref::CastOp>(b[op].operands()[0]) else { return false };
        let (from, cur) = (b[cast].operands()[0], b[op].operands()[0]);
        if !crate::memref_cast_foldable(&b[from].ty, &b[cur].ty) {
            return false;
        }
        let Type::Shaped(st) = &b[from].ty else { return false };
        if !st.identity_layout() {
            return false;
        }
        let r = b.reassociation(op);
        let dims: Vec<Dim> = st.shape.clone().unwrap_or_default();
        let mut at = 0;
        let mut shape = Vec::new();
        for g in &r {
            let band = &dims[at..at + g.len()];
            shape.push(if band.iter().any(|d| !matches!(d, Dim::Static(_))) { Dim::Dynamic } else { Dim::Static(band.iter().map(|d| if let Dim::Static(n) = d { *n } else { 1 }).product()) });
            at += g.len();
        }
        let ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { shape: Some(shape), ..*st.clone() }));
        let rt = b[b[op].results[0]].ty.clone();
        if ty == rt {
            rw.modify(op, |b| b.set_operand(op, 0, from));
        } else {
            let src_ty = b[from].ty.clone();
            rw.set_before(op);
            let new = rw.put(memref::CollapseShapeOp { src: from, src_ty, result: ty, ..c });
            rw.replace_by(op, memref::CastOp { source: new, source_ty: rw.body[new].ty.clone(), dest: rt, ..Default::default() });
        }
        true
    }

    #[rewrite(memref::ExpandShapeOp)]
    fn expand_shape_op_mem_ref_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExpandShapeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cast) = b.def_of::<memref::CastOp>(b[op].operands()[0]) else { return false };
        let (from, cur) = (b[cast].operands()[0], b[op].operands()[0]);
        if !crate::memref_cast_foldable(&b[from].ty, &b[cur].ty) {
            return false;
        }
        let Type::Shaped(st) = &b[from].ty else { return false };
        if !st.identity_layout() {
            return false;
        }
        let mut shape = b.mixed_output_shape(op);
        for o in shape.iter_mut() {
            if let Some(c) = b.ofr_int(*o) {
                *o = Ofr::C(c);
            }
        }
        let r = b.reassociation(op);
        let src_dims = st.shape.clone().unwrap_or_default();
        let mut at = 0;
        for (g, d) in r.iter().zip(&src_dims) {
            let dynamic = shape[at..at + g.len()].iter().any(|o| matches!(o, Ofr::V(_)));
            if dynamic != matches!(d, Dim::Dynamic) {
                return false;
            }
            at += g.len();
        }
        let dims = shape.iter().map(|o| if let Ofr::C(n) = o { Dim::Static(*n) } else { Dim::Dynamic }).collect();
        let ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { shape: Some(dims), ..*st.clone() }));
        let rt = b[b[op].results[0]].ty.clone();
        if ty == rt {
            rw.modify(op, |b| b.set_operand(op, 0, from));
        } else {
            let new = crate::Shapes::Memref.expand(rw.body, from, &r, &shape, ty);
            rw.set_before(op);
            let new = rw.emit_box(new);
            let new = rw.body[new].results[0];
            rw.replace_by(op, memref::CastOp { source: new, source_ty: rw.body[new].ty.clone(), dest: rt, ..Default::default() });
        }
        true
    }

    #[rewrite(memref::ReinterpretCastOp)]
    fn reinterpret_cast_op_extract_strided_metadata_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ReinterpretCastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(meta) = b.def_of::<memref::ExtractStridedMetadataOp>(b[op].operands()[0]) else { return false };
        let src = b[meta].operands()[0];
        let rank = b[meta].results.len().saturating_sub(2) / 2;
        let Some((sizes, strides, offset)) = ofr_statics(&b[src].ty) else { return false };
        let r = &b[meta].results;
        let mut mo = alloc::vec![Ofr::V(r[1])];
        let mut ms: Vec<Ofr> = r[2..2 + rank].iter().map(|v| Ofr::V(*v)).collect();
        let mut mt: Vec<Ofr> = r[2 + rank..].iter().map(|v| Ofr::V(*v)).collect();
        ofr_constify(b, &mut mo, &[offset]);
        ofr_constify(b, &mut ms, &sizes);
        ofr_constify(b, &mut mt, &strides);
        let Some([o, s, t]) = reinterpret_lists(b, op) else { return false };
        if (mt, ms, mo) != (t, s, o) {
            rw.modify(op, |b| b.set_operand(op, 0, src));
            return true;
        }
        let rt = b[b[op].results[0]].ty.clone();
        if b[src].ty == rt {
            rw.replace_op(op, &[src]);
        } else {
            rw.replace_by(op, memref::CastOp { source: src, source_ty: rw.body[src].ty.clone(), dest: rt, ..Default::default() });
        }
        true
    }

    #[rewrite(memref::ReinterpretCastOp)]
    fn reinterpret_cast_op_constant_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ReinterpretCastOp<'a>) -> bool {
        let b = &*rw.body;
        let before = b.slice_lists(op).iter().flatten().filter(|o| matches!(o, Ofr::C(_))).count();
        let Some(lists) = reinterpret_lists(b, op) else { return false };
        if lists.iter().flatten().filter(|o| matches!(o, Ofr::C(_))).count() == before {
            return false;
        }
        let src = b[op].operands()[0];
        let Type::Shaped(st) = &b[src].ty else { return false };
        let c = |o: &Ofr| if let Ofr::C(c) = o { *c } else { Dim::DYNAMIC };
        let layout = StridedLayout { strides: lists[2].iter().map(c).collect(), offset: c(&lists[0][0]) };
        let mut extras = alloc::vec![layout.into()];
        extras.extend(st.extras.iter().filter(|a| !a.is_layout()).cloned());
        let shape = lists[1].iter().map(|o| if let Ofr::C(n) = o { Dim::Static(*n) } else { Dim::Dynamic }).collect();
        let ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: ShapedKind::MemRef, shape: Some(shape), elem: st.elem.clone(), extras }));
        let rt = b[b[op].results[0]].ty.clone();
        rw.set_before(op);
        let new = rw.emit(crate::patterns::slice::reinterpret_cast(&rw.body, src, &lists, ty));
        let new = rw.body[new].results[0];
        rw.replace_by(op, memref::CastOp { source: new, source_ty: rw.body[new].ty.clone(), dest: rt, ..Default::default() });
        true
    }
}

/// `memref.alloc` and `memref.alloca`: dynamic sizes and the memref type they make
trait Alloc<'a>: mlirformat::Op<'a> + Clone {
    fn sizes(&mut self) -> &mut Vec<ValueId>;
    fn memref(&mut self) -> &mut Type<'a>;
}

macro_rules! alloc_ops {
    ($($op:ident),*) => {$(
        impl<'a> Alloc<'a> for memref::$op<'a> {
            fn sizes(&mut self) -> &mut Vec<ValueId> {
                &mut self.dynamic_sizes
            }

            fn memref(&mut self) -> &mut Type<'a> {
                &mut self.memref
            }
        }
    )*};
}

alloc_ops!(AllocOp, AllocaOp);

/// Folds the constant dynamic sizes of an alloc into its type, casting back to the old type
fn simplify_alloc_const<'a, A: Alloc<'a>>(rw: &mut crate::Rewriter<'_, 'a>, op: OpId, mut a: A) -> bool {
    let b = &*rw.body;
    let sizes = a.sizes().clone();
    let constant = |v: &ValueId| b.ofr_int(Ofr::V(*v)).filter(|c| *c >= 0);
    if !sizes.iter().any(|v| constant(v).is_some()) {
        return false;
    }
    let rt = a.memref().clone();
    let Type::Shaped(s) = &rt else { return false };
    let mut dynamic = Vec::new();
    let mut next = sizes.iter();
    let shape = s.shape.as_ref().map(|dims| dims.iter().map(|d| match d {
        Dim::Dynamic => {
            let v = next.next().expect("a size per dynamic dim");
            match constant(v) {
                Some(c) => Dim::Static(c),
                None => {
                    dynamic.push(*v);
                    Dim::Dynamic
                }
            }
        }
        d => d.clone(),
    }).collect());
    let ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { shape, ..*s.clone() }));
    *a.sizes() = dynamic;
    *a.memref() = ty.clone();
    rw.set_before(op);
    let new = rw.emit(a);
    let new = rw.body[new].results[0];
    let c = rw.emit(memref::CastOp { source: new, source_ty: ty, dest: rt, ..Default::default() });
    let c = rw.body[c].results[0];
    rw.replace_op(op, &[c]);
    true
}

fn simplify_dead_alloc(rw: &mut crate::Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    let v = b[op].results[0];
    let users: Vec<OpId> = b[v].uses.iter().map(|u| u.op).collect();
    let dead = users.iter().zip(&b[v].uses).all(|(u, use_)| if b[*u].is::<memref::StoreOp>() { use_.index != 0 } else if b[*u].is::<memref::DeallocOp>() { true } else { false });
    if !dead {
        return false;
    }
    let mut seen = Vec::new();
    for u in users {
        if !seen.contains(&u) {
            seen.push(u);
            rw.erase_op(u);
        }
    }
    rw.erase_op(op);
    true
}



fn fold_load_of_global<'a>(b: &Body<'a>, op: OpId) -> Fold<'a> {
    match b.constant_global(b[op].operands()[0]) {
        Some(c) if c.is_splat() => Folded::Attr(mlirformat::Const::scalar(c.values[0], c.ty.element_type().clone()).into()).into(),
        _ => Fold::Failed,
    }
}

impl<'a> Body<'a> {
    pub(crate) fn constant_global(&self, memref: ValueId) -> Option<mlirformat::Const<'a>> {
        let get = self.def_of::<memref::GetGlobalOp>(memref)?;
        let Some(Attribute::SymbolRef(path)) = self[get].get("name") else { return None };
        let [name] = &path[..] else { return None };
        let mut table = get;
        let table = loop {
            match self.parent_op(table)? {
                p if self.is_symbol_table(p) => break p,
                p => table = p,
            }
        };
        let global = match self.find_symbol(table, name) {
            Some(g) => &self[g],
            None => self.outside_symbol(table, name)?,
        };
        let global = global.typed::<memref::GlobalOp>().filter(|g| g.constant)?;
        mlirformat::Const::try_from(global.initial_value.as_ref()?).ok().filter(|c| c.elements)
    }
}

fn reinterpret_lists(b: &Body<'_>, op: OpId) -> Option<[Vec<Ofr>; 3]> {
    let [mut o, mut s, mut t] = b.slice_lists(op);
    let (sizes, strides, offset) = ofr_statics(&b[b[op].results[0]].ty)?;
    let (o0, s0) = (o.clone(), s.clone());
    ofr_constify(b, &mut o, &[offset]);
    ofr_constify(b, &mut s, &sizes);
    ofr_constify(b, &mut t, &strides);
    for (now, was) in o.iter_mut().zip(o0).chain(s.iter_mut().zip(s0)) {
        if matches!(now, Ofr::C(c) if *c < 0) {
            *now = was;
        }
    }
    Some([o, s, t])
}



/// The memref ops with a folder
#[derive(Clone, Copy)]
enum MemrefFold {
    AssumeAlignment,
    Load,
    Cast,
    Dealloc,
    Prefetch,
    Store,
    AtomicRmw,
    Copy,
    Dim,
    Rank,
    MemorySpaceCast,
    ReinterpretCast,
    ExpandShape,
    CollapseShape,
    Subview,
    View,
    ExtractStridedMetadata,
    Transpose,
}

crate::patterns::canonicalize::op_folds!(implement_folds, MemrefCanon::fold;
    memref::AssumeAlignmentOp => MemrefFold::AssumeAlignment,
    memref::LoadOp => MemrefFold::Load,
    memref::CastOp => MemrefFold::Cast,
    memref::DeallocOp => MemrefFold::Dealloc,
    memref::PrefetchOp => MemrefFold::Prefetch,
    memref::StoreOp => MemrefFold::Store,
    memref::AtomicRMWOp => MemrefFold::AtomicRmw,
    memref::CopyOp => MemrefFold::Copy,
    memref::DimOp => MemrefFold::Dim,
    memref::RankOp => MemrefFold::Rank,
    memref::MemorySpaceCastOp => MemrefFold::MemorySpaceCast,
    memref::ReinterpretCastOp => MemrefFold::ReinterpretCast,
    memref::ExpandShapeOp => MemrefFold::ExpandShape,
    memref::CollapseShapeOp => MemrefFold::CollapseShape,
    memref::SubViewOp => MemrefFold::Subview,
    memref::ViewOp => MemrefFold::View,
    memref::ExtractStridedMetadataOp => MemrefFold::ExtractStridedMetadata,
    memref::TransposeOp => MemrefFold::Transpose,
);

impl MemrefCanon {
    pub fn materialize<'a>(value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        crate::ArithCanon::materialize(value, ty)
    }

    fn fold<'a>(b: &mut Body<'a>, op: OpId, _: &[Option<Attribute<'a>>], kind: MemrefFold) -> Fold<'a> {
        match kind {
            MemrefFold::AssumeAlignment => {
                let src = b[op].operands()[0];
                match b.def_of::<memref::AssumeAlignmentOp>(src) {
                    Some(p) if b[p].get("alignment") == b[op].get("alignment") => Folded::Value(src).into(),
                    _ => Fold::Failed,
                }
            }
            MemrefFold::Load => match b.fold_memref_cast(op, None) {
                true => Fold::InPlace,
                false => fold_load_of_global(b, op),
            },
            MemrefFold::Cast | MemrefFold::Dealloc | MemrefFold::Prefetch => in_place(b.fold_memref_cast(op, None)),
            MemrefFold::Store => {
                let v = b[op].operands()[0];
                in_place(b.fold_memref_cast(op, Some(v)))
            }
            MemrefFold::AtomicRmw => {
                let v = b[op].operands()[0];
                in_place(b.fold_memref_cast(op, Some(v)))
            }
            MemrefFold::Copy => {
                for i in 0..b[op].operands().len() {
                    let v = b[op].operands()[i];
                    if let Some(c) = b.def_of::<memref::CastOp>(v) {
                        let src = b[c].operands()[0];
                        if crate::memref_cast_foldable(&b[src].ty, &b[v].ty) {
                            b.set_operand(op, i, src);
                            return Fold::InPlace;
                        }
                    }
                }
                Fold::Failed
            }
            MemrefFold::Dim => fold_dim(b, op),
            MemrefFold::Rank => match b[b[op].operands()[0]].ty.shape() {
                Some(s) => Folded::Attr(Attribute::index(s.len() as i64)).into(),
                None => Fold::Failed,
            },
            MemrefFold::MemorySpaceCast => match b.def_of::<memref::MemorySpaceCastOp>(b[op].operands()[0]) {
                Some(p) => {
                    let s = b[p].operands()[0];
                    b.set_operand(op, 0, s);
                    Fold::InPlace
                }
                None => Fold::Failed,
            },
            MemrefFold::ReinterpretCast => fold_reinterpret_cast(b, op),
            MemrefFold::ExpandShape => b.fold_reshape(op, crate::Shapes::Memref, true, None),
            MemrefFold::CollapseShape => b.fold_reshape(op, crate::Shapes::Memref, false, None),
            MemrefFold::Subview => fold_subview(b, op),
            MemrefFold::View => {
                let (src, res) = (b[op].operands()[0], b[op].results[0]);
                let static_shape = b.dims_of(res).is_some_and(|d| !d.contains(&Dim::DYNAMIC));
                if b[src].ty == b[res].ty && static_shape && b.ofr_int(Ofr::V(b[op].operands()[1])) == Some(0) {
                    return Folded::Value(src).into();
                }
                Fold::Failed
            }
            MemrefFold::ExtractStridedMetadata => fold_extract_strided_metadata(b, op),
            MemrefFold::Transpose => fold_transpose(b, op),
        }
    }

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(SimplifyAllocConst).add(SimplifyDeadAlloc).add(SimplifyAllocaConst).add(SimplifyDeadAlloca).add(SimplifyDeadRealloc);
        set.add_boxed(alloc::boxed::Box::new(crate::ComposeReassociative { name: "ComposeExpandOfExpand", dialect: crate::Shapes::Memref, expand: true }));
        set.add_boxed(alloc::boxed::Box::new(crate::ComposeExpandOfCollapse { name: "ComposeExpandOfCollapseOp", dialect: crate::Shapes::Memref }));
        set.add(ExpandShapeOpMemRefCastFolder);
        set.add_boxed(alloc::boxed::Box::new(crate::ComposeReassociative { name: "ComposeCollapseOfCollapse", dialect: crate::Shapes::Memref, expand: false }));
        set.add_boxed(alloc::boxed::Box::new(crate::ComposeCollapseOfExpand { name: "ComposeCollapseOfExpandOp", dialect: crate::Shapes::Memref }));
        set.add(CollapseShapeOpMemRefCastFolder);
        set.add(ReinterpretCastOpExtractStridedMetadataFolder).add(ReinterpretCastOpConstantFolder);
        set.add(FoldEmptyCopy).add(FoldSelfCopy).add(DimOfMemRefReshape);
        set.add(AllocaScopeInliner).add(AllocaScopeHoister);
        set.add(ViewOpShapeFolder).add(ViewOpMemrefCastFolder);
        set.add(SubViewConstantArguments).add(SubViewOpMemRefCastFolder).add(TrivialSubViewOpFolder);
    }
}
