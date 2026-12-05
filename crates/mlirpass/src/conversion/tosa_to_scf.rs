//! `tosa-to-scf` (upstream `TosaToSCF.cpp`): `tosa.cond_if` as `scf.if`, `tosa.while_loop` as
//! `scf.while` (their regions moved over, `tosa.yield` made `scf.yield` / `scf.condition`), and
//! `tosa.scatter` as two `scf.for` loops of tensor slices

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Dim, OpId, RegionId, Shaped, Type, ValueId, SSA};
use mlirformat::{arith, scf, tensor, tosa};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait TosaScfRegistry<'a>: mlirformat::Registry<'a> + Contains<tosa::IfOp<'a>> + Contains<tosa::WhileOp<'a>> + Contains<tosa::ScatterOp<'a>> + Contains<tosa::YieldOp<'a>> + Contains<scf::If<'a>> + Contains<scf::While<'a>> + Contains<scf::For<'a>> + Contains<scf::YieldOp<'a>> + Contains<scf::ConditionOp<'a>> + Contains<tensor::ExtractOp<'a>> + Contains<tensor::DimOp<'a>> + Contains<tensor::ExtractSliceOp<'a>> + Contains<tensor::InsertSliceOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::IndexCast<'a>> {}

impl<'a, O> TosaScfRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<tosa::IfOp<'a>> + Contains<tosa::WhileOp<'a>> + Contains<tosa::ScatterOp<'a>> + Contains<tosa::YieldOp<'a>> + Contains<scf::If<'a>> + Contains<scf::While<'a>> + Contains<scf::For<'a>> + Contains<scf::YieldOp<'a>> + Contains<scf::ConditionOp<'a>> + Contains<tensor::ExtractOp<'a>> + Contains<tensor::DimOp<'a>> + Contains<tensor::ExtractSliceOp<'a>> + Contains<tensor::InsertSliceOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::IndexCast<'a>> {}

fn ty<'a, O: TosaScfRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, v: ValueId) -> Type<'a> {
    rw.ssa().value_type(v).clone()
}

fn cidx<'a, O: TosaScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: i64) -> ValueId {
    rw.put(arith::Constant { value: Attribute::index(v) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None))
}

fn tensor_dim<'a, O: TosaScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, t: ValueId, d: i64) -> ValueId {
    let k = cidx(rw, d);
    let source_ty = ty(rw, t);
    rw.put(tensor::DimOp::default(), tensor::DimOp::state(tensor::DimOpParts { source: t, index: k, source_ty, index_ty: Type::Index, result: Type::Index }, Vec::new(), None))
}

fn extract<'a, O: TosaScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, t: ValueId, indices: &[ValueId]) -> ValueId {
    let tensor_ty = ty(rw, t);
    let result = tensor_ty.element_type().clone();
    rw.put(tensor::ExtractOp::default(), tensor::ExtractOp::state(tensor::ExtractOpParts { tensor: t, indices: indices.to_vec(), tensor_ty, indices_ty: Type::Index, result }, Vec::new(), None))
}

/// The `tosa.yield` ending `region`'s block an `scf.yield`, or (`cond`) an `scf.condition` of its
/// extracted `i1` passing the block's arguments on
fn retire_yield<'a, O: TosaScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, region: RegionId, cond: bool) {
    let Some(&head) = rw.ssa().blocks(region).first() else { return };
    let Some(y) = rw.ssa().last_op(head) else { return };
    let saved = rw.insertion();
    rw.set_before(y);
    let operands: Vec<ValueId> = rw.ssa().operands(y).to_vec();
    if cond {
        let c = extract(rw, operands[0], &[]);
        let args: Vec<ValueId> = rw.ssa().args(head).to_vec();
        let args_ty = args.iter().map(|a| ty(rw, *a)).collect();
        rw.create(scf::ConditionOp::default(), scf::ConditionOp::state(scf::ConditionOpParts { condition: c, args, condition_ty: Type::I1, args_ty }, Vec::new(), None));
    } else {
        let results_ty = operands.iter().map(|v| ty(rw, *v)).collect();
        rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: operands, results_ty }, Vec::new(), None));
    }
    rw.erase_op(y);
    if let Some(at) = saved {
        rw.set_insertion(at);
    }
}

