
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::ExpandLoadOp)]
    fn expand_load_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ExpandLoadOp<'a>) -> bool {
        Self::masked_load_fold(rw, op)
    }
