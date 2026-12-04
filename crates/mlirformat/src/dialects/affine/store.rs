#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[doc = "`affine.store %v, %A[%i + 1]`: the value stored where the map says."]
#[mlir::op("affine.store", custom, results(), traits(MemRefsNormalizable), effects(write(operand = 1)))]
pub struct Store<'a> {
    #[slot(result, name = "value")]
    pub value: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub map: Attribute<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(el = memref_ty)]
    pub result: Type<'a>,
}

impl Print for Store<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let body =
            {
                let alias = |n: &str| p.alias(n).map(String::from);
                map_body(&self.map, &alias)
            };
        let shown =
            body.as_deref().and_then(|b|
                        Map::try_from(b).ok()).filter(|m|
                    m.syms.as_ref().is_none_or(Vec::is_empty) &&
                        m.dims.len() == self.indices.len());
        let Some(map) = shown else { return self.print_generic(p); };
        let texts = indices::texts(p, &self.indices);
        let list = indices::write(&map, &texts);
        if indices::read(&list) !=
                Some((body.clone().unwrap_or_default(), texts)) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.value)?;
        p.write_str(", ")?;
        p.value(self.memref)?;
        write!(p, "[{list}]")?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.memref_ty)
    }
}

impl Parse for Store<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let value = { let v = p.value()?; p.expect(",")?; v };
        let memref = p.value()?;
        let list = p.group()?;
        let inner = list.get(1..list.len() - 1).unwrap_or_default();
        let Some((body, names)) =
            indices::read(inner) else { return p.err("affine index list") };
        let named =
            p.alias_named(&format!("affine_map<{body}>")).map(String::from);
        let map = indices::attr(&body, named);
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        let Some(Shaped { elem, .. }) =
            memref_ty.shaped() else {
                return p.err("affine memory op: a memref type")
            };
        let result = (**elem).clone();
        let mut indices = Vec::new();
        for n in &names {
            match p.value_named(n) {
                Some(v) => indices.push(v),
                None => return p.err("affine index list: an operand"),
            }
        }
        let op =
            Store {
                value,
                memref,
                indices,
                map,
                memref_ty: memref_ty.clone(),
                indices_ty: Type::Index,
                result,
                attrs,
                loc: p.opt_loc()?,
            };
        Self::owned(op, p)
    }
}
