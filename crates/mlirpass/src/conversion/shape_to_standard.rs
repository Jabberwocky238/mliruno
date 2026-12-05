//! `convert-shape-to-std` (upstream `ShapeToStandard.cpp`): shape ops on extent tensors and
//! indices as arith, scf and tensor ops; those of `!shape.shape` / `!shape.size` (which may hold
//! an error) stay
//!
//! A converted op's results are replaced in place by values of the lowered types; the ops using
//! them are converted after (the driver goes in pre-order), so a pattern sees the new operands.

use core::marker::PhantomData;

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Const, Contains, Dim, Mapping, OpId, ShapedKind, Type, ValueId, SSA};
use mlirformat::{arith, scf, shape, tensor};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

const EQ: i64 = 0;
const SLT: i64 = 2;
const ULT: i64 = 6;

/// The ops the patterns look at or make
pub trait ShapeStdRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<shape::AnyOp<'a>> + Contains<shape::AddOp<'a>> + Contains<shape::MulOp<'a>> + Contains<shape::BroadcastOp<'a>> + Contains<shape::ConstShapeOp<'a>> + Contains<shape::ConstSizeOp<'a>> + Contains<shape::IsBroadcastableOp<'a>> + Contains<shape::DimOp<'a>> + Contains<shape::GetExtentOp<'a>> + Contains<shape::RankOp<'a>> + Contains<shape::ReduceOp<'a>> + Contains<shape::ShapeEqOp<'a>> + Contains<shape::ShapeOfOp<'a>> + Contains<shape::SplitAtOp<'a>> + Contains<shape::ToExtentTensorOp<'a>> + Contains<shape::CstrBroadcastableOp<'a>> + Contains<shape::CstrEqOp<'a>> + Contains<shape::CstrRequireOp<'a>>
    + Contains<arith::Constant<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::SubI<'a>> + Contains<arith::MulI<'a>> + Contains<arith::MaxUI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::Select<'a>>
    + Contains<scf::If<'a>> + Contains<scf::For<'a>> + Contains<scf::YieldOp<'a>>
    + Contains<tensor::GenerateOp<'a>> + Contains<tensor::YieldOp<'a>> + Contains<tensor::ExtractOp<'a>> + Contains<tensor::DimOp<'a>> + Contains<tensor::CastOp<'a>> + Contains<tensor::FromElementsOp<'a>> + Contains<tensor::RankOp<'a>> + Contains<tensor::ExtractSliceOp<'a>>
{
}

impl<'a, O> ShapeStdRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<shape::AnyOp<'a>> + Contains<shape::AddOp<'a>> + Contains<shape::MulOp<'a>> + Contains<shape::BroadcastOp<'a>> + Contains<shape::ConstShapeOp<'a>> + Contains<shape::ConstSizeOp<'a>> + Contains<shape::IsBroadcastableOp<'a>> + Contains<shape::DimOp<'a>> + Contains<shape::GetExtentOp<'a>> + Contains<shape::RankOp<'a>> + Contains<shape::ReduceOp<'a>> + Contains<shape::ShapeEqOp<'a>> + Contains<shape::ShapeOfOp<'a>> + Contains<shape::SplitAtOp<'a>> + Contains<shape::ToExtentTensorOp<'a>> + Contains<shape::CstrBroadcastableOp<'a>> + Contains<shape::CstrEqOp<'a>> + Contains<shape::CstrRequireOp<'a>>
        + Contains<arith::Constant<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::SubI<'a>> + Contains<arith::MulI<'a>> + Contains<arith::MaxUI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::Select<'a>>
        + Contains<scf::If<'a>> + Contains<scf::For<'a>> + Contains<scf::YieldOp<'a>>
        + Contains<tensor::GenerateOp<'a>> + Contains<tensor::YieldOp<'a>> + Contains<tensor::ExtractOp<'a>> + Contains<tensor::DimOp<'a>> + Contains<tensor::CastOp<'a>> + Contains<tensor::FromElementsOp<'a>> + Contains<tensor::RankOp<'a>> + Contains<tensor::ExtractSliceOp<'a>>
{
}

