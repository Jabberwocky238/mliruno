
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::MaskedStoreOp)]
    fn masked_store_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::MaskedStoreOp<'a>) -> bool {
        Self::masked_store_fold(rw, op)
    }
