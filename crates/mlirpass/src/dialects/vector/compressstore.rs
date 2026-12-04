
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::CompressStoreOp)]
    fn compress_store_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::CompressStoreOp<'a>) -> bool {
        Self::masked_store_fold(rw, op)
    }
