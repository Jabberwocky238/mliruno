use super::*;

use mlircontext::{TypeData, Interners};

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
    pub initial_value: Option<Attribute<'static>>,
    pub constant: bool,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
}

/// memref 类型对应的 tensor 类型：同形状、同元素，去掉布局与内存空间
fn tensor_of(itn: &Interners, t: Ty) -> Ty {
    match crate::Shaped::memref(t, itn) {
        Some(s) => itn.ty(TypeData::Shaped { kind: mlircontext::ShapedKind::Tensor, shape: s.shape.map(Into::into), elem: s.elem, extras: Default::default() }),
        None => t,
    }
}

impl<'a> IRParse<'a> for GlobalOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.ws();
        let sym_visibility = if p.peek() == Some(b'"') { Some(String::from(p.string()?)) } else { None };
        let constant = p.eat_kw("constant");
        p.ws();
        let sym_name = String::from(p.symbol_name()?);
        p.expect(":")?;
        let type_ = p.ty()?;
        let itn = ssa.interners();
        let mut initial_value = None;
        if p.eat("=") {
            initial_value = Some(if p.eat_kw("uninitialized") {
                Attribute::Unit
            } else {
                match p.attr_bare()?.into_static() {
                    Attribute::Builtin { name, body, ty: None } => {
                        let a = Attribute::Builtin { name, body, ty: Some(itn.legacy_type(tensor_of(itn, type_)).clone()) };
                        // 同 MLIR：dense 初值按元素值打印（splat、浮点 APFloat 写法）
                        match mlircontext::Const::try_from(&a) {
                            Ok(c) => c.into(),
                            Err(()) => a,
                        }
                    }
                    a => a,
                }
            });
        }
        let mut alignment = None;
        let mut attrs = Vec::new();
        for a in p.opt_dict()? {
            if &*a.name == "alignment" {
                alignment = a.value.map(IntoStatic::into_static);
            } else {
                attrs.push(a.into_static());
            }
        }
        Ok(GlobalOp { sym_name, sym_visibility, type_, initial_value, constant, alignment, attrs })
    }
}

impl IRPrint for GlobalOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = String::new();
        if let Some(v) = &self.sym_visibility {
            out.push_str(&format!(" \"{v}\""));
        }
        if self.constant {
            out.push_str(" constant");
        }
        out.push_str(&format!(" {} : {}", crate::Printer::symbol_text(&self.sym_name), crate::Printer::type_text(ssa.interners(), self.type_)));
        match &self.initial_value {
            None => {}
            Some(Attribute::Unit) => out.push_str(" = uninitialized"),
            Some(a) => out.push_str(&format!(" = {}", a.clone().untyped())),
        }
        let mut attrs = self.attrs.clone();
        if let Some(a) = &self.alignment {
            attrs.push(mlircontext::NamedAttr::of("alignment", a.clone()));
            attrs.sort_by(|a, b| a.name.cmp(&b.name));
        }
        out.push_str(&p.attr_dict(&attrs, &[]));
        out
    }
}

/// 符号：`private` 的全局量按 `internal`，否则 `external`
impl crate::Symbol for GlobalOp {
    #[inline]
    fn name(&self) -> &str {
        &self.sym_name
    }

    #[inline]
    fn visibility(&self) -> crate::SymbolVisibility {
        crate::SymbolVisibility::from_word(self.sym_visibility.as_deref())
    }

    #[inline]
    fn linkage(&self) -> crate::Linkage {
        if self.visibility() == crate::SymbolVisibility::Private { crate::Linkage::Internal } else { crate::Linkage::External }
    }
}
