use mlirformat::interfaces::infer_type_op_interface::ReifyRankedShapedTypeOpInterface;
use mlirformat::interfaces::types::Ofr;
use alloc::vec::Vec;

use mlirformat::{arith, Attribute, Dim, ShapedKind, StridedLayout, Type};

use crate::{BodyCx, Body, MemrefLayout, OpId, ValueId};

pub fn ofr_in_bounds(shape: &[i64], offsets: &[Ofr], sizes: &[Ofr], strides: &[Ofr]) -> bool {
    let st = |o: &Ofr| if let Ofr::C(c) = o { *c } else { Dim::DYNAMIC };
    for (i, s) in shape.iter().enumerate() {
        let (Some(o), Some(z), Some(t)) = (offsets.get(i).map(st), sizes.get(i).map(st), strides.get(i).map(st)) else { continue };
        if *s == Dim::DYNAMIC || o == Dim::DYNAMIC {
            continue;
        }
        if o >= *s {
            return false;
        }
        if z == Dim::DYNAMIC || t == Dim::DYNAMIC {
            continue;
        }
        if o + (z - 1) * t >= *s {
            return false;
        }
    }
    true
}

pub fn ofr_fold_list(b: &Body<'_>, list: &mut [Ofr], non_negative: bool, non_zero: bool) -> bool {
    let mut changed = false;
    for o in list.iter_mut() {
        let Ofr::V(v) = *o else { continue };
        let Some(c) = b.const_index(v) else { continue };
        if (non_negative && c < 0) || (non_zero && c == 0) {
            continue;
        }
        *o = Ofr::C(c);
        changed = true;
    }
    changed
}

pub(crate) fn ofr_split(list: &[Ofr]) -> (Vec<i64>, Vec<ValueId>) {
    let mut st = Vec::new();
    let mut dy = Vec::new();
    for o in list {
        match o {
            Ofr::C(c) => st.push(*c),
            Ofr::V(v) => {
                st.push(Dim::DYNAMIC);
                dy.push(*v);
            }
        }
    }
    (st, dy)
}

pub fn ofr_mixed(statics: &[i64], dynamic: &[ValueId]) -> Vec<Ofr> {
    let mut d = dynamic.iter();
    statics.iter().map(|s| if *s == Dim::DYNAMIC { d.next().map_or(Ofr::C(Dim::DYNAMIC), |v| Ofr::V(*v)) } else { Ofr::C(*s) }).collect()
}

/// `list` as the op's operands for its dynamic entries and the dense i64 array of all entries
/// (`Dim::DYNAMIC` where dynamic)
pub fn ofr_parts<'a>(list: &[Ofr]) -> (Vec<ValueId>, Attribute<'a>) {
    let (st, dy) = ofr_split(list);
    (dy, Attribute::dense_i64(&st))
}

/// `tensor.extract_slice` of `src` at `l` (offsets, sizes, strides), of type `ty`
pub fn extract_slice<'a>(b: &Body<'a>, src: ValueId, l: &[Vec<Ofr>; 3], ty: Type<'a>) -> mlirformat::tensor::ExtractSliceOp<'a> {
    let [(o, so), (z, sz), (t, st)] = l.clone().map(|x| ofr_parts(&x));
    mlirformat::tensor::ExtractSliceOp { source: src, offsets: o, sizes: z, strides: t, static_offsets: so, static_sizes: sz, static_strides: st, source_ty: b[src].ty.clone(), offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: ty, ..Default::default() }
}

/// `tensor.insert_slice` of `src` into `dst` at `l`
pub fn insert_slice<'a>(b: &Body<'a>, src: ValueId, dst: ValueId, l: &[Vec<Ofr>; 3]) -> mlirformat::tensor::InsertSliceOp<'a> {
    let [(o, so), (z, sz), (t, st)] = l.clone().map(|x| ofr_parts(&x));
    mlirformat::tensor::InsertSliceOp { source: src, dest: dst, offsets: o, sizes: z, strides: t, static_offsets: so, static_sizes: sz, static_strides: st, source_ty: b[src].ty.clone(), offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: b[dst].ty.clone(), ..Default::default() }
}

/// `tensor.parallel_insert_slice` of `src` into `dst` at `l`
pub fn parallel_insert_slice<'a>(b: &Body<'a>, src: ValueId, dst: ValueId, l: &[Vec<Ofr>; 3]) -> mlirformat::tensor::ParallelInsertSliceOp<'a> {
    let [(o, so), (z, sz), (t, st)] = l.clone().map(|x| ofr_parts(&x));
    mlirformat::tensor::ParallelInsertSliceOp { source: src, dest: dst, offsets: o, sizes: z, strides: t, static_offsets: so, static_sizes: sz, static_strides: st, source_ty: b[src].ty.clone(), dest_ty: b[dst].ty.clone(), offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, ..Default::default() }
}

