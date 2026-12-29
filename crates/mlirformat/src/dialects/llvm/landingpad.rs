use super::*;

/// `llvm.landingpad cleanup? (catch %v : t)* (filter %v : !llvm.array<..>)* attr-dict : type`。
/// 手写，照 MLIR `LandingpadOp::parse` / `print`：数组类型的子句打印成 `filter`，其余为 `catch`。
#[mlir::op(
    "llvm.landingpad",
    traits(LLVM_Type(operand, res)),
    verify(Landingpad(operand, cleanup))
)]
pub struct LandingpadOp {
    pub operand: Vec<ValueId>,
    pub cleanup: bool,
    pub res: Ty,
}

impl<'a> IRParse<'a> for LandingpadOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let cleanup = p.eat_kw("cleanup");
        let mut operand = Vec::new();
        while p.eat("(") {
            if !p.eat_kw("catch") && !p.eat_kw("filter") {
                return p.err("expected 'catch' or 'filter'");
            }
            let v = p.value(ssa)?;
            p.expect(":")?;
            let t = p.ty()?.into_static();
            p.typed(ssa, v, t);
            p.expect(")")?;
            operand.push(v);
        }
        let mut attrs: Vec<NamedAttr<'static>> = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        attrs.retain(|a| &*a.name != "cleanup");
        p.expect(":")?;
        let res = p.ty()?.into_static();
        Ok(LandingpadOp { operand, cleanup, res: ssa.interners().legacy_ty(&res), attrs })
    }
}

impl IRPrint for LandingpadOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = String::from(if self.cleanup { " cleanup " } else { " " });
        for &v in &self.operand {
            let t = ssa.value(v).ty();
            let filter = matches!(t, Type::Extended(e) if &*e.name == "llvm.array");
            out.push_str(&alloc::format!("({} {} : {t}) ", if filter { "filter" } else { "catch" }, p.value(v)));
        }
        let dict = p.attr_dict(&self.attrs, &[]);
        // attr-dict 自带前导空格；子句后已有空格
        out.push_str(dict.trim_start());
        if !dict.is_empty() {
            out.push(' ');
        }
        out.push_str(&alloc::format!(": {}", ssa.interners().legacy_type(self.res)));
        out
    }
}
