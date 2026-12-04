#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.prefetch %m[%i, ..], read|write, locality<3>, data|instr {attrs} : t` (MemRefOps.cpp)
#[mlir::op("memref.prefetch", custom, effects(write(operand = 0)), ods("isWrite" = C::Bool, "isDataCache" = C::Bool))]
pub struct PrefetchOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(name = "isWrite")]
    pub is_write: Attribute<'a>,
    #[attr(name = "localityHint", int = "i32")]
    pub locality_hint: Attribute<'a>,
    #[attr(name = "isDataCache")]
    pub is_data_cache: Attribute<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}

impl Print for PrefetchOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Attribute::Bool(write), Attribute::Bool(data), Ok(hint)) = (&self.is_write, &self.is_data_cache, self.locality_hint.int()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.memref)?;
        p.write_char('[')?;
        p.values(&self.indices, ", ")?;
        write!(p, "], {}, locality<{hint}>, {}", if *write { "write" } else { "read" }, if *data { "data" } else { "instr" })?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.memref_ty)
    }
}

impl Parse for PrefetchOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (memref, indices) = subscript(p)?;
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
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        let op = PrefetchOp {
            memref,
            indices,
            is_write: Attribute::Bool(is_write),
            locality_hint: Attribute::of_int(hint.into(), Type::int(32)),
            is_data_cache: Attribute::Bool(is_data_cache),
            memref_ty,
            indices_ty: Type::Index,
            attrs,
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
    }
}
