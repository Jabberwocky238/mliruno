use super::*;

use mlircontext::{Attr, AttrData};

/// `memref.prefetch %m[%i, ..], read|write, locality<N>, data|instr {attrs} : memref<..>`
#[mlir::op(
    "memref.prefetch",
    traits(IndexedAccess(memref, indices), Writes(memref))
)]
pub struct PrefetchOp {
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[name = "isWrite"]
    pub is_write: Attr,
    #[name = "localityHint"]
    #[attr(int = "i32")]
    pub locality_hint: Attr,
    #[name = "isDataCache"]
    pub is_data_cache: Attr,
}

impl<'a> IRParse<'a> for PrefetchOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = PrefetchOp { memref: p.value(ssa)?, ..Default::default() };
        p.expect("[")?;
        op.indices = p.list("]", |p| p.value(ssa))?;
        p.expect(",")?;
        let write = if p.eat_kw("write") {
            true
        } else if p.eat_kw("read") {
            false
        } else {
            return p.err("rw specifier has to be 'read' or 'write'");
        };
        p.expect(",")?;
        p.expect_lit("locality")?;
        p.expect("<")?;
        let n: u64 = p.number()?;
        p.expect(">")?;
        p.expect(",")?;
        let data = if p.eat_kw("data") {
            true
        } else if p.eat_kw("instr") {
            false
        } else {
            return p.err("cache type has to be 'data' or 'instr'");
        };
        op.attrs = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        let itn = ssa.cfg().interners();
        (op.is_write, op.is_data_cache) = (itn.attr(AttrData::Bool(write)), itn.attr(AttrData::Bool(data)));
        op.locality_hint = itn.attr(AttrData::int(i128::from(n), Some(Ty::I32)));
        p.typed(ssa, op.memref, memref_ty);
        for v in &op.indices {
            p.typed(ssa, *v, Ty::INDEX);
        }
        Ok(op)
    }
}

impl IRPrint for PrefetchOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let locality = match itn.attr_data(self.locality_hint) {
            AttrData::Int { .. } | AttrData::WideInt { .. } => Printer::attr_untyped(itn, self.locality_hint),
            _ => Printer::attr_text(itn, self.locality_hint),
        };
        let on = |a: Attr| matches!(itn.attr_data(a), AttrData::Bool(true));
        let mut out = format!(
            " {}[{}], {}, locality<{locality}>, {}",
            p.value(self.memref),
            p.values(&self.indices),
            if on(self.is_write) { "write" } else { "read" },
            if on(self.is_data_cache) { "data" } else { "instr" }
        );
        out.push_str(&p.attr_dict(itn, &self.attrs, &[]));
        out.push_str(&format!(" : {}", Printer::type_text(itn, ssa.value(self.memref).ty())));
        out
    }
}
