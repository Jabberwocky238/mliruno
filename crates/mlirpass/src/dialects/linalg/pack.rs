
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(linalg::PackOp)]
    fn fold_tensor_cast_pack_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg::PackOp<'a>) -> bool {
        rw.relayout_cast(op)
    }

    #[rewrite(linalg::PackOp)]
    fn fold_fill_with_pack<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg::PackOp<'a>) -> bool {
        let b = &*rw.body;
        let p = Relayout::of(b, op);
        let Some(f) = b.def_of::<linalg_hand::Fill>(p.source) else { return false };
        let value = b[f].operands()[0];
        if p.padding.is_some_and(|pad| !b.same_int_or_value(Ofr::V(pad), Ofr::V(value))) || b.uses_len(p.dest) != 1 {
            return false;
        }
        rw.set_before(op);
        let r = rw.fill(value, p.dest);
        rw.replace_op(op, &r);
        true
    }

    #[rewrite(linalg::PackOp)]
    fn canonicalize_pack_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: linalg::PackOp<'a>) -> bool {
        rw.pack_canonicalize(op)
    }