/// `memref.subview` of `src` at `l`, of type `ty`
pub fn subview<'a>(b: &Body<'a>, src: ValueId, l: &[Vec<Ofr>; 3], ty: Type<'a>) -> mlirformat::memref::SubViewOp<'a> {
    let [(o, so), (z, sz), (t, st)] = l.clone().map(|x| ofr_parts(&x));
    mlirformat::memref::SubViewOp { source: src, offsets: o, sizes: z, strides: t, static_offsets: so, static_sizes: sz, static_strides: st, source_ty: b[src].ty.clone(), offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: ty, ..Default::default() }
}

/// `memref.reinterpret_cast` of `src` to offset, sizes and strides `l`, of type `ty`
pub fn reinterpret_cast<'a>(b: &Body<'a>, src: ValueId, l: &[Vec<Ofr>; 3], ty: Type<'a>) -> mlirformat::memref::ReinterpretCastOp<'a> {
    let [(o, so), (z, sz), (t, st)] = l.clone().map(|x| ofr_parts(&x));
    mlirformat::memref::ReinterpretCastOp { source: src, offsets: o, sizes: z, strides: t, static_offsets: so, static_sizes: sz, static_strides: st, source_ty: b[src].ty.clone(), offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: ty, ..Default::default() }
}

/// The extract op `op` is (`tensor.extract_slice` or `memref.subview`), of `src` at `l` and of
/// type `ty` instead
pub fn extract_like<'a>(b: &Body<'a>, op: OpId, src: ValueId, l: &[Vec<Ofr>; 3], ty: Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
    if b[op].is::<mlirformat::tensor::ExtractSliceOp>() {
        Some(alloc::boxed::Box::new(extract_slice(b, src, l, ty)))
    } else if b[op].is::<mlirformat::memref::SubViewOp>() {
        Some(alloc::boxed::Box::new(subview(b, src, l, ty)))
    } else {
        None
    }
}

/// The insert op `op` is (`tensor.insert_slice` or `tensor.parallel_insert_slice`), of `src` into
/// `dst` at `l` instead
pub fn insert_like<'a>(b: &Body<'a>, op: OpId, src: ValueId, dst: ValueId, l: &[Vec<Ofr>; 3]) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
    if b[op].is::<mlirformat::tensor::InsertSliceOp>() {
        Some(alloc::boxed::Box::new(insert_slice(b, src, dst, l)))
    } else if b[op].is::<mlirformat::tensor::ParallelInsertSliceOp>() {
        Some(alloc::boxed::Box::new(parallel_insert_slice(b, src, dst, l)))
    } else {
        None
    }
}

impl<'a> crate::Rewriter<'_, 'a> {
    pub fn value_of(&mut self, o: Ofr) -> ValueId {
        match o {
            Ofr::V(v) => v,
            Ofr::C(c) => {
                let k = self.emit(arith::Constant { value: Attribute::index(c), result: Type::Index, ..Default::default() });
                self.body[k].results[0]
            }
        }
    }

    /// `memref.dim` or `tensor.dim` of `v`'s dimension at `k`, as `v` is a memref or a tensor
    fn dim_op(&self, v: ValueId, k: ValueId) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a> {
        let ty = self.body[v].ty.clone();
        match &ty {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => alloc::boxed::Box::new(mlirformat::memref::DimOp { source: v, index: k, source_ty: ty, index_ty: Type::Index, result: Type::Index, ..Default::default() }),
            _ => alloc::boxed::Box::new(mlirformat::tensor::DimOp { source: v, index: k, source_ty: ty, index_ty: Type::Index, result: Type::Index, ..Default::default() }),
        }
    }

    /// The size of `v`'s dimension `i`: a dim op, folded if it can be
    pub fn fold_dim(&mut self, v: ValueId, i: usize) -> ValueId {
        let k = self.value_of(Ofr::C(i as i64));
        let d = self.dim_op(v, k);
        self.emit_boxed_or_fold(d)[0]
    }

    /// The size of `v`'s dimension `i`, as a dim op
    pub fn emit_dim(&mut self, v: ValueId, i: usize) -> ValueId {
        let k = self.value_of(Ofr::C(i as i64));
        let d = self.dim_op(v, k);
        let o = self.emit_box(d);
        self.body[o].results[0]
    }

    pub fn mixed_size(&mut self, v: ValueId, i: usize) -> Ofr {
        match self.body[v].ty.dims().unwrap_or_default().get(i) {
            Some(d) if *d != Dim::DYNAMIC => Ofr::C(*d),
            _ => Ofr::V(self.fold_dim(v, i)),
        }
    }

    pub fn mixed_sizes(&mut self, v: ValueId) -> Vec<Ofr> {
        (0..self.body[v].ty.dims().unwrap_or_default().len()).map(|i| self.mixed_size(v, i)).collect()
    }

    /// The sizes of every result of `op`, through `ReifyRankedShapedTypeOpInterface`
    pub fn reify(&mut self, op: OpId) -> Option<Vec<Vec<Ofr>>> {
        self.with_iface::<dyn ReifyRankedShapedTypeOpInterface<'static, BodyCx>, _>(op, |i, rw| i.reify_result_shapes(rw, op).ok())?
    }

    /// The size of dimension `dim` of result `result` of `op`, through
    /// `ReifyRankedShapedTypeOpInterface`
    pub fn reify_dim(&mut self, op: OpId, result: usize, dim: usize) -> Option<Ofr> {
        self.with_iface::<dyn ReifyRankedShapedTypeOpInterface<'static, BodyCx>, _>(op, |i, rw| i.reify_dim_of_result(rw, op, result as i32, dim as i32).ok())?
    }
}

