//! `TosaArithConstantToTosaConst`：静态形状张量的 `arith.constant` 换成 `tosa.const`（MLIR 的 `-tosa-arith-const-to-tosa-const`，
//! `Dialect/Tosa/Transforms/TosaArithConstantToConst.cpp`）。元素须是浮点、无符号位 / 无符号整数、量化类型或 `!tosa.mxint8`。

use mlirformat::Shaped;
use functable::MultiThreadExecutor;
use mlircontext::{OpId, Signedness, Ty, TypeData, AttrData, Context, TypeTrait};
use mlirformat::dialects::{arith, tosa};
use mlircontext::StaticSingleAssignment;

use crate::passes::Canonicalize;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

pub struct TosaArithConstantToTosaConst {
    driver: Canonicalize,
}

impl Default for TosaArithConstantToTosaConst {
    fn default() -> Self {
        Self::new()
    }
}

impl TosaArithConstantToTosaConst {
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        rules.add(ArithConstantToTosaConst);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl Pass for TosaArithConstantToTosaConst {
    fn name(&self) -> &str {
        "tosa-arith-const-to-tosa-const"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// `tosa.const` 能直接表示的元素类型
fn supported(ctx: &Context, elem: Ty) -> bool {
    match ctx.ty_data(elem) {
        TypeData::Float(_) => true,
        TypeData::Integer { signedness, .. } => *signedness != Signedness::Signed,
        TypeData::Extended { name, .. } => ctx.sym_str(*name).starts_with("quant.") || tosa::MXInt8Type::of(elem, ctx).is_some(),
        _ => false,
    }
}

struct ArithConstantToTosaConst;

impl<'a> Rule<'a> for ArithConstantToTosaConst {
    type Root = arith::Constant;

    fn rewrite(&self, r: &arith::Constant, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(s) = Shaped::of(r.result, ctx) else { return false };
        if s.kind != mlircontext::ShapedKind::Tensor || !Shaped::dims_of(r.result, ctx).is_some_and(|d| !d.contains(&Shaped::DYNAMIC)) || !supported(ctx, s.elem) {
            return false;
        }
        // 值须是同类型的元素属性（`dense` / `dense_resource` / `sparse` 等）
        let AttrData::Builtin { ty: Some(ty), .. } = ctx.attr_data(r.value) else { return false };
        if *ty != r.result {
            return false;
        }
        rw.replace_with(op, &tosa::ConstOp { values: r.value.clone(), output: r.result, ..Default::default() })
    }
}