fn is(t: &Type<'_>, name: &str) -> bool {
    matches!(t, Type::Extended(e) if e.name == name)
}

fn extent_tensor<'a>() -> Type<'a> {
    Type::tensor(&[Dim::DYNAMIC], Type::Index)
}

/// What the lowerings build with, at the rewriter's insertion point
pub struct B<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: ShapeStdRegistry<'a>> B<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn result_ty(&self, op: OpId) -> Type<'a> {
        self.ty(self.rw.ssa().result(op, 0))
    }

    fn operand(&self, op: OpId, i: usize) -> ValueId {
        self.rw.ssa().operand(op, i)
    }

    fn operands(&self, op: OpId) -> Vec<ValueId> {
        self.rw.ssa().operands(op).to_vec()
    }

    fn cidx(&mut self, v: i64) -> ValueId {
        self.rw.put(arith::Constant { value: Attribute::index(v) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None))
    }

    fn boolean(&mut self, v: bool) -> ValueId {
        self.rw.put(arith::Constant { value: Attribute::Bool(v) }, arith::Constant::state(arith::ConstantParts { result: Type::int(1) }, Vec::new(), None))
    }

    fn cmpi(&mut self, pred: i64, a: ValueId, b: ValueId) -> ValueId {
        let mut c = arith::CmpI::default();
        // the predicate's enum is not exported: set as the property it reads from
        let _ = mlirformat::Op::set_prop(&mut c, "predicate", Some(Attribute::i64(pred)));
        let ty = self.ty(a);
        self.rw.put(c, arith::CmpI::state(arith::CmpIParts { lhs: a, rhs: b, ty, result: Type::int(1) }, Vec::new(), None))
    }

    fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::SubI::default(), arith::SubI::state(arith::SubIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn addi(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn maxui(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::MaxUI::default(), arith::MaxUI::state(arith::MaxUIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn and(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn or(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::OrI::default(), arith::OrI::state(arith::OrIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn select(&mut self, c: ValueId, a: ValueId, b: ValueId) -> ValueId {
        let (condition_ty, result) = (self.ty(c), self.ty(a));
        self.rw.put(arith::Select::default(), arith::Select::state(arith::SelectParts { condition: c, true_value: a, false_value: b, condition_ty, result }, Vec::new(), None))
    }

    fn extract(&mut self, t: ValueId, i: ValueId) -> ValueId {
        let tensor_ty = self.ty(t);
        self.rw.put(tensor::ExtractOp::default(), tensor::ExtractOp::state(tensor::ExtractOpParts { tensor: t, indices: vec![i], tensor_ty, indices_ty: Type::Index, result: Type::Index }, Vec::new(), None))
    }

    fn dim(&mut self, t: ValueId, i: ValueId) -> ValueId {
        let source_ty = self.ty(t);
        self.rw.put(tensor::DimOp::default(), tensor::DimOp::state(tensor::DimOpParts { source: t, index: i, source_ty, index_ty: Type::Index, result: Type::Index }, Vec::new(), None))
    }

    fn cast(&mut self, v: ValueId, dest: Type<'a>) -> ValueId {
        let source_ty = self.ty(v);
        self.rw.put(tensor::CastOp::default(), tensor::CastOp::state(tensor::CastOpParts { source: v, source_ty, dest }, Vec::new(), None))
    }

    fn from_elements(&mut self, elements: Vec<ValueId>, result: Type<'a>) -> ValueId {
        let elements_ty = elements.iter().map(|v| self.ty(*v)).collect();
        self.rw.put(tensor::FromElementsOp::default(), tensor::FromElementsOp::state(tensor::FromElementsOpParts { elements, elements_ty, result }, Vec::new(), None))
    }

    fn scf_yield(&mut self, vals: &[ValueId]) {
        let results_ty = vals.iter().map(|v| self.ty(*v)).collect();
        self.rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: vals.to_vec(), results_ty }, Vec::new(), None));
    }

    fn region(&mut self, anchor: OpId) -> mlircontext::RegionId {
        self.rw.modify(anchor, |s| s.create_region())
    }

    /// `scf.for %iv = lb to ub step step iter_args(inits)`, its body what `body` builds of the
    /// induction variable and the iteration arguments (it gives what the body yields)
    fn scf_for(&mut self, anchor: OpId, lb: ValueId, ub: ValueId, step: ValueId, inits: &[ValueId], body: impl FnOnce(&mut Self, ValueId, &[ValueId]) -> Vec<ValueId>) -> OpId {
        let results: Vec<Type<'a>> = inits.iter().map(|v| self.ty(*v)).collect();
        let region = self.region(anchor);
        let parts = scf::ForParts { lower_bound: lb, upper_bound: ub, step, init_args: inits.to_vec(), region, lower_bound_ty: Type::Index, results: results.clone() };
        let op = self.rw.create(scf::For::default(), scf::For::state(parts, Vec::new(), None));
        let r = self.rw.ssa().regions(op)[0];
        let mut args = vec![Type::Index];
        args.extend(results);
        let blk = self.rw.create_block(r, &args);
        let saved = self.rw.insertion();
        self.rw.set_end(blk);
        let a: Vec<ValueId> = self.rw.ssa().args(blk).to_vec();
        let y = body(self, a[0], &a[1..]);
        self.scf_yield(&y);
        if let Some(at) = saved {
            self.rw.set_insertion(at);
        }
        op
    }

    /// `scf.if %cond -> (types)`, its branches what `then` and `other` build (each gives what
    /// it yields)
    fn scf_if(&mut self, anchor: OpId, cond: ValueId, types: &[Type<'a>], then: impl FnOnce(&mut Self) -> Option<ValueId>, other: impl FnOnce(&mut Self) -> Option<ValueId>) -> OpId {
        let (then_region, else_region) = (self.region(anchor), self.region(anchor));
        let parts = scf::IfParts { condition: cond, then_region, else_region, condition_ty: Type::int(1), results: types.to_vec() };
        let op = self.rw.create(scf::If::default(), scf::If::state(parts, Vec::new(), None));
        let rs: Vec<_> = self.rw.ssa().regions(op).to_vec();
        let saved = self.rw.insertion();
        let tb = self.rw.create_block(rs[0], &[]);
        self.rw.set_end(tb);
        let v = then(self);
        self.scf_yield(&v.into_iter().collect::<Vec<_>>());
        let eb = self.rw.create_block(rs[1], &[]);
        self.rw.set_end(eb);
        let v = other(self);
        self.scf_yield(&v.into_iter().collect::<Vec<_>>());
        if let Some(at) = saved {
            self.rw.set_insertion(at);
        }
        op
    }

    /// `tensor.generate %extent { ^bb0(%i: index): .. tensor.yield %d }` of an extent tensor,
    /// `d` what `body` builds of the index
    fn generate(&mut self, anchor: OpId, extent: ValueId, body: impl FnOnce(&mut Self, ValueId) -> ValueId) -> ValueId {
        let region = self.region(anchor);
        let parts = tensor::GenerateOpParts { dynamic_extents: vec![extent], body: region, dynamic_extents_ty: Type::Index, result: extent_tensor() };
        let op = self.rw.create(tensor::GenerateOp::default(), tensor::GenerateOp::state(parts, Vec::new(), None));
        let r = self.rw.ssa().regions(op)[0];
        let blk = self.rw.create_block(r, &[Type::Index]);
        let saved = self.rw.insertion();
        self.rw.set_end(blk);
        let i = self.rw.ssa().args(blk)[0];
        let d = body(self, i);
        let value_ty = self.ty(d);
        self.rw.create(tensor::YieldOp::default(), tensor::YieldOp::state(tensor::YieldOpParts { value: d, value_ty }, Vec::new(), None));
        if let Some(at) = saved {
            self.rw.set_insertion(at);
        }
        self.rw.ssa().result(op, 0)
    }

    /// The ranks of `shapes`, their maximum and how much each falls short of it
    fn ranks(&mut self, shapes: &[ValueId], zero: ValueId) -> (ValueId, Vec<ValueId>) {
        let ranks: Vec<ValueId> = shapes.iter().map(|s| self.dim(*s, zero)).collect();
        let mut max = ranks[0];
        for r in &ranks[1..] {
            max = self.maxui(*r, max);
        }
        let diffs = ranks.iter().map(|r| self.sub(max, *r)).collect();
        (max, diffs)
    }

    /// The broadcast extent `d` of `shapes` (aligned right by `diffs`)
    fn broadcasted_dim(&mut self, anchor: OpId, shapes: &[ValueId], diffs: &[ValueId], d: ValueId) -> ValueId {
        let one = self.cidx(1);
        let mut dim = one;
        for (s, diff) in shapes.iter().zip(diffs) {
            let oob = self.cmpi(ULT, d, *diff);
            let prev = dim;
            let op = self.scf_if(anchor, oob, &[Type::Index], |_| Some(prev), |b| {
                let ld = b.sub(d, *diff);
                let e = b.extract(*s, ld);
                let is_one = b.cmpi(EQ, e, one);
                Some(b.select(is_one, prev, e))
            });
            dim = self.rw.ssa().result(op, 0);
        }
        dim
    }
}

/// A shape op's lowering: false where it does not apply (the op stays)
pub trait Lowering {
    const NAME: &'static str;
    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool;
}

impl Lowering for shape::AnyOp<'_> {
    const NAME: &'static str = "AnyOpConversion";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let v = b.operand(op, 0);
        b.rw.replace_op(op, &[v]);
        true
    }
}

impl Lowering for shape::AddOp<'_> {
    const NAME: &'static str = "BinaryOpConversion<AddOp>";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let rt = b.result_ty(op);
        if is(&rt, "shape.size") {
            return false;
        }
        let (l, r) = (b.operand(op, 0), b.operand(op, 1));
        b.rw.replace_with(op, arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: l, rhs: r, result: rt }, Vec::new(), None));
        true
    }
}

