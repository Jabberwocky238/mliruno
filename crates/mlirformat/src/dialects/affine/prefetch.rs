use super::*;

/// `affine.prefetch %m[%i + 1], read|write, locality<3>, data|instr {attrs} : memref<..>`
#[mlir::op("affine.prefetch")]
pub struct PrefetchOp {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(index_ty)]
    pub indices: Vec<ValueId>,
    #[attr(name = "isWrite")]
    pub is_write: Attribute<'static>,
    #[attr(name = "localityHint", int = "i32")]
    pub locality_hint: Attribute<'static>,
    #[attr(name = "isDataCache")]
    pub is_data_cache: Attribute<'static>,
    pub map: Attribute<'static>,
    pub memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub index_ty: Type<'static>,
}

impl<'a> IRParse<'a> for PrefetchOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let memref = p.value(ssa)?;
        let (map, indices) = read_access(p, ssa)?;
        p.expect(",")?;
        let is_write = match p.ident()? {
            "read" => false,
            "write" => true,
            _ => return p.err("rw specifier has to be 'read' or 'write'"),
        };
        p.expect(",")?;
        p.expect_lit("locality")?;
        p.expect("<")?;
        p.ws();
        let hint: i64 = p.number()?;
        p.expect(">")?;
        p.expect(",")?;
        let is_data_cache = match p.ident()? {
            "data" => true,
            "instr" => false,
            _ => return p.err("cache type has to be 'data' or 'instr'"),
        };
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let memref_ty = p.ty()?.into_static();
        p.typed(ssa, memref, memref_ty.clone());
        let locality_hint = Attribute::Int { lit: format!("{hint}").into(), ty: Some(Type::int(32)) };
        Ok(PrefetchOp { memref, indices, is_write: Attribute::Bool(is_write), locality_hint, is_data_cache: Attribute::Bool(is_data_cache), map, memref_ty, index_ty: Type::Index, attrs })
    }
}

impl IRPrint for PrefetchOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let access = show_access(p, &self.map, &self.indices);
        let rw = if self.is_write == Attribute::Bool(true) { "write" } else { "read" };
        let cache = if self.is_data_cache == Attribute::Bool(true) { "data" } else { "instr" };
        let hint = match &self.locality_hint {
            Attribute::Int { lit, .. } => lit.trim().to_string(),
            a => format!("{a}"),
        };
        format!(" {}{access}, {rw}, locality<{hint}>, {cache}{} : {}", p.value(self.memref), p.attr_dict(&self.attrs, &[]), ssa.value_type(self.memref))
    }
}
