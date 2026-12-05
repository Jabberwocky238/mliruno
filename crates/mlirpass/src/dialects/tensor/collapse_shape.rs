
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::CollapseShapeOp)]
    fn collapse_with_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::CollapseShapeOp<'a>) -> bool {
        reshape_with_constant(rw, op)
    }

    #[rewrite(tensor::CollapseShapeOp)]
    fn collapse_with_splat<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::CollapseShapeOp<'a>) -> bool {
        reshape_with_splat(rw, op)
    }

    #[rewrite(tensor::CollapseShapeOp)]
    fn collapse_with_from_elements<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::CollapseShapeOp<'a>) -> bool {
        reshape_with_from_elements(rw, op)
    }

    #[rewrite(tensor::CollapseShapeOp)]
    fn fold_collapse_of_cast_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::CollapseShapeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cast) = b.foldable_cast(b[op].operands()[0]) else { return false };
        let src = b[cast].operands()[0];
        let Some(st) = Tn::ranked(&b[src].ty).cloned() else { return false };
        let r = b.reassociation(op);
        let new_ty = Tn::collapsed_type(&st, &r);
        let rt = b[b[op].results[0]].ty.clone();
        if new_ty == rt {
            rw.modify(op, |b| b.set_operand(op, 0, src));
        } else {
            rw.set_before(op);
            let n = rw.put(tensor::CollapseShapeOp { src, reassociation: Reshape::attr(&r), src_ty: rw.body[src].ty.clone(), result: new_ty, ..Default::default() });
            rw.replace_with_cast(op, n, rt);
        }
        true
    }
