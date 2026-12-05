//! `expand-realloc` (upstream `ExpandRealloc.cpp`): each 1-d `memref.realloc` made an `scf.if`
//! that, when the old buffer is smaller than asked, allocates the new one, copies the old values
//! into its leading subview and (with `emit-deallocs`, the default) frees the old one; otherwise
//! reinterpret-casts the old buffer to the asked size

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Dim, Error, OpId, Shaped, StridedLayout, Type, ValueId, SSA};
use mlirformat::arith::CmpIPredicate;
use mlirformat::{arith, memref, scf};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// The ops the pass looks at or makes
pub(super) trait ExpandReallocRegistry<'a>: mlirformat::Registry<'a> + Contains<memref::ReallocOp<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::DimOp<'a>> + Contains<memref::SubViewOp<'a>> + Contains<memref::CopyOp<'a>> + Contains<memref::DeallocOp<'a>> + Contains<memref::ReinterpretCastOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::CmpI<'a>> + Contains<scf::If<'a>> + Contains<scf::YieldOp<'a>> {}

impl<'a, O> ExpandReallocRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<memref::ReallocOp<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::DimOp<'a>> + Contains<memref::SubViewOp<'a>> + Contains<memref::CopyOp<'a>> + Contains<memref::DeallocOp<'a>> + Contains<memref::ReinterpretCastOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::CmpI<'a>> + Contains<scf::If<'a>> + Contains<scf::YieldOp<'a>> {}

/// The static size of a 1-d memref type (`Dim::DYNAMIC` when dynamic)
fn size_of(ty: &Type<'_>) -> i64 {
    match ty {
        Type::Shaped(s) => s.dims().and_then(|d| d.first().copied()).unwrap_or(Dim::DYNAMIC),
        _ => Dim::DYNAMIC,
    }
}

fn index<'a, O: ExpandReallocRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: i64) -> ValueId {
    rw.put(arith::Constant { value: Attribute::index(v) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None))
}

fn yield_<'a, O: ExpandReallocRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId) {
    let ty = rw.ssa().value_type(v).clone();
    rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: vec![v], results_ty: vec![ty] }, Vec::new(), None));
}

/// upstream's `ExpandReallocOpPattern` (`DEALLOCS`: `emitDeallocs`)
pub struct ExpandReallocPattern<const DEALLOCS: bool>;

