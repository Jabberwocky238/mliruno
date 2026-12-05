//! What memref's and tensor's slice ops share: offsets, sizes and strides as constants or values
//! (`OpFoldResult`), the slice ops' lists read from their parts, slice ops made anew, dims

use alloc::vec::Vec;
use mlircontext::{Attribute, Const, Contains, Dim, OpId, Registry, Shaped, ShapedKind, StridedLayout, Type, ValueId, SSA};
use mlirformat::{arith, memref, tensor, Ofr};

use crate::analysis::MemrefLayout;
use crate::rewrite::Rewriter;

/// The ops the slice helpers look at or make
pub(crate) trait SliceRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<arith::Constant<'a>>
    + Contains<memref::DimOp<'a>>
    + Contains<memref::SubViewOp<'a>>
    + Contains<memref::ReinterpretCastOp<'a>>
    + Contains<tensor::DimOp<'a>>
    + Contains<tensor::ExtractSliceOp<'a>>
    + Contains<tensor::InsertSliceOp<'a>>
    + Contains<tensor::ParallelInsertSliceOp<'a>>
{
}

impl<'a, O> SliceRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<arith::Constant<'a>>
        + Contains<memref::DimOp<'a>>
        + Contains<memref::SubViewOp<'a>>
        + Contains<memref::ReinterpretCastOp<'a>>
        + Contains<tensor::DimOp<'a>>
        + Contains<tensor::ExtractSliceOp<'a>>
        + Contains<tensor::InsertSliceOp<'a>>
        + Contains<tensor::ParallelInsertSliceOp<'a>>
{
}

/// The integer value of an `arith.constant` defining `v`
pub(crate) fn const_index<'a, O: Registry + Contains<arith::Constant<'a>>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<i64> {
    let c = ssa.get::<arith::Constant<'a>>(ssa.defining_op(v)?)?;
    Some(Const::try_from(&c.value).ok()?.as_int()?.signed() as i64)
}

/// `o` as a constant: its own, or that of the `arith.constant` defining it
pub(crate) fn ofr_int<'a, O: Registry + Contains<arith::Constant<'a>>>(ssa: &SSA<'a, O>, o: Ofr) -> Option<i64> {
    match o {
        Ofr::C(c) => Some(c),
        Ofr::V(v) => const_index(ssa, v),
    }
}

