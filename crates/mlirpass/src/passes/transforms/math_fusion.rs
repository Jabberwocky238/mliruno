//! 两个 math 合并 pass（贪心改写）：
//!
//! - `MathUpliftToFma`（MLIR 的 `-math-uplift-to-fma`，`UpliftToFMA.cpp`）：`addf(mulf(a, b), c)`（加法两边可换）
//!   两个都带 `contract` 时换成 `math.fma a, b, c`，fastmath 取两者的交；
//! - `MathSincosFusion`（MLIR 的 `-math-sincos-fusion`，`SincosFusion.cpp`）：同块里操作数与 fastmath 都相同的
//!   `math.sin` / `math.cos` 合成一个 `math.sincos`，建在两者中靠前的位置。

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, OpId, Str};
use mlirformat::dialects::{arith, math};
use mlirformat::{Exec, SsaCfg};

use super::Canonicalize;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// arith fastmath 标志的次序（`fast` 是全部）
const FLAGS: [&str; 7] = ["reassoc", "nnan", "ninf", "nsz", "arcp", "contract", "afn"];

/// fastmath 属性的标志位
fn flags(a: &Option<Attribute<'_>>) -> u8 {
    let Some(Attribute::Extended { ext, .. }) = a else { return 0 };
    let Some(inner) = ext.body.as_deref().and_then(|b| b.strip_prefix('<')?.strip_suffix('>')) else { return 0 };
    inner.split(',').map(str::trim).fold(0, |acc, w| {
        acc | match w {
            "fast" => 0x7f,
            w => FLAGS.iter().position(|f| *f == w).map_or(0, |i| 1 << i),
        }
    })
}

/// 标志位做成 `#arith.fastmath<..>`；没有标志为 `None`（缺省不写）
fn fastmath(bits: u8) -> Option<Attribute<'static>> {
    if bits == 0 {
        return None;
    }
    let body = if bits == 0x7f { String::from("<fast>") } else { alloc::format!("<{}>", FLAGS.iter().enumerate().filter(|(i, _)| bits & (1 << i) != 0).map(|(_, f)| *f).collect::<Vec<_>>().join(",")) };
    Some(Attribute::Extended { ext: Box::new(Extended { name: Str::from("arith.fastmath"), body: Some(Str::from(body)), params: Vec::new() }), ty: None })
}

const CONTRACT: u8 = 1 << 5;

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

impl Pass for MathUpliftToFma {
    fn name(&self) -> &str {
        "math-uplift-to-fma"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

struct UpliftFma;

impl<'a> Rule<'a> for UpliftFma {
    type Root = arith::AddF;

    fn rewrite(&self, r: &arith::AddF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let add = flags(&r.fastmath);
        if add & CONTRACT == 0 {
            return false;
        }
        let (m, c) = match rw.ssa().value(r.lhs).defining::<arith::MulF>() {
            Some(m) => (m, r.rhs),
            None => match rw.ssa().value(r.rhs).defining::<arith::MulF>() {
                Some(m) => (m, r.lhs),
                None => return false,
            },
        };
        let mul = flags(&m.fastmath);
        if mul & CONTRACT == 0 {
            return false;
        }
        rw.replace_with(op, &math::FmaOp { a: m.lhs, b: m.rhs, c, fastmath: fastmath(add & mul), result: rw.ssa().interners().legacy_ty(&r.result), ..Default::default() })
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

impl Pass for MathSincosFusion {
    fn name(&self) -> &str {
        "math-sincos-fusion"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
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
        let sin_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.result));
        let cos_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.result));
        let s = rw.create(&math::SincosOp { operand: r.operand, fastmath: r.fastmath.clone(), sin: sin_ty, cos: cos_ty, ..Default::default() }, first);
        let (sv, cv) = (rw.ssa().op(s).result(0), rw.ssa().op(s).result(1));
        rw.replace(op, &[sv]);
        rw.replace(cos, &[cv]);
        true
    }
}
