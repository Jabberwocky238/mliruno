//! `TosaArithConstantToTosaConst`：静态形状张量的 `arith.constant` 换成 `tosa.const`（MLIR 的 `-tosa-arith-const-to-tosa-const`，
//! `Dialect/Tosa/Transforms/TosaArithConstantToConst.cpp`）。元素须是浮点、无符号位 / 无符号整数、量化类型或 `!tosa.mxint8`。

use functable::MultiThreadExecutor;
use mlircontext::{Dim, OpId, Signedness, Ty, TypeData};
use mlirformat::dialects::{arith, tosa};
use StaticSingleAssignment;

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
fn supported(elem: Ty) -> bool {
    match elem {
        TypeData::Float(_) => true,
        TypeData::Integer { signedness, .. } => *signedness != Signedness::Signed,
        TypeData::Extended(e) => e.name.starts_with("quant.") || e.name == "tosa.mxint8",
        _ => false,
    }
}

struct ArithConstantToTosaConst;

impl<'a> Rule<'a> for ArithConstantToTosaConst {
    type Root = arith::Constant;

    fn rewrite(&self, r: &arith::Constant, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let TypeData::Shaped(s) = rw.ssa().cfg().interners().legacy_type(r.result) else { return false };
        if s.kind != mlircontext::ShapedKind::Tensor || !rw.ssa().cfg().interners().legacy_type(r.result).dims().is_some_and(|d| !d.contains(&Dim::DYNAMIC)) || !supported(&s.elem) {
            return false;
        }
        // 值须是同类型的元素属性（`dense` / `dense_resource` / `sparse` 等）
        let AttrData::Builtin { ty: Some(ty), .. } = &r.value else { return false };
        if *ty != *rw.ssa().cfg().interners().legacy_type(r.result) {
            return false;
        }
        rw.replace_with(op, &tosa::ConstOp { values: r.value.clone(), output: rw.ssa().cfg().interners().legacy_ty(&rw.ssa().cfg().interners().legacy_type(r.result)), ..Default::default() })
    }
}