impl<'a, O: ExpandReallocRegistry<'a>, const DEALLOCS: bool> Pattern<'a, O> for ExpandReallocPattern<DEALLOCS> {
    const NAME: &'static str = "ExpandReallocOpPattern";

    fn matches(op: &O) -> bool {
        Contains::<memref::ReallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(realloc) = rw.ssa().get::<memref::ReallocOp<'a>>(op) else { return false };
        let alignment = realloc.alignment.clone();
        let source = rw.ssa().operand(op, 0);
        let dynamic: Option<ValueId> = rw.ssa().operand_group(op, 1).first().copied();
        let result = rw.ssa().results(op)[0];
        let (source_ty, result_ty) = (rw.ssa().value_type(source).clone(), rw.ssa().value_type(result).clone());
        let Type::Shaped(src) = &source_ty else { return false };
        let (in_size, out_size) = (size_of(&source_ty), size_of(&result_ty));
        rw.set_before(op);
        // the old size: static, or a memref.dim
        let curr = if in_size == Dim::DYNAMIC {
            let zero = index(rw, 0);
            let p = memref::DimOpParts { source, index: zero, source_ty: source_ty.clone(), index_ty: Type::Index, result: Type::Index };
            Some(rw.put(memref::DimOp::default(), memref::DimOp::state(p, Vec::new(), None)))
        } else {
            None
        };
        let lhs = curr.unwrap_or_else(|| index(rw, in_size));
        let rhs = match dynamic {
            Some(d) if out_size == Dim::DYNAMIC => d,
            _ => index(rw, out_size),
        };
        let cond = rw.put(arith::CmpI { predicate: CmpIPredicate::ult, ..Default::default() }, arith::CmpI::state(arith::CmpIParts { lhs, rhs, ty: Type::Index, result: Type::I1 }, Vec::new(), None));
        let (t, e) = rw.modify(op, |s| (s.create_region(), s.create_region()));
        let if_op = rw.create(scf::If::default(), scf::If::state(scf::IfParts { condition: cond, then_region: t, else_region: e, condition_ty: Type::I1, results: vec![result_ty.clone()] }, Vec::new(), None));
        // then: a new buffer, the old values copied into its leading subview
        let tb = rw.create_block(t, &[]);
        rw.set_end(tb);
        let ap = memref::AllocOpParts { dynamic_sizes: dynamic.into_iter().collect(), symbol_operands: Vec::new(), dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: result_ty.clone() };
        let new_alloc = rw.put(memref::AllocOp { alignment }, memref::AllocOp::state(ap, Vec::new(), None));
        let sub_ty = Type::Shaped(Box::new(Shaped {
            kind: src.kind.clone(),
            shape: Some(vec![Dim::from(in_size)]),
            elem: src.elem.clone(),
            extras: core::iter::once(Attribute::from(StridedLayout { strides: vec![1], offset: 0 })).chain(src.memory_space().cloned()).collect(),
        }));
        let sp = memref::SubViewOpParts { source: new_alloc, offsets: Vec::new(), sizes: curr.into_iter().collect(), strides: Vec::new(), source_ty: result_ty.clone(), offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: sub_ty.clone() };
        let props = memref::SubViewOp { static_offsets: Attribute::dense_i64(&[0]), static_sizes: Attribute::dense_i64(&[in_size]), static_strides: Attribute::dense_i64(&[1]) };
        let subview = rw.put(props, memref::SubViewOp::state(sp, Vec::new(), None));
        rw.create(memref::CopyOp::default(), memref::CopyOp::state(memref::CopyOpParts { source, target: subview, source_ty: source_ty.clone(), target_ty: sub_ty }, Vec::new(), None));
        if DEALLOCS {
            rw.create(memref::DeallocOp::default(), memref::DeallocOp::state(memref::DeallocOpParts { memref: source, memref_ty: source_ty.clone() }, Vec::new(), None));
        }
        yield_(rw, new_alloc);
        // else: the old buffer reinterpret-cast to the asked size
        let eb = rw.create_block(e, &[]);
        rw.set_end(eb);
        let sizes = if out_size == Dim::DYNAMIC { vec![rhs] } else { Vec::new() };
        let rp = memref::ReinterpretCastOpParts { source, offsets: Vec::new(), sizes, strides: Vec::new(), source_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: result_ty };
        let props = memref::ReinterpretCastOp { static_offsets: Attribute::dense_i64(&[0]), static_sizes: Attribute::dense_i64(&[out_size]), static_strides: Attribute::dense_i64(&[1]) };
        let casted = rw.put(props, memref::ReinterpretCastOp::state(rp, Vec::new(), None));
        yield_(rw, casted);
        let r = rw.ssa().results(if_op)[0];
        rw.replace_op(op, &[r]);
        true
    }
}

/// `expand-realloc` (option `emit-deallocs`, default true)
pub struct ExpandRealloc;

impl<'a, O: ExpandReallocRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ExpandRealloc {
    const NAME: &'static str = "expand-realloc";
    const OPTIONS: &'static [&'static str] = &["emit-deallocs"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        if options.flag("emit-deallocs", true)? {
            let patterns: Selection<'a, O, (ExpandReallocPattern<true>, ())> = Selection::all();
            apply_partial_conversion::<O, _, (), (IsOp<memref::ReallocOp<'a>>, ())>(ssa, op, &patterns)
        } else {
            let patterns: Selection<'a, O, (ExpandReallocPattern<false>, ())> = Selection::all();
            apply_partial_conversion::<O, _, (), (IsOp<memref::ReallocOp<'a>>, ())>(ssa, op, &patterns)
        }
        .map_err(|e| Error(String::from(e.0.as_str())))
    }
}
