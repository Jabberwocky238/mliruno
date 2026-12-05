use alloc::vec;
use alloc::vec::Vec;
use mlirformat::{scf, scf_hand};

use crate::patterns;
use mlirformat::{Attribute, Dim, Type, arith};

use crate::{ConversionRewriter, OpId, ValueId};
use mlirformat::{shape, tensor};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct ShapeToStd;

#[patterns]
impl ShapeToStd {
    fn scf_yield(cr: &mut Cr<'_, '_, '_>, v: &[ValueId]) {
        let t = cr.rw.body.types(v);
        cr.rw.emit(scf::YieldOp { results: v.to_vec(), results_ty: t, ..Default::default() });
    }

    fn tensor_yield(cr: &mut Cr<'_, '_, '_>, v: ValueId) {
        let t = cr.ty(v);
        cr.rw.emit(tensor::YieldOp { value: v, value_ty: t, ..Default::default() });
    }

    /// `op` (its regions new and empty) put at the insertion point, each region given a block of
    /// the arguments `blocks` says, which `fill` fills
    fn with_body<'a>(cr: &mut Cr<'_, 'a, '_>, op: alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>, blocks: &[Vec<Type<'a>>], fill: &mut dyn FnMut(&mut Cr<'_, 'a, '_>, usize, &[ValueId])) -> OpId {
        let op = cr.rw.body.create_op(op);
        let mut made = Vec::new();
        for args in blocks {
            let r = cr.rw.body.add_region(op);
            let a: Vec<_> = args.iter().map(|t| (t.clone(), None)).collect();
            made.push(cr.rw.body.add_block(r, &a));
        }
        let saved = cr.rw.ip;
        for (k, blk) in made.into_iter().enumerate() {
            cr.rw.set_end(blk);
            let args = cr.rw.body[blk].args.clone();
            fill(cr, k, &args);
        }
        cr.rw.ip = saved;
        cr.rw.insert(op)
    }

    fn scf_for<'a>(cr: &mut Cr<'_, 'a, '_>, lb: ValueId, ub: ValueId, step: ValueId, inits: &[ValueId], body: &mut dyn FnMut(&mut Cr<'_, 'a, '_>, ValueId, &[ValueId]) -> Vec<ValueId>) -> OpId {
        let types = cr.rw.body.types(inits);
        let mut args = vec![Type::Index];
        args.extend(types.clone());
        let region = cr.rw.new_region();
        let op = scf_hand::For { lower_bound: lb, upper_bound: ub, step, init_args: inits.to_vec(), region, lower_bound_ty: Type::Index, results: types, ..Default::default() };
        Self::with_body(cr, alloc::boxed::Box::new(op), &[args], &mut |cr, _, a| {
            let y = body(cr, a[0], &a[1..]);
            Self::scf_yield(cr, &y);
        })
    }

    fn scf_if<'a>(cr: &mut Cr<'_, 'a, '_>, cond: ValueId, types: &[Type<'a>], then: &mut dyn FnMut(&mut Cr<'_, 'a, '_>) -> Option<ValueId>, other: &mut dyn FnMut(&mut Cr<'_, 'a, '_>) -> Option<ValueId>) -> OpId {
        let (then_region, else_region) = (cr.rw.new_region(), cr.rw.new_region());
        let op = scf_hand::If { condition: cond, then_region, else_region, condition_ty: Type::I1, results: types.to_vec(), ..Default::default() };
        Self::with_body(cr, alloc::boxed::Box::new(op), &[Vec::new(), Vec::new()], &mut |cr, k, _| {
            let v = if k == 0 { then(cr) } else { other(cr) };
            Self::scf_yield(cr, &v.into_iter().collect::<Vec<_>>());
        })
    }

    fn is(t: &Type<'_>, name: &str) -> bool {
        matches!(t, Type::Extended(e) if e.name == name)
    }

    fn ty<'a>(cr: &Cr<'_, 'a, '_>, v: ValueId) -> Type<'a> {
        cr.rw.body[v].ty.clone()
    }

    fn result_ty<'a>(cr: &Cr<'_, 'a, '_>, op: OpId) -> Type<'a> {
        Self::ty(cr, cr.rw.body[op].results[0])
    }

    fn cidx(cr: &mut Cr<'_, '_, '_>, v: i64) -> ValueId {
        cr.emit(arith::Constant { value: Attribute::index(v), result: Type::Index, ..Default::default() })
    }

    fn cmpi(cr: &mut Cr<'_, '_, '_>, pred: i64, a: ValueId, b: ValueId) -> ValueId {
        let ty = cr.ty(a);
        cr.emit(arith::CmpI { predicate: arith::CmpIPredicate::try_from(pred).expect("case"), lhs: a, rhs: b, ty, result: Type::int(1), ..Default::default() })
    }

    fn boolean(cr: &mut Cr<'_, '_, '_>, v: bool) -> ValueId {
        cr.emit(arith::Constant { value: Attribute::Bool(v), result: Type::int(1), ..Default::default() })
    }

    fn extract(cr: &mut Cr<'_, '_, '_>, t: ValueId, i: ValueId) -> ValueId {
        cr.emit(tensor::ExtractOp { tensor: t, indices: alloc::vec![i], tensor_ty: cr.ty(t), indices_ty: Type::Index, result: Type::Index, ..Default::default() })
    }

    fn dim(cr: &mut Cr<'_, '_, '_>, t: ValueId, i: ValueId) -> ValueId {
        cr.emit(tensor::DimOp { source: t, index: i, source_ty: cr.ty(t), index_ty: Type::Index, result: Type::Index, ..Default::default() })
    }

    fn extent_tensor<'a>() -> Type<'a> {
        Type::tensor(&[Dim::DYNAMIC], Type::Index)
    }

    fn ranks(cr: &mut Cr<'_, '_, '_>, shapes: &[ValueId], zero: ValueId) -> (ValueId, Vec<ValueId>) {
        let ranks: Vec<ValueId> = shapes.iter().map(|s| Self::dim(cr, *s, zero)).collect();
        let mut max = ranks[0];
        for r in &ranks[1..] {
            max = cr.emit(arith::MaxUI { lhs: *r, rhs: max, result: cr.ty(*r), ..Default::default() });
        }
        let diffs = ranks.iter().map(|r| cr.emit(arith::SubI { lhs: max, rhs: *r, result: cr.ty(max), ..Default::default() })).collect();
        (max, diffs)
    }

    fn broadcasted_dim(cr: &mut Cr<'_, '_, '_>, shapes: &[ValueId], diffs: &[ValueId], d: ValueId) -> ValueId {
        let one = Self::cidx(cr, 1);
        let mut dim = one;
        for (s, diff) in shapes.iter().zip(diffs) {
            let oob = Self::cmpi(cr, 6, d, *diff);
            let prev = dim;
            let op = Self::scf_if(cr, oob, &[Type::Index], &mut |_| Some(prev), &mut |cr| {
                let ld = cr.emit(arith::SubI { lhs: d, rhs: *diff, result: cr.ty(d), ..Default::default() });
                let e = Self::extract(cr, *s, ld);
                let is_one = Self::cmpi(cr, 0, e, one);
                Some(cr.emit(arith::Select { condition: is_one, true_value: prev, false_value: e, condition_ty: cr.ty(is_one), result: Type::Index, ..Default::default() }))
            });
            dim = cr.rw.body[op].results[0];
        }
        dim
    }

    #[convert(shape::AnyOp)]
    fn any<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: shape::AnyOp<'a>) -> bool {
        cr.replace_values(op, &[o[0][0]]);
        true
    }

    #[convert(shape::AddOp)]
    fn add<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: shape::AddOp<'a>) -> bool {
        let rt = Self::result_ty(cr, op);
        if Self::is(&rt, "shape.size") {
            return false;
        }
        cr.replace_by(op, arith::AddI { lhs: o[0][0], rhs: o[1][0], result: rt, ..Default::default() });
        true
    }

    #[convert(shape::MulOp)]
    fn mul<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: shape::MulOp<'a>) -> bool {
        let rt = Self::result_ty(cr, op);
        if Self::is(&rt, "shape.size") {
            return false;
        }
        cr.replace_by(op, arith::MulI { lhs: o[0][0], rhs: o[1][0], result: rt, ..Default::default() });
        true
    }

    #[convert(shape::BroadcastOp)]
    fn broadcast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: shape::BroadcastOp<'a>) -> bool {
        let rt = Self::result_ty(cr, op);
        if Self::is(&rt, "shape.shape") {
            return false;
        }
        let shapes: Vec<ValueId> = o.iter().map(|v| v[0]).collect();
        let zero = Self::cidx(cr, 0);
        let (max, diffs) = Self::ranks(cr, &shapes, zero);
        let region = cr.rw.new_region();
        let generate = tensor::GenerateOp { dynamic_extents: alloc::vec![max], body: region, dynamic_extents_ty: Type::Index, result: Self::extent_tensor(), ..Default::default() };
        let g = Self::with_body(cr, alloc::boxed::Box::new(generate), &[vec![Type::Index]], &mut |cr, _, a| {
            let d = Self::broadcasted_dim(cr, &shapes, &diffs, a[0]);
            Self::tensor_yield(cr, d);
        });
        let mut r = cr.rw.body[g].results[0];
        if rt != Self::extent_tensor() {
            r = cr.emit(tensor::CastOp { source: r, source_ty: cr.ty(r), dest: rt, ..Default::default() });
        }
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(shape::ConstShapeOp)]
    fn const_shape<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: shape::ConstShapeOp<'a>) -> bool {
        let rt = Self::result_ty(cr, op);
        if Self::is(&rt, "shape.shape") {
            return false;
        }
        let Some(c) = cr.rw.body[op].get("shape").and_then(|a| mlirformat::Const::try_from(&a).ok()) else { return false };
        let n = c.ty.element_count().unwrap_or(0);
        let ext: Vec<ValueId> = (0..n).map(|i| Self::cidx(cr, c.at(i).int().map_or(0, |x| x.unsigned() as i64))).collect();
        let t = Type::tensor(&[n as i64], Type::Index);
        let fe = { let o_: &[ValueId] = &ext; cr.emit(tensor::FromElementsOp { elements: o_[0..].to_vec(), elements_ty: cr.rw.body.types(&o_[0..]), result: t.clone(), ..Default::default() }) };
        cr.replace_by(op, tensor::CastOp { source: fe, source_ty: cr.ty(fe), dest: t, ..Default::default() });
        true
    }

    #[convert(shape::ConstSizeOp)]
    fn const_size<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: shape::ConstSizeOp<'a>) -> bool {
        let Some(v) = cr.rw.body[op].get("value").and_then(|a| mlirformat::Const::try_from(&a).ok()).and_then(|c| c.at(0).int()) else { return false };
        cr.replace_by(op, arith::Constant { value: Attribute::index(v.signed() as i64), result: Type::Index, ..Default::default() });
        true
    }

    #[convert(shape::IsBroadcastableOp)]
    fn is_broadcastable<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: shape::IsBroadcastableOp<'a>) -> bool {
        if cr.rw.body[op].operands().iter().any(|v| Self::is(&cr.rw.body[*v].ty, "shape.shape")) {
            return false;
        }
        let shapes: Vec<ValueId> = o.iter().map(|v| v[0]).collect();
        let zero = Self::cidx(cr, 0);
        let one = Self::cidx(cr, 1);
        let (max, diffs) = Self::ranks(cr, &shapes, zero);
        let t = Self::boolean(cr, true);
        let f = Self::scf_for(cr, zero, max, one, &[t], &mut |cr, iv, args| {
            let bd = Self::broadcasted_dim(cr, &shapes, &diffs, iv);
            let mut ok = args[0];
            for (s, diff) in shapes.iter().zip(&diffs) {
                let oob = Self::cmpi(cr, 6, iv, *diff);
                let prev = ok;
                let i = Self::scf_if(cr, oob, &[Type::int(1)], &mut |_| Some(prev), &mut |cr| {
                    let od = cr.emit(arith::SubI { lhs: iv, rhs: *diff, result: cr.ty(iv), ..Default::default() });
                    let e = Self::extract(cr, *s, od);
                    let eq1 = Self::cmpi(cr, 0, e, one);
                    let eqb = Self::cmpi(cr, 0, e, bd);
                    let or = cr.emit(arith::OrI { lhs: eq1, rhs: eqb, result: cr.ty(eq1), ..Default::default() });
                    Some(cr.emit(arith::AndI { lhs: prev, rhs: or, result: cr.ty(prev), ..Default::default() }))
                });
                ok = cr.rw.body[i].results[0];
            }
            vec![ok]
        });
        let r = cr.rw.body[f].results[0];
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(shape::DimOp)]
    fn dim_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: shape::DimOp<'a>) -> bool {
        let (v, i) = (cr.rw.body[op].operands()[0], cr.rw.body[op].operands()[1]);
        let rt = Self::result_ty(cr, op);
        let st = match &cr.rw.body[v].ty {
            t if t.shape().is_some() => Type::tensor(&[t.dims().unwrap_or_default().len() as i64], Type::Index),
            Type::Shaped(_) => Self::extent_tensor(),
            _ => Type::Extended(alloc::boxed::Box::new(mlirformat::Extended { name: "shape.shape".into(), body: None, params: Vec::new() })),
        };
        let s = cr.emit(shape::ShapeOfOp { arg: v, arg_ty: cr.ty(v), result: st, ..Default::default() });
        cr.replace_by(op, shape::GetExtentOp { shape: s, dim: i, shape_ty: cr.ty(s), dim_ty: cr.ty(i), extent: rt, ..Default::default() });
        true
    }

    #[convert(shape::GetExtentOp)]
    fn get_extent<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: shape::GetExtentOp<'a>) -> bool {
        if Self::is(&Self::result_ty(cr, op), "shape.size") {
            return false;
        }
        let b = &*cr.rw.body;
        if let Some(s) = b.def_of::<shape::ShapeOfOp>(b[op].operands()[0]) {
            let arg = b[s].operands()[0];
            if matches!(b[arg].ty, Type::Shaped(_)) {
                cr.replace_by(op, tensor::DimOp { source: arg, index: o[1][0], source_ty: cr.ty(arg), index_ty: Type::Index, result: Type::Index, ..Default::default() });
                return true;
            }
        }
        cr.replace_by(op, tensor::ExtractOp { tensor: o[0][0], indices: alloc::vec![o[1][0]], tensor_ty: cr.ty(o[0][0]), indices_ty: Type::Index, result: Type::Index, ..Default::default() });
        true
    }

    #[convert(shape::RankOp)]
    fn rank<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: shape::RankOp<'a>) -> bool {
        if Self::is(&Self::result_ty(cr, op), "shape.size") {
            return false;
        }
        let z = Self::cidx(cr, 0);
        cr.replace_by(op, tensor::DimOp { source: o[0][0], index: z, source_ty: cr.ty(o[0][0]), index_ty: Type::Index, result: Type::Index, ..Default::default() });
        true
    }

    #[convert(shape::ReduceOp)]
    fn reduce<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: shape::ReduceOp<'a>) -> bool {
        let b = &*cr.rw.body;
        if Self::is(&b[b[op].operands()[0]].ty, "shape.shape") {
            return false;
        }
        let shape = o[0][0];
        let inits = b[op].operands()[1..].to_vec();
        let block = b.top_block(op);
        let (bargs, bops) = (b[block].args.clone(), b.block_ops(block));
        let zero = Self::cidx(cr, 0);
        let one = Self::cidx(cr, 1);
        let rank = Self::dim(cr, shape, zero);
        let f = Self::scf_for(cr, zero, rank, one, &inits, &mut |cr, iv, args| {
            let e = Self::extract(cr, shape, iv);
            let mut map = crate::Mapping::default();
            let mut mapped = vec![iv, e];
            mapped.extend(args);
            for (a, m) in bargs.iter().zip(mapped) {
                map.map(*a, m);
            }
            let (term, rest) = bops.split_last().expect("a terminator");
            for n in rest {
                cr.rw.clone(*n, &mut map);
            }
            cr.rw.body[*term].operands().iter().map(|v| map.get(*v)).collect()
        });
        let r = cr.rw.body[f].results.clone();
        cr.replace_values(op, &r);
        true
    }

    #[convert(shape::ShapeEqOp)]
    fn shape_eq<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: shape::ShapeEqOp<'a>) -> bool {
        if cr.rw.body[op].operands().iter().any(|v| Self::is(&cr.rw.body[*v].ty, "shape.shape")) {
            return false;
        }
        if o.len() <= 1 {
            cr.replace_by(op, arith::Constant { value: Attribute::Bool(true), result: Type::int(1), ..Default::default() });
            return true;
        }
        let zero = Self::cidx(cr, 0);
        let first = o[0][0];
        let frank = Self::dim(cr, first, zero);
        let mut result: Option<ValueId> = None;
        for s in &o[1..] {
            let shape = s[0];
            let rank = Self::dim(cr, shape, zero);
            let eq = Self::cmpi(cr, 0, frank, rank);
            let same = Self::scf_if(cr,
                eq,
                &[Type::int(1)],
                &mut |cr| {
                    let one = Self::cidx(cr, 1);
                    let init = Self::boolean(cr, true);
                    let l = Self::scf_for(cr, zero, frank, one, &[init], &mut |cr, iv, a| {
                        let le = Self::extract(cr, first, iv);
                        let re = Self::extract(cr, shape, iv);
                        let e = Self::cmpi(cr, 0, le, re);
                        vec![cr.emit(arith::AndI { lhs: a[0], rhs: e, result: cr.ty(a[0]), ..Default::default() })]
                    });
                    Some(cr.rw.body[l].results[0])
                },
                &mut |cr| Some(Self::boolean(cr, false)),
            );
            let sv = cr.rw.body[same].results[0];
            result = Some(match result {
                None => sv,
                Some(r) => cr.emit(arith::AndI { lhs: r, rhs: sv, result: cr.ty(r), ..Default::default() }),
            });
        }
        cr.replace_values(op, &[result.expect("two shapes")]);
        true
    }

    #[convert(shape::ShapeOfOp)]
    fn shape_of<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: shape::ShapeOfOp<'a>) -> bool {
        let rt = Self::result_ty(cr, op);
        if Self::is(&rt, "shape.shape") {
            return false;
        }
        let t = o[0][0];
        let tt = Self::ty(cr, t);
        if let Some(dims) = tt.shape().filter(|_| matches!(&tt, Type::Shaped(s) if s.kind == mlirformat::ShapedKind::Tensor)).map(|_| tt.dims().unwrap_or_default()) {
            let ext: Vec<ValueId> = dims
                .iter()
                .enumerate()
                .map(|(i, d)| {
                    if *d == Dim::DYNAMIC {
                        let k = Self::cidx(cr, i as i64);
                        Self::dim(cr, t, k)
                    } else {
                        Self::cidx(cr, *d)
                    }
                })
                .collect();
            let fe = { let o_: &[ValueId] = &ext; cr.emit(tensor::FromElementsOp { elements: o_[0..].to_vec(), elements_ty: cr.rw.body.types(&o_[0..]), result: Type::tensor(&[dims.len() as i64], Type::Index), ..Default::default() }) };
            cr.replace_by(op, tensor::CastOp { source: fe, source_ty: cr.ty(fe), dest: rt, ..Default::default() });
            return true;
        }
        let rank = cr.emit(tensor::RankOp { tensor: t, tensor_ty: cr.ty(t), result: Type::Index, ..Default::default() });
        let region = cr.rw.new_region();
        let generate = tensor::GenerateOp { dynamic_extents: alloc::vec![rank], body: region, dynamic_extents_ty: Type::Index, result: Self::extent_tensor(), ..Default::default() };
        let g = Self::with_body(cr, alloc::boxed::Box::new(generate), &[vec![Type::Index]], &mut |cr, _, a| {
            let d = Self::dim(cr, t, a[0]);
            Self::tensor_yield(cr, d);
        });
        let r = cr.rw.body[g].results[0];
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(shape::SplitAtOp)]
    fn split_at<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: shape::SplitAtOp<'a>) -> bool {
        let b = &*cr.rw.body;
        let vals = [b[op].operands()[0], b[op].results[0], b[op].results[1]];
        if vals.iter().any(|v| Self::is(&b[*v].ty, "shape.shape")) {
            return false;
        }
        let (operand, index) = (o[0][0], o[1][0]);
        let zero = Self::cidx(cr, 0);
        let rank = Self::dim(cr, operand, zero);
        let add = cr.emit(arith::AddI { lhs: index, rhs: rank, result: cr.ty(index), ..Default::default() });
        let neg = Self::cmpi(cr, 2, index, zero);
        let idx = cr.emit(arith::Select { condition: neg, true_value: add, false_value: index, condition_ty: cr.ty(neg), result: Type::Index, ..Default::default() });
        let one = Self::cidx(cr, 1);
        let slice = |cr: &mut Cr<'_, '_, '_>, off: ValueId, size: ValueId| {
            let dynamic = || Attribute::dense_i64(&[Dim::DYNAMIC]);
            let ot = cr.ty(operand);
            cr.emit(tensor::ExtractSliceOp { source: operand, offsets: alloc::vec![off], sizes: alloc::vec![size], strides: alloc::vec![one], static_offsets: dynamic(), static_sizes: dynamic(), static_strides: dynamic(), source_ty: ot, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: Self::extent_tensor(), ..Default::default() })
        };
        let head = slice(cr, zero, idx);
        let ts = cr.emit(arith::SubI { lhs: rank, rhs: idx, result: cr.ty(rank), ..Default::default() });
        let tail = slice(cr, idx, ts);
        cr.replace_values(op, &[head, tail]);
        true
    }

    #[convert(shape::ToExtentTensorOp)]
    fn to_extent_tensor<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: shape::ToExtentTensorOp<'a>) -> bool {
        let t = Self::ty(cr, o[0][0]);
        if t.shape().is_none() || !matches!(&t, Type::Shaped(s) if s.kind == mlirformat::ShapedKind::Tensor) {
            return false;
        }
        let rt = Self::result_ty(cr, op);
        cr.replace_by(op, tensor::CastOp { source: o[0][0], source_ty: cr.ty(o[0][0]), dest: rt, ..Default::default() });
        true
    }

    #[convert(shape::CstrBroadcastableOp)]
    fn cstr_broadcastable<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], c: shape::CstrBroadcastableOp<'a>) -> bool {
        let t = cr.rw.body.types(&c.shapes);
        let check = cr.emit(shape::IsBroadcastableOp { shapes: c.shapes, shapes_ty: t, result: Type::int(1), ..Default::default() });
        Self::require(cr, op, check, "required broadcastable shapes")
    }

    #[convert(shape::CstrEqOp)]
    fn cstr_eq<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], c: shape::CstrEqOp<'a>) -> bool {
        let t = cr.rw.body.types(&c.shapes);
        let check = cr.emit(shape::ShapeEqOp { shapes: c.shapes, shapes_ty: t, result: Type::int(1), ..Default::default() });
        Self::require(cr, op, check, "required equal shapes")
    }

    /// The constraint `op` replaced by a `shape.cstr_require` of `check`
    fn require<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, check: ValueId, msg: &'a str) -> bool {
        let wt = Self::result_ty(cr, op);
        cr.replace_by(op, shape::CstrRequireOp { pred: check, msg: Attribute::Str { lit: msg.into(), ty: None }, pred_ty: Type::I1, result: wt, ..Default::default() });
        true
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/shape/convert_shape_to_std.rs, to port onto SSA<O> ----

use crate::{ShapeToStd};
use mlirformat::Error;
use crate::pass;
use crate::{Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId};

#[pass("convert-shape-to-std", on = "builtin.module")]
pub fn convert_shape_to_std<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let mut patterns = ConversionPatterns::default();
    ShapeToStd::populate(&mut patterns);
    let mut target = ConversionTarget::default();
    target.legal_dialect("arith").legal_dialect("scf").legal_dialect("tensor").legal_op(crate::op_key!(mlirformat::shape::CstrRequireOp)).legal_op(crate::op_key!(mlirformat::func::FuncOp)).legal_op(crate::op_key!(mlirformat::builtin::ModuleOp));
    Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
}
