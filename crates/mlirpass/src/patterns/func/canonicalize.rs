use mlirformat::Attribute;
use mlirformat::func;

use crate::OpData;

pub struct FuncCanon;

#[crate::patterns]
impl FuncCanon {
    #[rewrite(func::CallIndirect)]
    fn call_indirect_of_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: func::CallIndirect<'a>) -> bool {
        let b = &*rw.body;
        let Some(callee @ Attribute::SymbolRef(_)) = b.constant_of(b[op].operands()[0]) else { return false };
        let args = b[op].operands()[1..].to_vec();
        let types = b.types(&b[op].results);
        rw.replace_gen_attrs::<func::Call>(op, &args, &types, alloc::vec![mlirformat::NamedAttr::of("callee", callee)]);
        true
    }
}

impl FuncCanon {
    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(CallIndirectOfConstant);
    }
}
