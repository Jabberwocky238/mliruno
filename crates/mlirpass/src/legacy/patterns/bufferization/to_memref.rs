use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{Attribute, Dim, Shaped, ShapedKind, Type, arith, bufferization, memref};
use crate::patterns;

use crate::{ConversionRewriter as Cr, Listener, OpId, Rewriter, ValueId};

pub struct BufferizationToMemref;

#[patterns]
impl BufferizationToMemref {
    #[convert(bufferization::CloneOp)]
    fn clone<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: bufferization::CloneOp<'a>) -> bool {
        let input = cr.rw.body[op].operands()[0];
        let ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let Type::Shaped(s) = &ty else { return false };
        let alloc = match &s.shape {
            None => Self::unranked(&mut cr.rw, input, s),
            Some(shape) => {
                let alloc_ty = Type::Shaped(alloc::boxed::Box::new(Shaped { extras: s.extras.iter().filter(|a| !a.is_layout()).cloned().collect(), ..*s.clone() }));
                if !crate::memref_cast_compatible(&alloc_ty, &ty) {
                    return false;
                }
                let mut sizes = Vec::new();
                for (i, _) in shape.iter().enumerate().filter(|(_, d)| matches!(d, Dim::Dynamic)) {
                    let k = Self::cidx(&mut cr.rw, i as i64);
                    sizes.extend(cr.rw.emit_or_fold(memref::DimOp { source: input, index: k, source_ty: cr.rw.body[input].ty.clone(), index_ty: Type::Index, result: Type::Index, ..Default::default() }));
                }
                let alloc = Self::result(&mut cr.rw, memref::AllocOp { dynamic_sizes: Self::values(&sizes), dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: alloc_ty.clone(), ..Default::default() });
                if alloc_ty == ty { alloc } else { Self::result(&mut cr.rw, memref::CastOp { source: alloc.into(), source_ty: alloc_ty, dest: ty.clone(), ..Default::default() }) }
            }
        };
        let in_ty = cr.rw.body[input].ty.clone();
        cr.rw.emit(memref::CopyOp { source: input.into(), target: alloc.into(), source_ty: in_ty, target_ty: ty, ..Default::default() });
        cr.replace_values(op, &[alloc]);
        true
    }

    #[convert(bufferization::DeallocOp)]
    fn dealloc<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], d: bufferization::DeallocOp<'a>) -> bool {
        let (&[m], &[cond], true) = (&d.memrefs[..], &d.conditions[..], d.retained.is_empty()) else { return false };
        let ty = cr.rw.body[m].ty.clone();
        cr.rw.build_if_then(cond, &mut |rw| {
            rw.emit(memref::DeallocOp { memref: m.into(), memref_ty: ty.clone(), ..Default::default() });
        });
        cr.erase(op);
        true
    }
}

impl BufferizationToMemref {
    fn values(vs: &[ValueId]) -> Vec<ValueId> {
        vs.to_vec()
    }

    fn result<'a, L: Listener<'a> + ?Sized>(rw: &mut Rewriter<'_, 'a, L>, op: impl mlirformat::Op<'a>) -> ValueId {
        let o = rw.emit(op);
        rw.body[o].results[0]
    }

    fn cidx<'a, L: Listener<'a> + ?Sized>(rw: &mut Rewriter<'_, 'a, L>, v: i64) -> ValueId {
        Self::result(rw, arith::Constant { value: Attribute::index(v), result: Type::Index, ..Default::default() })
    }

    fn unranked<'a, L: Listener<'a> + ?Sized>(rw: &mut Rewriter<'_, 'a, L>, input: ValueId, s: &Shaped<'a>) -> ValueId {
        let in_ty = rw.body[input].ty.clone();
        let (zero, one) = (Self::cidx(rw, 0), Self::cidx(rw, 1));
        let rank = Self::result(rw, memref::RankOp { memref: input.into(), memref_ty: in_ty.clone(), result: Type::Index, ..Default::default() });
        let shape_ty = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(vec![Dim::Dynamic]), elem: Type::Index.into(), extras: Vec::new() }));
        let shape = Self::result(rw, memref::AllocaOp { dynamic_sizes: vec![rank.into()], dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: shape_ty.clone(), ..Default::default() });
        let lp = rw.build_for(zero, rank, one, &[one], &mut |rw, i, acc| {
            let dim = Self::result(rw, memref::DimOp { source: input.into(), index: i.into(), source_ty: in_ty.clone(), index_ty: Type::Index, result: Type::Index, ..Default::default() });
            rw.emit(memref::StoreOp { value: dim.into(), memref: shape.into(), indices: vec![i.into()], value_ty: Type::Index, memref_ty: shape_ty.clone(), indices_ty: Type::Index, ..Default::default() });
            vec![Self::result(rw, arith::MulI { lhs: acc[0].into(), rhs: dim.into(), result: Type::Index, ..Default::default() })]
        });
        let size = rw.body[lp].results[0];
        let flat = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(vec![Dim::Dynamic]), elem: s.elem.clone(), extras: Vec::new() }));
        let alloc = Self::result(rw, memref::AllocOp { dynamic_sizes: vec![size.into()], dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: flat.clone(), ..Default::default() });
        Self::result(rw, memref::ReshapeOp { source: alloc.into(), shape: shape.into(), source_ty: flat, shape_ty, result: Type::Shaped(alloc::boxed::Box::new(s.clone())), ..Default::default() })
    }
}
