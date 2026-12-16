use super::*;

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
    pub is_write: Attribute<'static>,
    #[name = "localityHint"]
    #[attr(int = "i32")]
    pub locality_hint: Attribute<'static>,
    #[name = "isDataCache"]
    pub is_data_cache: Attribute<'static>,
}

impl<'a> IRParse<'a> for PrefetchOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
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
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let memref_ty = p.ty()?.into_static();
        (op.is_write, op.is_data_cache) = (Attribute::Bool(write), Attribute::Bool(data));
        op.locality_hint = Attribute::of_int(i128::from(n), Type::int(32));
        p.typed(ssa, op.memref, memref_ty);
        for v in &op.indices {
            p.typed(ssa, *v, Type::Index);
        }
        Ok(op)
    }
}

impl IRPrint for PrefetchOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let locality = match &self.locality_hint {
            a @ Attribute::Int { .. } => format!("{}", a.clone().untyped()),
            a => format!("{a}"),
        };
        let mut out = format!(
            " {}[{}], {}, locality<{locality}>, {}",
            p.value(self.memref),
            p.values(&self.indices),
            if self.is_write == Attribute::Bool(true) { "write" } else { "read" },
            if self.is_data_cache == Attribute::Bool(true) { "data" } else { "instr" }
        );
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out.push_str(&format!(" : {}", ssa.value(self.memref).ty()));
        out
    }
}
