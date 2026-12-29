use super::*;

use mlircontext::{Context, StaticSingleAssignment, Sym};
use crate::{Cursor, IRParse, IRPrint, ParseError, Printer};
use crate::traits::AsyncTy;

/// `async.execute [%dep, ..] (%v as %arg: !async.value<T>, ..) -> !async.value<R>, .. [attributes {..}] { .. }`
/// （上游手写的 `ExecuteOp::parse` / `print`）：第一个结果总是 `!async.token`；入口块参数写在 region 之前，
/// 类型是对应操作数解开的 `T`
#[mlir::op(
    "async.execute",
    traits(AutomaticAllocationScope, HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct ExecuteOp {
    pub dependencies: Vec<ValueId>,
    #[name = "bodyOperands"]
    pub body_operands: Vec<ValueId>,
    pub token: Ty,
    #[name = "bodyResults"]
    pub body_results: Vec<Ty>,
    #[name = "bodyRegion"]
    pub body_region: RegionId,
}

impl<'a> IRParse<'a> for ExecuteOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let token = Cursor::fixed_type(ssa.cfg().interners(), "!async.token");
        let mut dependencies = Vec::new();
        p.ws();
        if p.eat("[") {
            p.ws();
            if !p.at(b']') {
                dependencies = p.values(ssa)?;
            }
            p.expect("]")?;
            for &d in &dependencies {
                p.typed(ssa, d, token);
            }
        }
        let mut body_operands = Vec::new();
        let mut args: Vec<(Sym, Ty, Option<Sym>)> = Vec::new();
        p.ws();
        if p.eat("(") && !p.eat(")") {
            loop {
                p.ws();
                let v = p.value(ssa)?;
                p.ws();
                if !p.eat_kw("as") {
                    return p.err("expected 'as'");
                }
                p.ws();
                let name = p.value_name()?;
                p.expect(":")?;
                let ty = p.ty()?;
                let inner = AsyncTy::unwrapped(ssa.cfg().interners(), ty).unwrap_or(ty);
                p.typed(ssa, v, ty);
                body_operands.push(v);
                args.push((name, inner, None));
                p.ws();
                if !p.eat(",") {
                    break;
                }
            }
            p.expect(")")?;
        }
        p.ws();
        let body_results: Vec<Ty> = if p.eat("->") { p.arrow_types()? } else { Vec::new() };
        let attrs = p.opt_attributes()?;
        p.ws();
        let body_region = p.region_with_entry(ctx, ssa, args)?;
        Ok(ExecuteOp { dependencies, body_operands, token, body_results, body_region, attrs })
    }
}

impl IRPrint for ExecuteOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);


    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = String::new();
        if !self.dependencies.is_empty() {
            out.push_str(&alloc::format!(" [{}]", p.values(&self.dependencies)));
        }
        if !self.body_operands.is_empty() {
            let entry = ssa.region(self.body_region).blocks().first().copied();
            let args = entry.map(|b| ssa.block(b).args().to_vec()).unwrap_or_default();
            let items: Vec<String> = self
                .body_operands
                .iter()
                .enumerate()
                .map(|(i, &v)| alloc::format!("{} as {}: {}", p.value(v), args.get(i).map(|&a| p.value(a)).unwrap_or_default(), Printer::type_text(ssa.cfg().interners(), ssa.value(v).ty())))
                .collect();
            out.push_str(&alloc::format!(" ({})", items.join(", ")));
        }
        let body_results = Printer::types_text(ssa.cfg().interners(), self.body_results.iter().copied());
        match self.body_results.len() {
            0 => {}
            1 => out.push_str(&alloc::format!(" -> {body_results}")),
            _ => out.push_str(&alloc::format!(" -> ({body_results})")),
        }
        out.push_str(&p.attributes(ssa.cfg().interners(), &self.attrs, &[]));
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.body_region, false));
        out
    }
}

impl ExecuteOp {
    /// 上游 `getAsmResultNames`（ODS 的结果名）：`%token`、`%bodyResults`
    fn result_names(&self, _ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        // 给了名字的开一组，`None` 接在前一组后面：`%token, %bodyResults:N`
        let mut names = alloc::vec![Some(String::from("token"))];
        names.extend(self.body_results.iter().enumerate().map(|(i, _)| (i == 0).then(|| String::from("bodyResults"))));
        names
    }
}
