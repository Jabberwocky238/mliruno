//! `convert-bufferization-to-memref` (upstream `BufferizationToMemRef.cpp`): `bufferization.clone`
//! as a `memref.alloc` (an unranked one through a shape buffer and `memref.reshape`) and a
//! `memref.copy`, a single-memref `bufferization.dealloc` as an `scf.if` of `memref.dealloc`

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Dim, Error, OpId, Shaped, ShapedKind, Type, ValueId, SSA};
use mlirformat::{arith, bufferization, memref, scf};
use moremath::Executor;

use crate::analysis::memref_cast_foldable;
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, InDialect, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait ToMemrefRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::Embed<bufferization::BufferizationDialect<'a>> + Contains<bufferization::CloneOp<'a>> + Contains<bufferization::DeallocOp<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::CastOp<'a>> + Contains<memref::CopyOp<'a>> + Contains<memref::DimOp<'a>> + Contains<memref::RankOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<memref::ReshapeOp<'a>> + Contains<memref::DeallocOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::MulI<'a>> + Contains<scf::For<'a>> + Contains<scf::If<'a>> + Contains<scf::YieldOp<'a>>
{
}

impl<'a, O> ToMemrefRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::Embed<bufferization::BufferizationDialect<'a>> + Contains<bufferization::CloneOp<'a>> + Contains<bufferization::DeallocOp<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::CastOp<'a>> + Contains<memref::CopyOp<'a>> + Contains<memref::DimOp<'a>> + Contains<memref::RankOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<memref::ReshapeOp<'a>> + Contains<memref::DeallocOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::MulI<'a>> + Contains<scf::For<'a>> + Contains<scf::If<'a>> + Contains<scf::YieldOp<'a>>
{
}

fn cidx<'a, O: ToMemrefRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: i64) -> ValueId {
    rw.put(arith::Constant { value: Attribute::index(v) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None))
}

fn dim<'a, O: ToMemrefRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, source: ValueId, index: ValueId) -> ValueId {
    let source_ty = rw.ssa().value_type(source).clone();
    rw.put(memref::DimOp::default(), memref::DimOp::state(memref::DimOpParts { source, index, source_ty, index_ty: Type::Index, result: Type::Index }, Vec::new(), None))
}

fn alloc_op<'a, O: ToMemrefRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, dynamic_sizes: Vec<ValueId>, memref: Type<'a>) -> ValueId {
    let parts = memref::AllocOpParts { dynamic_sizes, symbol_operands: Vec::new(), dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref };
    rw.put(memref::AllocOp::default(), memref::AllocOp::state(parts, Vec::new(), None))
}

fn flat<'a>(elem: Type<'a>) -> Type<'a> {
    Type::Shaped(Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(vec![Dim::Dynamic]), elem: elem.into(), extras: Vec::new() }))
}

/// A buffer of unranked memref `input`'s shape: its sizes stored in a shape buffer, the product
/// allocated flat and reshaped
fn unranked<'a, O: ToMemrefRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, anchor: OpId, input: ValueId, s: &Shaped<'a>) -> ValueId {
    let in_ty = rw.ssa().value_type(input).clone();
    let (zero, one) = (cidx(rw, 0), cidx(rw, 1));
    let rank = rw.put(memref::RankOp::default(), memref::RankOp::state(memref::RankOpParts { memref: input, memref_ty: in_ty, result: Type::Index }, Vec::new(), None));
    let shape_ty = flat(Type::Index);
    let shape_parts = memref::AllocaOpParts { dynamic_sizes: vec![rank], symbol_operands: Vec::new(), dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: shape_ty.clone() };
    let shape = rw.put(memref::AllocaOp::default(), memref::AllocaOp::state(shape_parts, Vec::new(), None));
    let region = rw.modify(anchor, |x| x.create_region());
    let parts = scf::ForParts { lower_bound: zero, upper_bound: rank, step: one, init_args: vec![one], region, lower_bound_ty: Type::Index, results: vec![Type::Index] };
    let lp = rw.create(scf::For::default(), scf::For::state(parts, Vec::new(), None));
    let r = rw.ssa().regions(lp)[0];
    let body = rw.create_block(r, &[Type::Index, Type::Index]);
    let (i, acc) = (rw.ssa().args(body)[0], rw.ssa().args(body)[1]);
    let saved = rw.insertion();
    rw.set_end(body);
    let d = dim(rw, input, i);
    let store = memref::StoreOpParts { value: d, memref: shape, indices: vec![i], value_ty: Type::Index, memref_ty: shape_ty.clone(), indices_ty: Type::Index };
    rw.create(memref::StoreOp::default(), memref::StoreOp::state(store, Vec::new(), None));
    let m = rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs: acc, rhs: d, result: Type::Index }, Vec::new(), None));
    rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: vec![m], results_ty: vec![Type::Index] }, Vec::new(), None));
    if let Some(at) = saved {
        rw.set_insertion(at);
    }
    let size = rw.ssa().result(lp, 0);
    let flat_ty = flat((*s.elem).clone());
    let a = alloc_op(rw, vec![size], flat_ty.clone());
    let parts = memref::ReshapeOpParts { source: a, shape, source_ty: flat_ty, shape_ty, result: Type::Shaped(Box::new(s.clone())) };
    rw.put(memref::ReshapeOp::default(), memref::ReshapeOp::state(parts, Vec::new(), None))
}

