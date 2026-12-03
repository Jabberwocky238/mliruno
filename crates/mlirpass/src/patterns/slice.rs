use mlirformat::interfaces::infer_type_op_interface::ReifyRankedShapedTypeOpInterface;
use mlirformat::interfaces::types::Ofr;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{arith, Attribute, Dim, ShapedKind, StridedLayout, Type};

use crate::{BodyCx, Body, MemrefLayout, OpData, OpId, ValueId};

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

impl<'a> OpData<'a> {
    pub(crate) fn mixed(name: &str, lead: &[ValueId], lists: &[&[Ofr]], names: &[&str]) -> Self {
        let mut ops = lead.to_vec();
        let mut segs = vec![1usize; lead.len()];
        let mut data = OpData::build(name);
        for (l, n) in lists.iter().zip(names) {
            let (st, dy) = ofr_split(l);
            segs.push(dy.len());
            ops.extend(dy);
            data.set(n, Attribute::dense_i64(&st));
        }
        data.operands(&ops).segments(&segs)
    }

    pub fn sliced(name: &str, lead: &[ValueId], l: &[Vec<Ofr>; 3]) -> Self {
        OpData::mixed(name, lead, &[&l[0], &l[1], &l[2]], &["static_offsets", "static_sizes", "static_strides"])
    }
}

impl<'a> crate::Rewriter<'_, 'a> {
    pub fn value_of(&mut self, o: Ofr) -> ValueId {
        match o {
            Ofr::V(v) => v,
            Ofr::C(c) => {
                let k = self.emit(arith::Constant::new(Attribute::index(c), Type::Index));
                self.body[k].results[0]
            }
        }
    }

    /// `memref.dim` or `tensor.dim` of `v`'s dimension at `k`, as `v` is a memref or a tensor
    fn dim_op(&self, v: ValueId, k: ValueId) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a> {
        let ty = self.body[v].ty.clone();
        match &ty {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => alloc::boxed::Box::new(mlirformat::memref::DimOp::new(v, k, ty, Type::Index, Type::Index)),
            _ => alloc::boxed::Box::new(mlirformat::tensor::DimOp::new(v, k, ty, Type::Index, Type::Index)),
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
