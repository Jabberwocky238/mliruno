use super::*;

use mlircontext::{Attr, AttrData};
use crate::Const;

/// `affine.prefetch %m[%i + 1], read|write, locality<3>, data|instr {attrs} : memref<..>`
#[mlir::op(
    "affine.prefetch",
    traits(AnyMemRef(memref), Index(indices))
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
    pub map: Attr,
}

impl<'a> IRParse<'a> for PrefetchOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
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
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        p.typed(ssa, memref, memref_ty);
        let ctx = ssa.ctx();
        let flag = |b| ctx.attr(AttrData::Bool(b));
        Ok(PrefetchOp { memref, indices, is_write: flag(is_write), locality_hint: Const::int_attr(ctx, hint, Ty::I32), is_data_cache: flag(is_data_cache), map, attrs })
    }
}

impl IRPrint for PrefetchOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let ctx = ssa.ctx();
        let access = show_access(p, ctx, self.map, &self.indices);
        let on = |a| *ctx.attr_data(a) == AttrData::Bool(true);
        let rw = if on(self.is_write) { "write" } else { "read" };
        let cache = if on(self.is_data_cache) { "data" } else { "instr" };
        let hint = ctx.attr_data(self.locality_hint).as_i64().map_or_else(|| Printer::attr_text(ctx, self.locality_hint), |v| v.to_string());
        format!(" {}{access}, {rw}, locality<{hint}>, {cache}{} : {}", p.value(self.memref), p.attr_dict(ctx, &self.attrs, &[]), Printer::type_text(ctx, ssa.value(self.memref).ty()))
    }
}
