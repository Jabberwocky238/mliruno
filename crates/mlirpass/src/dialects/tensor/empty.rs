
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::EmptyOp)]
    fn replace_empty_tensor_static_shape_dims<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::EmptyOp<'a>) -> bool {
        let b = &*rw.body;
        let ty = b[b[op].results[0]].ty.clone();
        let (new_ty, kept) = b.static_dims(&ty, &b[op].operands());
        if new_ty == ty {
            return false;
        }
        rw.set_before(op);
        let n = rw.put(tensor::EmptyOp { dynamic_sizes: kept.to_vec(), dynamic_sizes_ty: Type::Index, result: new_ty, ..Default::default() });
        rw.replace_with_cast(op, n, ty);
        true
    }