impl Lowering for shape::MulOp<'_> {
    const NAME: &'static str = "BinaryOpConversion<MulOp>";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let rt = b.result_ty(op);
        if is(&rt, "shape.size") {
            return false;
        }
        let (l, r) = (b.operand(op, 0), b.operand(op, 1));
        b.rw.replace_with(op, arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs: l, rhs: r, result: rt }, Vec::new(), None));
        true
    }
}

impl Lowering for shape::BroadcastOp<'_> {
    const NAME: &'static str = "BroadcastOpConverter";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let rt = b.result_ty(op);
        if is(&rt, "shape.shape") {
            return false;
        }
        let shapes = b.operands(op);
        let zero = b.cidx(0);
        let (max, diffs) = b.ranks(&shapes, zero);
        let mut r = b.generate(op, max, |b, i| b.broadcasted_dim(op, &shapes, &diffs, i));
        if rt != extent_tensor() {
            r = b.cast(r, rt);
        }
        b.rw.replace_op(op, &[r]);
        true
    }
}

impl Lowering for shape::ConstShapeOp<'_> {
    const NAME: &'static str = "ConstShapeOpConverter";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let rt = b.result_ty(op);
        if is(&rt, "shape.shape") {
            return false;
        }
        let Some(c) = b.rw.ssa().get::<shape::ConstShapeOp<'a>>(op).and_then(|s| Const::try_from(&s.shape).ok()) else { return false };
        let n = c.ty.element_count().unwrap_or(0);
        let ext: Vec<ValueId> = (0..n).map(|i| b.cidx(c.at(i).int().map_or(0, |x| x.unsigned() as i64))).collect();
        let t = Type::tensor(&[n as i64], Type::Index);
        let fe = b.from_elements(ext, t.clone());
        let v = b.cast(fe, t);
        b.rw.replace_op(op, &[v]);
        true
    }
}

