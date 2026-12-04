#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.structured.split %t after 42 {dimension = 0} : !transform.any_op`, or
/// `after %p {..} : t, tp` (LinalgTransformOps.cpp): the inherent attributes but the chunk size in
/// the dictionary
#[mlir::op("transform.structured.split", custom, results(split_list))]
pub struct SplitOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(dynamic_chunk_sizes_ty)]
    pub dynamic_chunk_sizes: Vec<ValueId>,
    #[attr(int = "i64")]
    pub dimension: Attribute<'a>,
    #[attr(int = "i64")]
    pub static_chunk_sizes: Attribute<'a>,
    pub multiway: bool,
    pub target_ty: Type<'a>,
    pub dynamic_chunk_sizes_ty: Vec<Type<'a>>,
    pub split_list: Type<'a>,
}

impl Print for SplitOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.target)?;
        p.write_str(" after ")?;
        let dynamic = self.static_chunk_sizes.int().map_err(|_| fmt::Error)? == i64::MIN as i128;
        match self.dynamic_chunk_sizes.first() {
            Some(v) if dynamic => p.value(*v)?,
            _ => write!(p, "{}", self.static_chunk_sizes.int().map_err(|_| fmt::Error)?)?,
        }
        p.write_char(' ')?;
        let mut all = alloc::vec![NamedAttr::of("dimension", self.dimension.clone())];
        if self.multiway {
            all.push(NamedAttr { name: Str::Borrowed("multiway"), value: None });
        }
        all.extend(self.attrs.iter().cloned());
        all.sort_by(|a, b| a.name.cmp(&b.name));
        p.attr_dict("", &all, &[])?;
        write!(p, " : {}", self.target_ty)?;
        if let (true, Some(t)) = (dynamic, self.dynamic_chunk_sizes_ty.first()) {
            write!(p, ", {t}")?;
        }
        p.loc(&self.loc)
    }
}

impl Parse for SplitOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let target = p.value()?;
        p.expect_lit("after")?;
        p.ws();
        let i64_attr = |v: i128| Attribute::Int { lit: Str::Owned(alloc::format!("{v}")), ty: Some(Type::int(64)) };
        let (dynamic_chunk_sizes, static_chunk_sizes) = if p.at(b'%') {
            (alloc::vec![p.value()?], i64_attr(i64::MIN as i128))
        } else {
            let neg = p.eat("-");
            let n: i128 = p.number()?;
            (Vec::new(), i64_attr(if neg { -n } else { n }))
        };
        let mut attrs = p.opt_dict()?;
        p.expect(":")?;
        let target_ty = p.ty()?;
        let dynamic_chunk_sizes_ty = if dynamic_chunk_sizes.is_empty() {
            Vec::new()
        } else {
            p.expect(",")?;
            alloc::vec![p.ty()?]
        };
        let mut take = |name: &str| attrs.iter().position(|a| a.name == name).map(|i| attrs.remove(i));
        let dimension = match take("dimension").and_then(|a| a.value) {
            Some(a) => i64_attr(a.int().or_else(|e| p.err(e.0))?),
            None => return p.err("`transform.structured.split` needs `dimension`"),
        };
        let multiway = take("multiway").is_some();
        let op = SplitOp {
            target,
            dynamic_chunk_sizes,
            dimension,
            static_chunk_sizes,
            multiway,
            split_list: target_ty.clone(),
            target_ty,
            dynamic_chunk_sizes_ty,
            attrs,
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
    }
}
