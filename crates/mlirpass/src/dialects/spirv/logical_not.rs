
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(spirv::LogicalNotOp, benefit = 2)]
    fn convert_logical_not_of_i_equal<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::LogicalNotOp<'a>) -> bool {
        negate_compare(rw, op, Eq::IEqual, Eq::INotEqual)
    }

    #[rewrite(spirv::LogicalNotOp, benefit = 2)]
    fn convert_logical_not_of_i_not_equal<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::LogicalNotOp<'a>) -> bool {
        negate_compare(rw, op, Eq::INotEqual, Eq::IEqual)
    }

    #[rewrite(spirv::LogicalNotOp, benefit = 2)]
    fn convert_logical_not_of_logical_equal<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::LogicalNotOp<'a>) -> bool {
        negate_compare(rw, op, Eq::LogicalEqual, Eq::LogicalNotEqual)
    }

    #[rewrite(spirv::LogicalNotOp, benefit = 2)]
    fn convert_logical_not_of_logical_not_equal<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::LogicalNotOp<'a>) -> bool {
        negate_compare(rw, op, Eq::LogicalNotEqual, Eq::LogicalEqual)
    }