pub fn ofr_constify(b: &Body<'_>, list: &mut [Ofr], statics: &[i64]) {
    for (o, s) in list.iter_mut().zip(statics) {
        if *s != Dim::DYNAMIC {
            *o = Ofr::C(*s);
        } else if let Some(c) = b.ofr_int(*o) {
            *o = Ofr::C(c);
        }
    }
}

pub fn ofr_statics(t: &Type<'_>) -> Option<(Vec<i64>, Vec<i64>, i64)> {
    let Type::Shaped(s) = t else { return None };
    let sizes = s.shape.as_ref()?.iter().map(|d| if let Dim::Static(n) = d { *n } else { Dim::DYNAMIC }).collect();
    let (strides, offset) = s.strides_and_offset()?;
    Some((sizes, strides, offset))
}

pub fn ofr_dropped(sizes: &[Ofr], reduced: &[i64]) -> Vec<bool> {
    let mut j = 0;
    sizes.iter().map(|s| {
        let n = if let Ofr::C(c) = s { *c } else { Dim::DYNAMIC };
        if reduced.get(j) == Some(&n) {
            j += 1;
            false
        } else {
            n == 1
        }
    }).collect()
}

pub fn ofr_subview_type<'a>(src: &mlirformat::Shaped<'a>, offsets: &[Ofr], sizes: &[Ofr], strides: &[Ofr], dropped: &[bool]) -> Option<Type<'a>> {
    let (src_strides, src_offset) = src.strides_and_offset()?;
    let c = |o: &Ofr| if let Ofr::C(c) = o { *c } else { Dim::DYNAMIC };
    if offsets.iter().chain(sizes).any(|o| matches!(o, Ofr::C(n) if *n < 0)) || strides.iter().any(|o| matches!(o, Ofr::C(0))) {
        return None;
    }
    let mul = |a: i64, b: i64| if a == 0 || b == 0 { 0 } else if a == Dim::DYNAMIC || b == Dim::DYNAMIC { Dim::DYNAMIC } else { a * b };
    let mut offset = src_offset;
    for (o, s) in offsets.iter().map(c).zip(&src_strides) {
        let term = mul(o, *s);
        offset = if offset == Dim::DYNAMIC || term == Dim::DYNAMIC { Dim::DYNAMIC } else { offset + term };
    }
    let mut shape = Vec::new();
    let mut out_strides = Vec::new();
    for (i, (z, (t, s))) in sizes.iter().map(c).zip(strides.iter().map(c).zip(&src_strides)).enumerate() {
        if dropped.get(i) == Some(&true) {
            continue;
        }
        shape.push(if z == Dim::DYNAMIC { Dim::Dynamic } else { Dim::Static(z) });
        out_strides.push(mul(t, *s));
    }
    let mut extras = alloc::vec![StridedLayout { strides: out_strides, offset }.into()];
    extras.extend(src.extras.iter().filter(|a| !a.is_layout()).cloned());
    Some(Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: ShapedKind::MemRef, shape: Some(shape), elem: src.elem.clone(), extras })))
}
