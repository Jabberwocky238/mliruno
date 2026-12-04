
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::MaskedLoadOp)]
    fn masked_load_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::MaskedLoadOp<'a>) -> bool {
        Self::masked_load_fold(rw, op)
    }
