//! 两个 math 合并 pass（贪心改写）：
//!
//! - `MathUpliftToFma`（MLIR 的 `-math-uplift-to-fma`，`UpliftToFMA.cpp`）：`addf(mulf(a, b), c)`（加法两边可换）
//!   两个都带 `contract` 时换成 `math.fma a, b, c`，fastmath 取两者的交；
//! - `MathSincosFusion`（MLIR 的 `-math-sincos-fusion`，`SincosFusion.cpp`）：同块里操作数与 fastmath 都相同的
//!   `math.sin` / `math.cos` 合成一个 `math.sincos`，建在两者中靠前的位置。

use alloc::vec::Vec;

use functable::Executor;
use mlircontext::OpId;
use mlirformat::dialects::{arith, math};
use mlircontext::StaticSingleAssignment;

use super::Canonicalize;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

use arith::FastMathFlags;

/// `addf` 与 `mulf` 合成 `math.fma`
pub struct MathUpliftToFma {
    driver: Canonicalize,
}

impl Default for MathUpliftToFma {
    fn default() -> Self {
        let mut driver = Canonicalize::new();
        let mut t = RuleTable::new();
        t.add(UpliftFma);
        *driver.rules_mut() = t;
        Self { driver }
    }
}

impl<E: Executor + Sync> Pass<E> for MathUpliftToFma {
    fn name(&self) -> &str {
        "math-uplift-to-fma"
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        self.driver.run((exec, cx), ssa, op)
    }
}

struct UpliftFma;

impl<'a> Rule<'a> for UpliftFma {
    type Root = arith::AddF;

    fn rewrite(&self, r: &arith::AddF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let add = r.fastmath.unwrap_or_default();
        if !add.contains(FastMathFlags::contract) {
            return false;
        }
        let (m, c) = match rw.ssa().value(r.lhs).defining::<arith::MulF>() {
            Some(m) => (m, r.rhs),
            None => match rw.ssa().value(r.rhs).defining::<arith::MulF>() {
                Some(m) => (m, r.lhs),
                None => return false,
            },
        };
        let mul = m.fastmath.unwrap_or_default();
        if !mul.contains(FastMathFlags::contract) {
            return false;
        }
        rw.replace_with(op, &math::FmaOp { a: m.lhs, b: m.rhs, c, fastmath: Some(add & mul).filter(|f| !f.is_empty()), result: r.result, ..Default::default() })
    }
}

/// `math.sin` 与 `math.cos` 合成 `math.sincos`
pub struct MathSincosFusion {
    driver: Canonicalize,
}

impl Default for MathSincosFusion {
    fn default() -> Self {
        let mut driver = Canonicalize::new();
        let mut t = RuleTable::new();
        t.add(SincosFusion);
        *driver.rules_mut() = t;
        Self { driver }
    }
}

impl<E: Executor + Sync> Pass<E> for MathSincosFusion {
    fn name(&self) -> &str {
        "math-sincos-fusion"
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        self.driver.run((exec, cx), ssa, op)
    }
}

struct SincosFusion;

impl<'a> Rule<'a> for SincosFusion {
    type Root = math::SinOp;

    fn rewrite(&self, r: &math::SinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(b) = ssa.op(op).parent_block() else { return false };
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let Some(cos) = ops.iter().copied().find(|&o| ssa.op(o).get::<math::CosOp>().is_some_and(|c| c.operand == r.operand && c.fastmath == r.fastmath)) else {
            return false;
        };
        let sin_at = ops.iter().position(|&o| o == op);
        let cos_at = ops.iter().position(|&o| o == cos);
        let first = if sin_at < cos_at { op } else { cos };
        let sin_ty = r.result;
        let cos_ty = r.result;
        let s = rw.create(&math::SincosOp { operand: r.operand, fastmath: r.fastmath.clone(), sin: sin_ty, cos: cos_ty, ..Default::default() }, first);
        let (sv, cv) = (rw.ssa().op(s).results()[0], rw.ssa().op(s).results()[1]);
        rw.replace(op, &[sv]);
        rw.replace(cos, &[cv]);
        true
    }
}