pub(crate) fn ofr_in_bounds(shape: &[i64], offsets: &[Ofr], sizes: &[Ofr], strides: &[Ofr]) -> bool {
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

/// The values of `list` defined by constants made constants (but negatives where `non_negative`,
/// zeros where `non_zero`); whether any changed
pub(crate) fn ofr_fold_list<'a, O: Registry + Contains<arith::Constant<'a>>>(ssa: &SSA<'a, O>, list: &mut [Ofr], non_negative: bool, non_zero: bool) -> bool {
    let mut changed = false;
    for o in list.iter_mut() {
        let Ofr::V(v) = *o else { continue };
        let Some(c) = const_index(ssa, v) else { continue };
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

pub(crate) fn ofr_mixed(statics: &[i64], dynamic: &[ValueId]) -> Vec<Ofr> {
    let mut d = dynamic.iter();
    statics.iter().map(|s| if *s == Dim::DYNAMIC { d.next().map_or(Ofr::C(Dim::DYNAMIC), |v| Ofr::V(*v)) } else { Ofr::C(*s) }).collect()
}

/// `list` as the op's operands for its dynamic entries and the dense i64 array of all entries
/// (`Dim::DYNAMIC` where dynamic)
pub(crate) fn ofr_parts<'a>(list: &[Ofr]) -> (Vec<ValueId>, Attribute<'a>) {
    let (st, dy) = ofr_split(list);
    (dy, Attribute::dense_i64(&st))
}

fn statics(a: &Attribute<'_>) -> Vec<i64> {
    a.dense_values().unwrap_or_default()
}

/// The offsets, sizes and strides of a slice op (`OffsetSizeAndStrideOpInterface`, read from the
/// parts of memref's and tensor's slice ops until mlirformat implements the interface)
pub(crate) fn slice_lists<'a, O: SliceRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<[Vec<Ofr>; 3]> {
    macro_rules! lists {
        ($t:ty) => {
            if let Some(x) = ssa.get::<$t>(op) {
                return Some([
                    ofr_mixed(&statics(&x.static_offsets), <$t>::offsets(ssa, op)),
                    ofr_mixed(&statics(&x.static_sizes), <$t>::sizes(ssa, op)),
                    ofr_mixed(&statics(&x.static_strides), <$t>::strides(ssa, op)),
                ]);
            }
        };
    }
    lists!(memref::SubViewOp<'a>);
    lists!(memref::ReinterpretCastOp<'a>);
    lists!(tensor::ExtractSliceOp<'a>);
    lists!(tensor::InsertSliceOp<'a>);
    lists!(tensor::ParallelInsertSliceOp<'a>);
    None
}

/// The three lists as the static properties and dynamic operands of a slice op
struct SliceParts<'a> {
    offsets: Vec<ValueId>,
    sizes: Vec<ValueId>,
    strides: Vec<ValueId>,
    static_offsets: Attribute<'a>,
    static_sizes: Attribute<'a>,
    static_strides: Attribute<'a>,
}

impl<'a> SliceParts<'a> {
    fn of(l: &[Vec<Ofr>; 3]) -> Self {
        let [(offsets, static_offsets), (sizes, static_sizes), (strides, static_strides)] = l.clone().map(|x| ofr_parts(&x));
        Self { offsets, sizes, strides, static_offsets, static_sizes, static_strides }
    }
}

/// A `tensor.extract_slice` of `src` at `l` (offsets, sizes, strides), of type `ty`, at the
/// insertion point
pub(crate) fn extract_slice<'a, O: SliceRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, src: ValueId, l: &[Vec<Ofr>; 3], ty: Type<'a>) -> ValueId {
    let p = SliceParts::of(l);
    let source_ty = rw.ssa().value_type(src).clone();
    let parts = tensor::ExtractSliceOpParts { source: src, offsets: p.offsets, sizes: p.sizes, strides: p.strides, source_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: ty };
    let op = tensor::ExtractSliceOp { static_offsets: p.static_offsets, static_sizes: p.static_sizes, static_strides: p.static_strides };
    rw.put(op, tensor::ExtractSliceOp::state(parts, Vec::new(), None))
}

/// A `memref.subview` of `src` at `l`, of type `ty`, at the insertion point
pub(crate) fn subview<'a, O: SliceRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, src: ValueId, l: &[Vec<Ofr>; 3], ty: Type<'a>) -> ValueId {
    let p = SliceParts::of(l);
    let source_ty = rw.ssa().value_type(src).clone();
    let parts = memref::SubViewOpParts { source: src, offsets: p.offsets, sizes: p.sizes, strides: p.strides, source_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: ty };
    let op = memref::SubViewOp { static_offsets: p.static_offsets, static_sizes: p.static_sizes, static_strides: p.static_strides };
    rw.put(op, memref::SubViewOp::state(parts, Vec::new(), None))
}

/// A `memref.reinterpret_cast` of `src` to offset, sizes and strides `l`, of type `ty`, at the
/// insertion point
pub(crate) fn reinterpret_cast<'a, O: SliceRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, src: ValueId, l: &[Vec<Ofr>; 3], ty: Type<'a>) -> ValueId {
    let p = SliceParts::of(l);
    let source_ty = rw.ssa().value_type(src).clone();
    let parts = memref::ReinterpretCastOpParts { source: src, offsets: p.offsets, sizes: p.sizes, strides: p.strides, source_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: ty };
    let op = memref::ReinterpretCastOp { static_offsets: p.static_offsets, static_sizes: p.static_sizes, static_strides: p.static_strides };
    rw.put(op, memref::ReinterpretCastOp::state(parts, Vec::new(), None))
}

/// `op`, a `tensor.insert_slice` or `tensor.parallel_insert_slice`, replaced by the same insert
/// of `src` into `dst` at `l`; false for another op
pub(crate) fn replace_insert_like<'a, O: SliceRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, src: ValueId, dst: ValueId, l: &[Vec<Ofr>; 3]) -> bool {
    let p = SliceParts::of(l);
    let (source_ty, dest_ty) = (rw.ssa().value_type(src).clone(), rw.ssa().value_type(dst).clone());
    let (static_offsets, static_sizes, static_strides) = (p.static_offsets, p.static_sizes, p.static_strides);
    if rw.ssa().is::<tensor::InsertSliceOp<'a>>(op) {
        let parts = tensor::InsertSliceOpParts { source: src, dest: dst, offsets: p.offsets, sizes: p.sizes, strides: p.strides, source_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: dest_ty };
        rw.replace_with(op, tensor::InsertSliceOp { static_offsets, static_sizes, static_strides }, tensor::InsertSliceOp::state(parts, Vec::new(), None));
    } else if rw.ssa().is::<tensor::ParallelInsertSliceOp<'a>>(op) {
        let parts = tensor::ParallelInsertSliceOpParts { source: src, dest: dst, offsets: p.offsets, sizes: p.sizes, strides: p.strides, source_ty, dest_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index };
        rw.replace_with(op, tensor::ParallelInsertSliceOp { static_offsets, static_sizes, static_strides }, tensor::ParallelInsertSliceOp::state(parts, Vec::new(), None));
    } else {
        return false;
    }
    true
}