impl Lowering for shape::ConstSizeOp<'_> {
    const NAME: &'static str = "ConstSizeOpConversion";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let Some(v) = b.rw.ssa().get::<shape::ConstSizeOp<'a>>(op).and_then(|s| Const::try_from(&s.value).ok()).and_then(|c| c.at(0).int()) else { return false };
        let c = b.cidx(v.signed() as i64);
        b.rw.replace_op(op, &[c]);
        true
    }
}

impl Lowering for shape::IsBroadcastableOp<'_> {
    const NAME: &'static str = "IsBroadcastableOpConverter";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let shapes = b.operands(op);
        if shapes.iter().any(|v| is(&b.ty(*v), "shape.shape")) {
            return false;
        }
        let zero = b.cidx(0);
        let one = b.cidx(1);
        let (max, diffs) = b.ranks(&shapes, zero);
        let t = b.boolean(true);
        let f = b.scf_for(op, zero, max, one, &[t], |b, iv, args| {
            let bd = b.broadcasted_dim(op, &shapes, &diffs, iv);
            let mut ok = args[0];
            for (s, diff) in shapes.iter().zip(&diffs) {
                let oob = b.cmpi(ULT, iv, *diff);
                let prev = ok;
                let i = b.scf_if(op, oob, &[Type::int(1)], |_| Some(prev), |b| {
                    let od = b.sub(iv, *diff);
                    let e = b.extract(*s, od);
                    let eq1 = b.cmpi(EQ, e, one);
                    let eqb = b.cmpi(EQ, e, bd);
                    let or = b.or(eq1, eqb);
                    Some(b.and(prev, or))
                });
                ok = b.rw.ssa().result(i, 0);
            }
            vec![ok]
        });
        let r = b.rw.ssa().result(f, 0);
        b.rw.replace_op(op, &[r]);
        true
    }
}

