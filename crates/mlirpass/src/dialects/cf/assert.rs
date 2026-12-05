
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(cf::Assert)]
    fn assert_true<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: cf::Assert<'a>) -> bool {
        let b = &*rw.body;
        let one = b.constant_of(b[op].operands()[0]).and_then(|a| Const::try_from(&a).ok()).and_then(|c| c.as_int()).is_some_and(ApInt::is_one);
        if !one {
            return false;
        }
        rw.erase_op(op);
        true
    }
