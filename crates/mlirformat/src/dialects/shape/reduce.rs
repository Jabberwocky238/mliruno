use super::*;

use alloc::format;
use mlircontext::{Context, IntoStatic};

use crate::{Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

/// `shape.reduce(%shape, %init, ..) : 形状类型 [-> 结果类型] { .. } [{attrs}]`：对形状的每一维累积（上游手写的
/// `ReduceOp::parse` / `print`）。初值的类型就是结果类型；region 的入口块参数（维序号、维长、累积值）照写
#[mlir::op(
    "shape.reduce",
    traits(SingleBlock)
)]
pub struct ReduceOp {
    pub shape: ValueId,
    #[name = "initVals"]
    pub init_vals: Vec<ValueId>,
    pub result: Vec<Ty>,
    pub region: RegionId,
}

impl<'a> IRParse<'a> for ReduceOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.expect("(")?;
        let operands = p.values(ssa)?;
        p.expect(")")?;
        let Some((&shape, init_vals)) = operands.split_first() else { return p.err("expected shape operand") };
        p.expect(":")?;
        let shape_ty = p.ty()?;
        let result = if p.eat("->") { p.arrow_types()? } else { Vec::new() };
        if result.len() != init_vals.len() {
            return p.err("expected as many result types as initial values");
        }
        p.typed(ssa, shape, shape_ty);
        for (&v, t) in init_vals.iter().zip(&result) {
            p.typed(ssa, v, t.clone());
        }
        p.ws();
        let region = p.region(ctx, ssa)?;
        p.ws();
        let attrs = p.opt_dict()?.into_iter().map(|a| a.into_static()).collect();
        Ok(ReduceOp { shape, init_vals: init_vals.to_vec(), result: result.iter().map(|t| ssa.interners().legacy_ty(t)).collect(), region, attrs })
    }
}

impl IRPrint for ReduceOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut operands = alloc::vec![self.shape];
        operands.extend_from_slice(&self.init_vals);
        let mut out = format!("({}) : {}", p.values(&operands), ssa.value(self.shape).ty());
        let itn = ssa.interners();
        match &self.result[..] {
            [] => {}
            [t] => out.push_str(&format!(" -> {}", itn.legacy_type(*t))),
            ts => out.push_str(&format!(" -> ({})", ts.iter().map(|&t| format!("{}", itn.legacy_type(t))).collect::<Vec<_>>().join(", "))),
        }
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.region, true));
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }
}