/// `IfOpConverter`
pub struct IfOpConverter;

impl<'a, O: TosaScfRegistry<'a>> Pattern<'a, O> for IfOpConverter {
    const NAME: &'static str = "IfOpConverter";

    fn matches(op: &O) -> bool {
        Contains::<tosa::IfOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let p = tosa::IfOp::parts(rw.ssa(), op);
        rw.set_before(op);
        let c = extract(rw, p.condition, &[]);
        let (then_region, else_region) = (rw.modify(op, |s| s.create_region()), rw.modify(op, |s| s.create_region()));
        let parts = scf::IfParts { condition: c, then_region, else_region, condition_ty: Type::I1, results: p.output_list };
        let new = rw.create(scf::If::default(), scf::If::state(parts, Vec::new(), None));
        let dsts: Vec<RegionId> = rw.ssa().regions(new).to_vec();
        for (src, dst) in [p.then_graph, p.else_graph].into_iter().zip(dsts) {
            rw.inline_region(src, dst, 0);
            let Some(&head) = rw.ssa().blocks(dst).first() else { continue };
            let args: Vec<ValueId> = rw.ssa().args(head).to_vec();
            for (arg, v) in args.iter().zip(&p.input_list) {
                rw.replace_all_uses(*arg, *v);
            }
            for i in (0..args.len()).rev() {
                rw.modify(new, |s| s.erase_arg(head, i));
            }
            retire_yield(rw, dst, false);
        }
        let results: Vec<ValueId> = rw.ssa().results(new).to_vec();
        rw.replace_op(op, &results);
        true
    }
}

/// `WhileOpConverter`
pub struct WhileOpConverter;

impl<'a, O: TosaScfRegistry<'a>> Pattern<'a, O> for WhileOpConverter {
    const NAME: &'static str = "WhileOpConverter";

    fn matches(op: &O) -> bool {
        Contains::<tosa::WhileOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let p = tosa::WhileOp::parts(rw.ssa(), op);
        rw.set_before(op);
        let (before, after) = (rw.modify(op, |s| s.create_region()), rw.modify(op, |s| s.create_region()));
        let parts = scf::WhileParts { inits: p.input_list, before, after, inits_ty: p.input_list_ty, results: p.output_list };
        let new = rw.create(scf::While::default(), scf::While::state(parts, Vec::new(), None));
        let dsts: Vec<RegionId> = rw.ssa().regions(new).to_vec();
        for (k, (src, dst)) in [p.cond_graph, p.body_graph].into_iter().zip(dsts).enumerate() {
            rw.inline_region(src, dst, 0);
            retire_yield(rw, dst, k == 0);
        }
        let results: Vec<ValueId> = rw.ssa().results(new).to_vec();
        rw.replace_op(op, &results);
        true
    }
}

/// `scf.for lb to ub step step iter_args(inits)` built at the insertion point, `body` building
/// its body of the induction variable and the iteration arguments (giving what it yields)
fn build_for<'a, O: TosaScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, anchor: OpId, lb: ValueId, ub: ValueId, step: ValueId, inits: &[ValueId], body: impl FnOnce(&mut Rewriter<'_, 'a, O>, ValueId, &[ValueId]) -> Vec<ValueId>) -> OpId {
    let results: Vec<Type<'a>> = inits.iter().map(|v| ty(rw, *v)).collect();
    let region = rw.modify(anchor, |s| s.create_region());
    let parts = scf::ForParts { lower_bound: lb, upper_bound: ub, step, init_args: inits.to_vec(), region, lower_bound_ty: Type::Index, results: results.clone() };
    let op = rw.create(scf::For::default(), scf::For::state(parts, Vec::new(), None));
    let r = rw.ssa().regions(op)[0];
    let mut args = vec![Type::Index];
    args.extend(results);
    let blk = rw.create_block(r, &args);
    let saved = rw.insertion();
    rw.set_end(blk);
    let a: Vec<ValueId> = rw.ssa().args(blk).to_vec();
    let y = body(rw, a[0], &a[1..]);
    let results_ty = y.iter().map(|v| ty(rw, *v)).collect();
    rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: y, results_ty }, Vec::new(), None));
    if let Some(at) = saved {
        rw.set_insertion(at);
    }
    op
}