impl Lowering for shape::DimOp<'_> {
    const NAME: &'static str = "DimOpConverter";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let (v, i) = (b.operand(op, 0), b.operand(op, 1));
        let rt = b.result_ty(op);
        let vt = b.ty(v);
        let st = match &vt {
            t if t.shape().is_some() => Type::tensor(&[t.dims().unwrap_or_default().len() as i64], Type::Index),
            Type::Shaped(_) => extent_tensor(),
            _ => Type::Extended(alloc::boxed::Box::new(mlircontext::Extended { name: "shape.shape".into(), body: None, params: Vec::new() })),
        };
        let s = b.rw.put(shape::ShapeOfOp::default(), shape::ShapeOfOp::state(shape::ShapeOfOpParts { arg: v, arg_ty: vt, result: st.clone() }, Vec::new(), None));
        let dim_ty = b.ty(i);
        b.rw.replace_with(op, shape::GetExtentOp::default(), shape::GetExtentOp::state(shape::GetExtentOpParts { shape: s, dim: i, shape_ty: st, dim_ty, extent: rt }, Vec::new(), None));
        true
    }
}

impl Lowering for shape::GetExtentOp<'_> {
    const NAME: &'static str = "GetExtentOpConverter";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        if is(&b.result_ty(op), "shape.size") {
            return false;
        }
        let (s, i) = (b.operand(op, 0), b.operand(op, 1));
        let ssa = b.rw.ssa();
        if let Some(d) = ssa.defining_op(s).filter(|d| ssa.is::<shape::ShapeOfOp<'a>>(*d)) {
            let arg = ssa.operand(d, 0);
            if matches!(ssa.value_type(arg), Type::Shaped(_)) {
                let v = b.dim(arg, i);
                b.rw.replace_op(op, &[v]);
                return true;
            }
        }
        let v = b.extract(s, i);
        b.rw.replace_op(op, &[v]);
        true
    }
}

