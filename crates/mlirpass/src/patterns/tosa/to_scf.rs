use alloc::vec;
use alloc::vec::Vec;
use mlirformat::tosa;

use mlirformat::{Attribute, Dim, Shaped, Type, arith, scf, tensor};
use crate::patterns;

use crate::{ConversionRewriter as Cr, Listener, OpId, RegionId, Rewriter, ValueId};
use mlirformat::scf_hand;

pub struct TosaToScf;

#[patterns]
impl TosaToScf {
    #[convert(tosa::IfOp)]
    fn cond_if<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::IfOp<'a>) -> bool {
        let (cond, inputs) = cr.rw.body[op].operands().split_first().map(|(c, i)| (*c, i.to_vec())).expect("tosa.cond_if has a condition");
        let c = Self::extract(&mut cr.rw, cond, &[]);
        let types = cr.rw.body.types(&cr.rw.body[op].results.clone());
        let (then_region, else_region) = (cr.rw.body.new_region(), cr.rw.body.new_region());
        let cty = cr.rw.body[c].ty.clone();
        let new = cr.rw.body.emit(scf_hand::If::new(c, then_region, else_region, cty, types));
        let regions = cr.rw.body[op].regions();
        for src in regions {
            let dst = cr.rw.body.add_region(new);
            cr.inline_region(src, dst, None);
            let head = cr.rw.body[dst].blocks[0];
            for (arg, v) in cr.rw.body[head].args.clone().into_iter().zip(&inputs) {
                cr.replace_value(arg, vec![*v]);
            }
            cr.rw.body[head].args.clear();
            Self::retire_yield(cr, dst, None);
        }
        cr.rw.insert(new);
        let results = cr.rw.body[new].results.clone();
        cr.replace_values(op, &results);
        true
    }

    #[convert(tosa::WhileOp)]
    fn while_loop<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::WhileOp<'a>) -> bool {
        let inits = cr.rw.body[op].operands();
        let types = cr.rw.body.types(&cr.rw.body[op].results.clone());
        let (before, after) = (cr.rw.body.new_region(), cr.rw.body.new_region());
        let ity = cr.rw.body.types(&inits);
        let new = cr.rw.body.emit(scf_hand::While::new(inits.to_vec(), before, after, ity, types));
        let regions = cr.rw.body[op].regions();
        for (k, src) in regions.into_iter().enumerate() {
            let dst = cr.rw.body.add_region(new);
            cr.inline_region(src, dst, None);
            Self::retire_yield(cr, dst, (k == 0).then_some(()));
        }
        cr.rw.insert(new);
        let results = cr.rw.body[new].results.clone();
        cr.replace_values(op, &results);
        true
    }

    #[convert(tosa::ScatterOp)]
    fn scatter<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::ScatterOp<'a>) -> bool {
        let &[values_in, indices, input] = &cr.rw.body[op].operands()[..] else { return false };
        if [values_in, indices, input].iter().any(|v| cr.rw.body[*v].ty.shape().is_none()) {
            return false;
        }
        let rw = &mut cr.rw;
        let [n, w, c] = [0, 1, 2].map(|d| Self::tensor_dim(rw, input, d));
        let (zero, one) = (Self::cidx(rw, 0), Self::cidx(rw, 1));
        let in_ty = rw.body[input].ty.clone();
        let dyn3 = Attribute::dense_i64(&[Dim::DYNAMIC; 3]);
        let lp = rw.build_for(zero, n, one, &[values_in], &mut |rw, i, acc| {
            let inner = rw.build_for(zero, w, one, acc, &mut |rw, j, acc| {
                let index = Self::extract(rw, indices, &[i, j]);
                let cast = Self::result(rw, arith::IndexCast::new(index.into(), Type::int(32), Type::Index));
                let (sizes, strides) = (Self::values(&[one, one, c]), Self::values(&[one, one, one]));
                let Type::Shaped(s) = &in_ty else { unreachable!("tosa.scatter takes tensors") };
                let slice_ty = Type::Shaped(alloc::boxed::Box::new(Shaped { shape: Some(vec![Dim::Dynamic; 3]), ..*s.clone() }));
                let slice = Self::result(rw, tensor::ExtractSliceOp::new(input.into(), Self::values(&[i, j, zero]), sizes.clone(), strides.clone(), dyn3.clone(), dyn3.clone(), dyn3.clone(), in_ty.clone(), Type::Index, Type::Index, Type::Index, slice_ty.clone()));
                let acc_ty = rw.body[acc[0]].ty.clone();
                vec![Self::result(rw, tensor::InsertSliceOp::new(slice.into(), acc[0].into(), Self::values(&[i, cast, zero]), sizes, strides, dyn3.clone(), dyn3.clone(), dyn3.clone(), slice_ty, Type::Index, Type::Index, Type::Index, acc_ty))]
            });
            rw.body[inner].results.clone().to_vec()
        });
        let results = cr.rw.body[lp].results.clone();
        cr.replace_values(op, &results);
        true
    }
}

impl TosaToScf {
    fn values(vs: &[ValueId]) -> Vec<ValueId> {
        vs.to_vec()
    }

    fn result<'a, L: Listener<'a> + ?Sized>(rw: &mut Rewriter<'_, 'a, L>, op: impl mlirformat::Op<'a>) -> ValueId {
        let o = rw.emit(op);
        rw.body[o].results[0]
    }

    fn cidx<'a, L: Listener<'a> + ?Sized>(rw: &mut Rewriter<'_, 'a, L>, v: i64) -> ValueId {
        Self::result(rw, arith::Constant::new(Attribute::index(v), Type::Index))
    }

    fn tensor_dim<'a, L: Listener<'a> + ?Sized>(rw: &mut Rewriter<'_, 'a, L>, t: ValueId, d: i64) -> ValueId {
        let k = Self::cidx(rw, d);
        rw.emit_or_fold(tensor::DimOp::new(t, k, rw.body[t].ty.clone(), Type::Index, Type::Index))[0]
    }

    fn extract<'a, L: Listener<'a> + ?Sized>(rw: &mut Rewriter<'_, 'a, L>, t: ValueId, indices: &[ValueId]) -> ValueId {
        let ty = rw.body[t].ty.clone();
        let Type::Shaped(s) = &ty else { unreachable!("tensor.extract of a tensor") };
        let elem = (*s.elem).clone();
        Self::result(rw, tensor::ExtractOp::new(t.into(), Self::values(indices), ty, Type::Index, elem))
    }

    fn retire_yield(cr: &mut Cr<'_, '_, '_>, region: RegionId, cond: Option<()>) {
        let head = cr.rw.body[region].blocks[0];
        let Some(y) = cr.rw.body.last_op(head) else { return };
        let saved = cr.rw.ip;
        cr.rw.set_before(y);
        let operands = cr.rw.body[y].operands();
        let tys = cr.rw.body.types(&operands);
        match cond {
            Some(()) => {
                let c = Self::extract(&mut cr.rw, operands[0], &[]);
                let args = cr.rw.body[head].args.clone();
                let arg_tys = cr.rw.body.types(&args);
                cr.rw.emit(scf::ConditionOp::new(c.into(), Self::values(&args), Type::I1, arg_tys));
            }
            None => {
                cr.rw.emit(scf::YieldOp::new(Self::values(&operands), tys));
            }
        }
        cr.erase(y);
        cr.rw.ip = saved;
    }
}
