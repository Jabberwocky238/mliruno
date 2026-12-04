use mlirformat::Attribute;
use mlirformat::func;


pub struct FuncCanon;

#[crate::patterns]
impl FuncCanon {
    #[rewrite(func::CallIndirect)]
    fn call_indirect_of_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: func::CallIndirect<'a>) -> bool {
        let b = &*rw.body;
        let Some(callee @ Attribute::SymbolRef(_)) = b.constant_of(b[op].operands()[0]) else { return false };
        let args = b[op].operands()[1..].to_vec();
        let types = b.types(&b[op].results);
        { let o_: &[mlirformat::ValueId] = &args; rw.replace_by(op, func::Call { callee, operands: o_[0..].to_vec(), arg_types: rw.body.types(&o_[0..]), results: (types).to_vec(), ..Default::default() }) };
        true
    }
}

impl FuncCanon {
    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(CallIndirectOfConstant);
    }
}
