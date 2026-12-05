//! `memref-expand` (upstream `ExpandOps.cpp`): a `memref.reshape` whose shape operand has a static
//! shape made a `memref.reinterpret_cast` of its source, the dynamic sizes loaded from the shape,
//! the strides those of the identity layout

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Dim, Error, OpId, Type, ValueId, SSA};
use mlirformat::{arith, memref};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// The ops the pass looks at or makes
pub(super) trait ExpandOpsRegistry<'a>: mlirformat::Registry<'a> + Contains<memref::ReshapeOp<'a>> + Contains<memref::ReinterpretCastOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::MulI<'a>> + Contains<arith::IndexCast<'a>> {}

impl<'a, O> ExpandOpsRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<memref::ReshapeOp<'a>> + Contains<memref::ReinterpretCastOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::MulI<'a>> + Contains<arith::IndexCast<'a>> {}

fn index<'a, O: ExpandOpsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: i64) -> ValueId {
    rw.put(arith::Constant { value: Attribute::index(v) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None))
}

fn muli<'a, O: ExpandOpsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, lhs: ValueId, rhs: ValueId) -> ValueId {
    rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs, rhs, result: Type::Index }, Vec::new(), None))
}

/// A size or stride: static, or a value
enum Ofr {
    Static(i64),
    Value(ValueId),
}

/// upstream's `MemRefReshapeOpConverter`
pub struct MemRefReshapeOpConverter;

impl<'a, O: ExpandOpsRegistry<'a>> Pattern<'a, O> for MemRefReshapeOpConverter {
    const NAME: &'static str = "MemRefReshapeOpConverter";

    fn matches(op: &O) -> bool {
        Contains::<memref::ReshapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let ssa = rw.ssa();
        let (source, shape) = (ssa.operand(op, 0), ssa.operand(op, 1));
        let (source_ty, shape_ty) = (ssa.value_type(source).clone(), ssa.value_type(shape).clone());
        let result_ty = ssa.value_type(ssa.result(op, 0)).clone();
        let Type::Shaped(st) = &shape_ty else { return false };
        let Some(&[rank]) = st.dims().as_deref() else { return false };
        if st.dims().is_none_or(|d| d.contains(&Dim::DYNAMIC)) {
            return false;
        }
        let Type::Shaped(rt) = &result_ty else { return false };
        let Some(dims) = rt.dims() else { return false };
        let loc = ssa.loc(op).cloned();
        let shape_elem = st.elem.clone();
        let rank = rank as usize;
        let mut sizes: Vec<Ofr> = (0..rank).map(|_| Ofr::Static(0)).collect();
        let mut strides: Vec<Ofr> = (0..rank).map(|_| Ofr::Static(1)).collect();
        let mut stride: Option<ValueId> = None;
        let mut static_stride = 1i64;
        rw.set_before(op);
        rw.set_new_loc(loc);
        for i in (0..rank).rev() {
            let dynamic = dims[i] == Dim::DYNAMIC;
            // dynamic sizes loaded from the shape, static ones made constants
            let size = if dynamic {
                let at = index(rw, i as i64);
                let parts = memref::LoadOpParts { memref: shape, indices: vec![at], memref_ty: shape_ty.clone(), indices_ty: Type::Index, result: (*shape_elem).clone() };
                let mut size = rw.put(memref::LoadOp::default(), memref::LoadOp::state(parts, Vec::new(), None));
                if *shape_elem != Type::Index {
                    let parts = arith::IndexCastParts { input: size, in_ty: (*shape_elem).clone(), out: Type::Index };
                    size = rw.put(arith::IndexCast::default(), arith::IndexCast::state(parts, Vec::new(), None));
                }
                sizes[i] = Ofr::Value(size);
                size
            } else {
                sizes[i] = Ofr::Static(dims[i]);
                index(rw, dims[i])
            };
            strides[i] = match stride {
                Some(s) => Ofr::Value(s),
                None => Ofr::Static(static_stride),
            };
            if i > 0 {
                if let Some(s) = stride {
                    stride = Some(muli(rw, s, size));
                } else if dynamic {
                    let k = index(rw, static_stride);
                    stride = Some(muli(rw, k, size));
                } else {
                    static_stride *= dims[i];
                }
            }
        }
        let split = |xs: &[Ofr]| -> (Vec<i64>, Vec<ValueId>) {
            let statics = xs.iter().map(|x| if let Ofr::Static(v) = x { *v } else { Dim::DYNAMIC }).collect();
            let values = xs.iter().filter_map(|x| if let Ofr::Value(v) = x { Some(*v) } else { None }).collect();
            (statics, values)
        };
        let (static_sizes, sizes) = split(&sizes);
        let (static_strides, strides) = split(&strides);
        let parts = memref::ReinterpretCastOpParts { source, offsets: Vec::new(), sizes, strides, source_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: result_ty };
        let props = memref::ReinterpretCastOp { static_offsets: Attribute::dense_i64(&[0]), static_sizes: Attribute::dense_i64(&static_sizes), static_strides: Attribute::dense_i64(&static_strides) };
        let loc = rw.ssa().loc(op).cloned();
        let cast = rw.put(props, memref::ReinterpretCastOp::state(parts, Vec::new(), loc));
        rw.replace_op(op, &[cast]);
        true
    }
}

/// `memref-expand`: a partial conversion whose only pattern is [`MemRefReshapeOpConverter`]
/// (upstream marks a reshape of a static shape illegal; the pattern converts every such one)
pub struct ExpandOps;

impl<'a, O: ExpandOpsRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ExpandOps {
    const NAME: &'static str = "memref-expand";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (MemRefReshapeOpConverter, ())> = Selection::all();
        apply_partial_conversion::<O, _, (IsOp<memref::ReshapeOp<'a>>, ()), ()>(ssa, op, &patterns).map_err(|e| Error(String::from(e.0.as_str())))
    }
}