/// `o` as a value: itself, or an `arith.constant` of it at the insertion point
pub(crate) fn value_of<'a, O: SliceRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, o: Ofr) -> ValueId {
    match o {
        Ofr::V(v) => v,
        Ofr::C(c) => rw.put(arith::Constant { value: Attribute::index(c) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None)),
    }
}

/// The size of `v`'s dimension `i` (`v` a memref or a tensor), as a `memref.dim` / `tensor.dim`
/// at the insertion point; the driver folds it if it can (upstream `createOrFold`)
pub(crate) fn emit_dim<'a, O: SliceRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, i: usize) -> ValueId {
    let index = value_of(rw, Ofr::C(i as i64));
    let source_ty = rw.ssa().value_type(v).clone();
    let memref = matches!(&source_ty, Type::Shaped(s) if s.kind == ShapedKind::MemRef);
    if memref {
        let parts = memref::DimOpParts { source: v, index, source_ty, index_ty: Type::Index, result: Type::Index };
        rw.put(memref::DimOp::default(), memref::DimOp::state(parts, Vec::new(), None))
    } else {
        let parts = tensor::DimOpParts { source: v, index, source_ty, index_ty: Type::Index, result: Type::Index };
        rw.put(tensor::DimOp::default(), tensor::DimOp::state(parts, Vec::new(), None))
    }
}

/// The size of `v`'s dimension `i`: the static size, or a dim op
pub(crate) fn mixed_size<'a, O: SliceRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, i: usize) -> Ofr {
    match rw.ssa().value_type(v).dims().unwrap_or_default().get(i) {
        Some(d) if *d != Dim::DYNAMIC => Ofr::C(*d),
        _ => Ofr::V(emit_dim(rw, v, i)),
    }
}

pub(crate) fn mixed_sizes<'a, O: SliceRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId) -> Vec<Ofr> {
    (0..rw.ssa().value_type(v).dims().unwrap_or_default().len()).map(|i| mixed_size(rw, v, i)).collect()
}

/// The entries of `list` known from `statics`, or from constants, made constants
pub(crate) fn ofr_constify<'a, O: Registry + Contains<arith::Constant<'a>>>(ssa: &SSA<'a, O>, list: &mut [Ofr], statics: &[i64]) {
    for (o, s) in list.iter_mut().zip(statics) {
        if *s != Dim::DYNAMIC {
            *o = Ofr::C(*s);
        } else if let Some(c) = ofr_int(ssa, *o) {
            *o = Ofr::C(c);
        }
    }
}

/// The sizes, strides and offset of memref type `t`
pub(crate) fn ofr_statics(t: &Type<'_>) -> Option<(Vec<i64>, Vec<i64>, i64)> {
    let Type::Shaped(s) = t else { return None };
    let sizes = s.shape.as_ref()?.iter().map(|d| if let Dim::Static(n) = d { *n } else { Dim::DYNAMIC }).collect();
    let (strides, offset) = s.strides_and_offset()?;
    Some((sizes, strides, offset))
}

pub(crate) fn ofr_dropped(sizes: &[Ofr], reduced: &[i64]) -> Vec<bool> {
    let mut j = 0;
    sizes
        .iter()
        .map(|s| {
            let n = if let Ofr::C(c) = s { *c } else { Dim::DYNAMIC };
            if reduced.get(j) == Some(&n) {
                j += 1;
                false
            } else {
                n == 1
            }
        })
        .collect()
}

/// The type of a subview of `src` at the lists, without the `dropped` dims
pub(crate) fn ofr_subview_type<'a>(src: &Shaped<'a>, offsets: &[Ofr], sizes: &[Ofr], strides: &[Ofr], dropped: &[bool]) -> Option<Type<'a>> {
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
    Some(Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(shape), elem: src.elem.clone(), extras })))
}