/// `ScatterOpConverter`: each `[n, w]` of the indices a slice of the input inserted at its row
pub struct ScatterOpConverter;

impl<'a, O: TosaScfRegistry<'a>> Pattern<'a, O> for ScatterOpConverter {
    const NAME: &'static str = "ScatterOpConverter";

    fn matches(op: &O) -> bool {
        Contains::<tosa::ScatterOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let p = tosa::ScatterOp::parts(rw.ssa(), op);
        let (values_in, indices, input) = (p.values_in, p.indices, p.input);
        if [&p.values_in_ty, &p.indices_ty, &p.input_ty].iter().any(|t| t.shape().is_none()) {
            return false;
        }
        let Type::Shaped(s) = &p.input_ty else { return false };
        let slice_ty = Type::Shaped(Box::new(Shaped { shape: Some(vec![Dim::Dynamic; 3]), ..*s.clone() }));
        let in_ty = p.input_ty.clone();
        rw.set_before(op);
        let [n, w, c] = [0, 1, 2].map(|d| tensor_dim(rw, input, d));
        let (zero, one) = (cidx(rw, 0), cidx(rw, 1));
        let dyn3 = || Attribute::dense_i64(&[Dim::DYNAMIC; 3]);
        let lp = build_for(rw, op, zero, n, one, &[values_in], |rw, i, acc| {
            let inner = build_for(rw, op, zero, w, one, acc, |rw, j, acc| {
                let index = extract(rw, indices, &[i, j]);
                let cast = rw.put(arith::IndexCast::default(), arith::IndexCast::state(arith::IndexCastParts { input: index, in_ty: Type::int(32), out: Type::Index }, Vec::new(), None));
                let parts = tensor::ExtractSliceOpParts { source: input, offsets: vec![i, j, zero], sizes: vec![one, one, c], strides: vec![one, one, one], source_ty: in_ty.clone(), offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: slice_ty.clone() };
                let slice = rw.put(tensor::ExtractSliceOp { static_offsets: dyn3(), static_sizes: dyn3(), static_strides: dyn3() }, tensor::ExtractSliceOp::state(parts, Vec::new(), None));
                let acc_ty = ty(rw, acc[0]);
                let parts = tensor::InsertSliceOpParts { source: slice, dest: acc[0], offsets: vec![i, cast, zero], sizes: vec![one, one, c], strides: vec![one, one, one], source_ty: slice_ty.clone(), offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: acc_ty };
                vec![rw.put(tensor::InsertSliceOp { static_offsets: dyn3(), static_sizes: dyn3(), static_strides: dyn3() }, tensor::InsertSliceOp::state(parts, Vec::new(), None))]
            });
            rw.ssa().results(inner).to_vec()
        });
        let results: Vec<ValueId> = rw.ssa().results(lp).to_vec();
        rw.replace_op(op, &results);
        true
    }
}

/// `tosa-to-scf`, on a `func.func`: `tosa.cond_if`, `tosa.while_loop` and `tosa.scatter` illegal
pub struct TosaToScf;

impl<'a, O: TosaScfRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for TosaToScf {
    const NAME: &'static str = "tosa-to-scf";
    const ANCHOR: Option<&'static str> = Some("func.func");

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let patterns: Selection<'a, O, (IfOpConverter, (WhileOpConverter, (ScatterOpConverter, ())))> = Selection::all();
        apply_partial_conversion::<O, _, (), (IsOp<tosa::IfOp<'a>>, (IsOp<tosa::ScatterOp<'a>>, (IsOp<tosa::WhileOp<'a>>, ())))>(ssa, op, &patterns)
    }
}
