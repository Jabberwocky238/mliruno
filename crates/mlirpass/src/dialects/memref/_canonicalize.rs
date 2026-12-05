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
