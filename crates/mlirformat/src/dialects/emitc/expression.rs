use super::*;

/// `emitc.expression %a, %b [noinline] : (ta, tb) -> t { .. }`：操作数互不相同时 region 的入口块参数与操作数同名
/// （上游 `shadowRegionArgs`，入口块不写参数），否则写出入口块参数。同上游，打印时不写 `noinline`
#[mlir::op(
    "emitc.expression",
    default_dialect = "emitc",
    traits(HasOnlyGraphRegion, IsIsolatedFromAbove, SingleBlock)
)]
pub struct ExpressionOp {
    pub defs: Vec<ValueId>,
    pub do_not_inline: bool,
    pub result: Ty,
    pub region: RegionId,
}

impl ExpressionOp {
    fn unique_defs(&self) -> bool {
        self.defs.iter().enumerate().all(|(i, v)| !self.defs[..i].contains(v))
    }
}

impl<'a> IRParse<'a> for ExpressionOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.ws();
        // 先只读名字（遮蔽要用），再回去按作用域读值
        let start = p.pos();
        let mut names = Vec::new();
        while p.at(b'%') {
            names.push(p.value_name()?);
            if !p.eat(",") {
                break;
            }
        }
        p.seek(start);
        let defs = p.values(ssa)?;
        let do_not_inline = p.eat_kw("noinline");
        p.expect(":")?;
        let fty = p.fn_ty()?;
        if fty.inputs.len() != defs.len() {
            return p.err("expected function type");
        }
        let Ok([result]) = <[Type<'a>; 1]>::try_from(fty.results) else { return p.err("expected single return type") };
        for (&v, t) in defs.iter().zip(&fty.inputs) {
            p.typed(ssa, v, t.clone());
        }
        let unique = defs.iter().enumerate().all(|(i, v)| !defs[..i].contains(v));
        p.ws();
        let region = if unique {
            let args = names.into_iter().zip(fty.inputs).map(|(n, t)| (n, t, None)).collect();
            p.region_with_entry(ctx, ssa, args)?
        } else {
            p.region(ctx, ssa)?
        };
        Ok(ExpressionOp { defs, do_not_inline, result: ssa.interners().legacy_ty(&result), region, attrs: Vec::new() })
    }
}

impl IRPrint for ExpressionOp {
    const SHADOW_ARGS: Option<crate::ShadowArgsFn<Self>> = Some(Self::shadow_args);

    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = String::from(" ");
        out.push_str(&p.values(&self.defs));
        // 同上游 print：不写 noinline
        let inputs: Vec<String> = self.defs.iter().map(|&v| format!("{}", ssa.value(v).ty())).collect();
        out.push_str(&format!(" : ({}) -> {} ", inputs.join(", "), ssa.interners().legacy_type(self.result)));
        out.push_str(&p.region(ctx, ssa, self.region, !self.unique_defs()));
        out
    }
}

impl ExpressionOp {
    fn shadow_args(&self, _: &SsaCfg<'_>, region: usize) -> Vec<ValueId> {
        if region == 0 && self.unique_defs() { self.defs.clone() } else { Vec::new() }
    }
}
