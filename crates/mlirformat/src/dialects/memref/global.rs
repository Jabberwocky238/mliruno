use super::*;

use mlircontext::{Attr, AttrData, Interners, TypeData};

use crate::{Body, Const};

/// `memref.global ["private"] [constant] @name : memref<..> [= uninitialized | = dense<..>] {attrs}`
///
/// 初值在 custom 形式里不带类型，类型是 memref 对应的 tensor（MLIR 的 `getTensorTypeFromMemRefType`）；
/// `uninitialized` 存成 unit 属性。
#[mlir::op(
    "memref.global",
    traits(Global(type_, initial_value))
)]
pub struct GlobalOp {
    pub sym_name: String,
    pub sym_visibility: Option<String>,
    #[name = "type"]
    #[attr]
    pub type_: Ty,
    pub initial_value: Option<Attr>,
    pub constant: bool,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
}

/// memref 类型对应的 tensor 类型：同形状、同元素，去掉布局与内存空间
fn tensor_of(itn: &Interners, t: Ty) -> Ty {
    match crate::Shaped::memref(t, itn) {
        Some(s) => itn.ty(TypeData::Shaped { kind: mlircontext::ShapedKind::Tensor, shape: s.shape.map(Into::into), elem: s.elem, extras: Default::default() }),
        None => t,
    }
}

impl<'a> IRParse<'a> for GlobalOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.ws();
        let sym_visibility = if p.peek() == Some(b'"') { Some(p.string()?) } else { None };
        let constant = p.eat_kw("constant");
        p.ws();
        let sym_name = String::from(p.symbol_name()?);
        p.expect(":")?;
        let type_ = p.ty()?;
        let itn = ssa.cfg().interners();
        let mut initial_value = None;
        if p.eat("=") {
            initial_value = Some(if p.eat_kw("uninitialized") {
                Attr::UNIT
            } else {
                let a = p.attr_bare()?;
                match itn.attr_data(a) {
                    AttrData::Builtin { ty: None, .. } => {
                        let a = Body::retyped(itn, a, Some(tensor_of(itn, type_)));
                        // 同 MLIR：dense 初值按元素值打印（splat、浮点 APFloat 写法）
                        Const::of(itn, a).map_or(a, |c| c.into_attr(itn))
                    }
                    _ => a,
                }
            });
        }
        let mut alignment = None;
        let mut attrs = Vec::new();
        for (n, a) in p.opt_dict()? {
            if itn.sym_str(n) == "alignment" {
                alignment = (a != Attr::UNIT).then_some(a);
            } else {
                attrs.push((n, a));
            }
        }
        Ok(GlobalOp { sym_name, sym_visibility, type_, initial_value, constant, alignment, attrs })
    }
}

impl IRPrint for GlobalOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let mut out = String::new();
        if let Some(v) = &self.sym_visibility {
            out.push_str(&format!(" {}", Printer::quoted(v)));
        }
        if self.constant {
            out.push_str(" constant");
        }
        out.push_str(&format!(" {} : {}", Printer::symbol_text(&self.sym_name), Printer::type_text(itn, self.type_)));
        match self.initial_value {
            None => {}
            Some(a) if a == Attr::UNIT => out.push_str(" = uninitialized"),
            Some(a) => out.push_str(&format!(" = {}", Printer::attr_untyped(itn, a))),
        }
        let mut attrs = self.attrs.clone();
        if let Some(a) = self.alignment {
            attrs.push((itn.sym("alignment"), a));
            attrs.sort_by(|a, b| itn.sym_str(a.0).cmp(itn.sym_str(b.0)));
        }
        out.push_str(&p.attr_dict(itn, &attrs, &[]));
        out
    }
}

/// 符号：`private` 的全局量按 `internal`，否则 `external`
impl crate::Symbol for GlobalOp {
    #[inline]
    fn name<'s>(&'s self, _: &'s mlircontext::Interners) -> &'s str {
        &self.sym_name
    }

    #[inline]
    fn visibility(&self, _: &mlircontext::Interners) -> crate::SymbolVisibility {
        crate::SymbolVisibility::from_word(self.sym_visibility.as_deref())
    }

    #[inline]
    fn linkage(&self, itn: &mlircontext::Interners) -> crate::Linkage {
        if self.visibility(itn) == crate::SymbolVisibility::Private { crate::Linkage::Internal } else { crate::Linkage::External }
    }
}