impl Lowering for shape::RankOp<'_> {
    const NAME: &'static str = "RankOpConverter";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        if is(&b.result_ty(op), "shape.size") {
            return false;
        }
        let s = b.operand(op, 0);
        let z = b.cidx(0);
        let v = b.dim(s, z);
        b.rw.replace_op(op, &[v]);
        true
    }
}

impl Lowering for shape::ReduceOp<'_> {
    const NAME: &'static str = "ReduceOpConverter";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let shape_v = b.operand(op, 0);
        if is(&b.ty(shape_v), "shape.shape") {
            return false;
        }
        let ssa = b.rw.ssa();
        let inits = ssa.operands(op)[1..].to_vec();
        let Some(&block) = ssa.regions(op).first().and_then(|r| ssa.blocks(*r).first()) else { return false };
        let bargs: Vec<ValueId> = ssa.args(block).to_vec();
        let bops: Vec<OpId> = ssa.block_ops(block).collect();
        let Some((&term, rest)) = bops.split_last() else { return false };
        let yielded: Vec<ValueId> = ssa.operands(term).to_vec();
        let zero = b.cidx(0);
        let one = b.cidx(1);
        let rank = b.dim(shape_v, zero);
        let f = b.scf_for(op, zero, rank, one, &inits, |b, iv, args| {
            let e = b.extract(shape_v, iv);
            let mut map = Mapping::default();
            let mut mapped = vec![iv, e];
            mapped.extend(args);
            for (a, m) in bargs.iter().zip(mapped) {
                map.map_value(*a, m);
            }
            for n in rest {
                b.rw.clone_op(*n, &mut map);
            }
            yielded.iter().map(|v| map.value(*v)).collect()
        });
        let r: Vec<ValueId> = b.rw.ssa().results(f).to_vec();
        b.rw.replace_op(op, &r);
        true
    }
}

impl Lowering for shape::ShapeEqOp<'_> {
    const NAME: &'static str = "ShapeEqOpConverter";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let shapes = b.operands(op);
        if shapes.iter().any(|v| is(&b.ty(*v), "shape.shape")) {
            return false;
        }
        if shapes.len() <= 1 {
            let t = b.boolean(true);
            b.rw.replace_op(op, &[t]);
            return true;
        }
        let zero = b.cidx(0);
        let first = shapes[0];
        let frank = b.dim(first, zero);
        let mut result: Option<ValueId> = None;
        for &s in &shapes[1..] {
            let rank = b.dim(s, zero);
            let eq = b.cmpi(EQ, frank, rank);
            let same = b.scf_if(
                op,
                eq,
                &[Type::int(1)],
                |b| {
                    let one = b.cidx(1);
                    let init = b.boolean(true);
                    let l = b.scf_for(op, zero, frank, one, &[init], |b, iv, a| {
                        let le = b.extract(first, iv);
                        let re = b.extract(s, iv);
                        let e = b.cmpi(EQ, le, re);
                        vec![b.and(a[0], e)]
                    });
                    Some(b.rw.ssa().result(l, 0))
                },
                |b| Some(b.boolean(false)),
            );
            let sv = b.rw.ssa().result(same, 0);
            result = Some(match result {
                None => sv,
                Some(r) => b.and(r, sv),
            });
        }
        let Some(r) = result else { return false };
        b.rw.replace_op(op, &[r]);
        true
    }
}