/// `CloneOpConversion`
pub struct CloneOpConversion;

impl<'a, O: ToMemrefRegistry<'a>> Pattern<'a, O> for CloneOpConversion {
    const NAME: &'static str = "CloneOpConversion";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::CloneOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let ssa = rw.ssa();
        let input = ssa.operand(op, 0);
        let ty = ssa.value_type(ssa.result(op, 0)).clone();
        let Type::Shaped(s) = &ty else { return false };
        let s = (**s).clone();
        let alloc_ty = Type::Shaped(Box::new(Shaped { extras: s.extras.iter().filter(|a| !a.is_layout()).cloned().collect(), ..s.clone() }));
        if s.shape.is_some() && alloc_ty != ty && !memref_cast_foldable(&alloc_ty, &ty) {
            return false;
        }
        rw.set_before(op);
        let alloc = match &s.shape {
            None => unranked(rw, op, input, &s),
            Some(shape) => {
                let mut sizes = Vec::new();
                for (i, _) in shape.iter().enumerate().filter(|(_, d)| matches!(d, Dim::Dynamic)) {
                    let k = cidx(rw, i as i64);
                    sizes.push(dim(rw, input, k));
                }
                let a = alloc_op(rw, sizes, alloc_ty.clone());
                if alloc_ty == ty {
                    a
                } else {
                    rw.put(memref::CastOp::default(), memref::CastOp::state(memref::CastOpParts { source: a, source_ty: alloc_ty, dest: ty.clone() }, Vec::new(), None))
                }
            }
        };
        let source_ty = rw.ssa().value_type(input).clone();
        rw.create(memref::CopyOp::default(), memref::CopyOp::state(memref::CopyOpParts { source: input, target: alloc, source_ty, target_ty: ty }, Vec::new(), None));
        rw.replace_op(op, &[alloc]);
        true
    }
}

/// `DeallocOpConversion` (one memref, one condition, nothing retained)
pub struct DeallocOpConversion;

impl<'a, O: ToMemrefRegistry<'a>> Pattern<'a, O> for DeallocOpConversion {
    const NAME: &'static str = "DeallocOpConversion";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::DeallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let d = bufferization::DeallocOp::parts(rw.ssa(), op);
        let (&[m], &[cond], true) = (&d.memrefs[..], &d.conditions[..], d.retained.is_empty()) else { return false };
        let ty = rw.ssa().value_type(m).clone();
        rw.set_before(op);
        let (then_region, else_region) = (rw.modify(op, |s| s.create_region()), rw.modify(op, |s| s.create_region()));
        let parts = scf::IfParts { condition: cond, then_region, else_region, condition_ty: Type::int(1), results: Vec::new() };
        let i = rw.create(scf::If::default(), scf::If::state(parts, Vec::new(), None));
        let then = rw.ssa().regions(i)[0];
        let block = rw.create_block(then, &[]);
        rw.set_end(block);
        rw.create(memref::DeallocOp::default(), memref::DeallocOp::state(memref::DeallocOpParts { memref: m, memref_ty: ty }, Vec::new(), None));
        rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: Vec::new(), results_ty: Vec::new() }, Vec::new(), None));
        rw.erase_op(op);
        true
    }
}

/// `convert-bufferization-to-memref`, on any op: bufferization illegal
pub struct ConvertBufferizationToMemref;

impl<'a, O: ToMemrefRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertBufferizationToMemref {
    const NAME: &'static str = "convert-bufferization-to-memref";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (CloneOpConversion, (DeallocOpConversion, ()))> = Selection::all();
        apply_partial_conversion::<O, _, (), (InDialect<bufferization::BufferizationDialect<'a>>, ())>(ssa, op, &patterns)
    }
}