impl Lowering for shape::ShapeOfOp<'_> {
    const NAME: &'static str = "ShapeOfOpConversion";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let rt = b.result_ty(op);
        if is(&rt, "shape.shape") {
            return false;
        }
        let t = b.operand(op, 0);
        let tt = b.ty(t);
        let ranked_tensor = tt.shape().is_some() && matches!(&tt, Type::Shaped(s) if s.kind == ShapedKind::Tensor);
        if ranked_tensor {
            let dims = tt.dims().unwrap_or_default();
            let ext: Vec<ValueId> = dims
                .iter()
                .enumerate()
                .map(|(i, d)| {
                    if *d == Dim::DYNAMIC {
                        let k = b.cidx(i as i64);
                        b.dim(t, k)
                    } else {
                        b.cidx(*d)
                    }
                })
                .collect();
            let fe = b.from_elements(ext, Type::tensor(&[dims.len() as i64], Type::Index));
            let v = b.cast(fe, rt);
            b.rw.replace_op(op, &[v]);
            return true;
        }
        let tensor_ty = b.ty(t);
        let rank = b.rw.put(tensor::RankOp::default(), tensor::RankOp::state(tensor::RankOpParts { tensor: t, tensor_ty, result: Type::Index }, Vec::new(), None));
        let r = b.generate(op, rank, |b, i| b.dim(t, i));
        b.rw.replace_op(op, &[r]);
        true
    }
}

impl Lowering for shape::SplitAtOp<'_> {
    const NAME: &'static str = "SplitAtOpConversion";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let ssa = b.rw.ssa();
        let vals = [ssa.operand(op, 0), ssa.result(op, 0), ssa.result(op, 1)];
        if vals.iter().any(|v| is(ssa.value_type(*v), "shape.shape")) {
            return false;
        }
        let (operand, index) = (b.operand(op, 0), b.operand(op, 1));
        let zero = b.cidx(0);
        let rank = b.dim(operand, zero);
        let add = b.addi(index, rank);
        let neg = b.cmpi(SLT, index, zero);
        let idx = b.select(neg, add, index);
        let one = b.cidx(1);
        let slice = |b: &mut B<'_, '_, 'a, O>, off: ValueId, size: ValueId| {
            let dynamic = || Attribute::dense_i64(&[Dim::DYNAMIC]);
            let source_ty = b.ty(operand);
            let parts = tensor::ExtractSliceOpParts { source: operand, offsets: vec![off], sizes: vec![size], strides: vec![one], source_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: extent_tensor() };
            b.rw.put(tensor::ExtractSliceOp { static_offsets: dynamic(), static_sizes: dynamic(), static_strides: dynamic() }, tensor::ExtractSliceOp::state(parts, Vec::new(), None))
        };
        let head = slice(b, zero, idx);
        let ts = b.sub(rank, idx);
        let tail = slice(b, idx, ts);
        b.rw.replace_op(op, &[head, tail]);
        true
    }
}

impl Lowering for shape::ToExtentTensorOp<'_> {
    const NAME: &'static str = "ToExtentTensorOpConversion";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let input = b.operand(op, 0);
        let t = b.ty(input);
        if t.shape().is_none() || !matches!(&t, Type::Shaped(s) if s.kind == ShapedKind::Tensor) {
            return false;
        }
        let rt = b.result_ty(op);
        let v = b.cast(input, rt);
        b.rw.replace_op(op, &[v]);
        true
    }
}

/// The constraint `op` replaced by a `shape.cstr_require` of `check`
fn require<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId, check: ValueId, msg: &'static str) -> bool {
    let wt = b.result_ty(op);
    let parts = shape::CstrRequireOpParts { pred: check, pred_ty: Type::I1, result: wt };
    b.rw.replace_with(op, shape::CstrRequireOp { msg: Attribute::Str { lit: msg.into(), ty: None } }, shape::CstrRequireOp::state(parts, Vec::new(), None));
    true
}

impl Lowering for shape::CstrBroadcastableOp<'_> {
    const NAME: &'static str = "CstrBroadcastableToRequire";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let shapes = b.operands(op);
        let shapes_ty = shapes.iter().map(|v| b.ty(*v)).collect();
        let check = b.rw.put(shape::IsBroadcastableOp::default(), shape::IsBroadcastableOp::state(shape::IsBroadcastableOpParts { shapes, shapes_ty, result: Type::int(1) }, Vec::new(), None));
        require(b, op, check, "required broadcastable shapes")
    }
}

impl Lowering for shape::CstrEqOp<'_> {
    const NAME: &'static str = "CstrEqToRequire";

    fn lower<'a, O: ShapeStdRegistry<'a>>(b: &mut B<'_, '_, 'a, O>, op: OpId) -> bool {
        let shapes = b.operands(op);
        let shapes_ty = shapes.iter().map(|v| b.ty(*v)).collect();
        let check = b.rw.put(shape::ShapeEqOp::default(), shape::ShapeEqOp::state(shape::ShapeEqOpParts { shapes, shapes_ty, result: Type::int(1) }, Vec::new(), None));
        require(b, op, check, "required equal shapes")
    }
}

/// The pattern of op `T`
pub struct ToStandard<T>(PhantomData<T>);

impl<'a, O: ShapeStdRegistry<'a> + Contains<T>, T: Lowering> Pattern<'a, O> for ToStandard<T> {
    const NAME: &'static str = T::NAME;

    fn matches(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        rw.set_before(op);
        T::lower(&mut B { rw }, op)
    }
}

/// Every pattern of the conversion
pub type ShapeToStandardPatterns<'a> = (ToStandard<shape::AnyOp<'a>>, (ToStandard<shape::AddOp<'a>>, (ToStandard<shape::MulOp<'a>>, (ToStandard<shape::BroadcastOp<'a>>, (ToStandard<shape::ConstShapeOp<'a>>, (ToStandard<shape::ConstSizeOp<'a>>, (ToStandard<shape::IsBroadcastableOp<'a>>, (ToStandard<shape::DimOp<'a>>, (ToStandard<shape::GetExtentOp<'a>>, (ToStandard<shape::RankOp<'a>>, (ToStandard<shape::ReduceOp<'a>>, (ToStandard<shape::ShapeEqOp<'a>>, (ToStandard<shape::ShapeOfOp<'a>>, (ToStandard<shape::SplitAtOp<'a>>, (ToStandard<shape::ToExtentTensorOp<'a>>, (ToStandard<shape::CstrBroadcastableOp<'a>>, (ToStandard<shape::CstrEqOp<'a>>, ())))))))))))))))));

/// `convert-shape-to-std`, on a `builtin.module`: arith, scf, tensor, `shape.cstr_require` legal;
/// nothing illegal (an op it cannot lower stays)
pub struct ConvertShapeToStd;

impl<'a, O: ShapeStdRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertShapeToStd {
    const NAME: &'static str = "convert-shape-to-std";
    const ANCHOR: Option<&'static str> = Some("builtin.module");

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let patterns: Selection<'a, O, ShapeToStandardPatterns<'a>> = Selection::all();
        apply_partial_conversion::<O, _, (IsOp<shape::AnyOp<'a>>, (IsOp<shape::AddOp<'a>>, (IsOp<shape::MulOp<'a>>, (IsOp<shape::BroadcastOp<'a>>, (IsOp<shape::ConstShapeOp<'a>>, (IsOp<shape::ConstSizeOp<'a>>, (IsOp<shape::IsBroadcastableOp<'a>>, (IsOp<shape::DimOp<'a>>, (IsOp<shape::GetExtentOp<'a>>, (IsOp<shape::RankOp<'a>>, (IsOp<shape::ReduceOp<'a>>, (IsOp<shape::ShapeEqOp<'a>>, (IsOp<shape::ShapeOfOp<'a>>, (IsOp<shape::SplitAtOp<'a>>, (IsOp<shape::ToExtentTensorOp<'a>>, (IsOp<shape::CstrBroadcastableOp<'a>>, (IsOp<shape::CstrEqOp<'a>>, ()))))))))))))))))), ()>(ssa, op, &patterns)
    }
}
