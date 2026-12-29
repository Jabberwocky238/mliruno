//! `NormalizeMemRefs`：带非恒等仿射映射布局的 memref 类型改成按映射展开后的恒等布局（MLIR 的 `-normalize-memrefs`，
//! `NormalizeMemRefs.cpp` 与 `affine::normalizeMemRefType`）。
//!
//! 新形状：映射在各维 `[0, 维长 - 1]` 上的取值范围，每个结果的上界 + 1（区间运算，覆盖分块映射用到的
//! 加、乘常量、`floordiv` / `mod` 常量）。下界为负、带符号、有动态维的映射不改。
//!
//! 目前只做外部函数（没有函数体）的签名，且函数没被引用（引用处的类型也得跟着改）；带函数体的函数要连同里面的
//! 访问一起改写（上游 `replaceAllMemRefUsesWith`），尚未移植。

use crate::consts::{CtxBuild, Signature};
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, ShapedKind, Ty, TypeData, Context, AttrTrait};
use mlirformat::{AffineBin as Bin, AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::func;
use mlircontext::StaticSingleAssignment;

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// memref 布局规范化
pub struct NormalizeMemRefs {
    behaviors: Behaviors,
}

impl NormalizeMemRefs {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Default for NormalizeMemRefs {
    fn default() -> Self {
        Self::new()
    }
}

impl Pass for NormalizeMemRefs {
    fn name(&self) -> &str {
        "normalize-memrefs"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let all: Vec<OpId> = ssa.op(op).preorder().collect();
        // 被调用到的函数名
        let used: Vec<String> = all
            .iter()
            .filter_map(|&o| ssa.op(o).get::<func::Call>())
            .filter_map(|c| match ctx.attr_data(c.callee) {
                AttrData::SymbolRef(p) => p.first().map(|s| String::from(ctx.sym_str(*s))),
                _ => None,
            })
            .collect();
        let funcs: Vec<OpId> = all.into_iter().filter(|&o| ssa.op(o).is::<func::FuncOp>()).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for f in funcs {
            let Some(mut x) = rw.ssa().op(f).get::<func::FuncOp>() else { continue };
            let external = rw.ssa().region(x.body).blocks().is_empty();
            if !external || used.contains(&x.sym_name) {
                continue;
            }
            let Some(sig) = Signature::of(ctx, x.function_type) else { continue };
            let mut sig = (*sig).clone();
            let mut changed = false;
            for t in sig.inputs.iter_mut().chain(sig.results.iter_mut()) {
                if let Some(n) = normalize(ctx, t) {
                    t = n;
                    changed = true;
                }
            }
            if changed {
                x.function_type = sig.ty(ctx);
                rw.update(f, &x);
            }
        }
        Ok(())
    }
}

/// 规范化后的类型；不用改或改不了为 `None`
fn normalize(ctx: &Context, t: Ty) -> Option<Ty> {
    let Some(s) = Shaped::of(t, ctx) else { return None };
    if s.kind != ShapedKind::MemRef {
        return None;
    }
    let layout = s.layout(ctx)?;
    if AffineMap::of(layout, ctx).is_some_and(|m| m.is_identity()) {
        return None;
    }
    let map = AffineMap::of(layout, ctx)?;
    let shape = Shaped::dims_of(t, ctx)?;
    if map.syms != 0 || shape.contains(&i64::MIN) || map.dims as usize != shape.len() {
        return None;
    }
    let ranges: Vec<(i64, i64)> = shape.iter().map(|&d| (0, d - 1)).collect();
    let mut new_shape = Vec::with_capacity(map.results.len());
    for e in &map.results {
        let (lo, hi) = range(e, &ranges)?;
        if lo < 0 {
            return None;
        }
        new_shape.push(hi + 1);
    }
    let mut n = ctx.tensor(&new_shape, (*s.elem).clone());
    if let Some(ns) = Shaped::of(mut n, ctx) {
        ns.kind = ShapedKind::MemRef;
        ns.extras = s.memory_space(ctx).into_iter().collect();
    }
    Some(n)
}

/// 表达式在各维取值范围上的取值范围（闭区间）
fn range(e: &AffineExpr, dims: &[(i64, i64)]) -> Option<(i64, i64)> {
    Some(match e {
        AffineExpr::Dim(d) => *dims.get(*d as usize)?,
        AffineExpr::Const(c) => (*c, *c),
        AffineExpr::Sym(_) => return None,
        AffineExpr::Bin(op, a, b) => {
            let (al, ah) = range(a, dims)?;
            match (op, &**b) {
                (Bin::Add, _) => {
                    let (bl, bh) = range(b, dims)?;
                    (al.checked_add(bl)?, ah.checked_add(bh)?)
                }
                (Bin::Mul, AffineExpr::Const(c)) => {
                    let (x, y) = (al.checked_mul(*c)?, ah.checked_mul(*c)?);
                    (x.min(y), x.max(y))
                }
                (Bin::FloorDiv, AffineExpr::Const(c)) if *c > 0 => (al.div_euclid(*c), ah.div_euclid(*c)),
                (Bin::CeilDiv, AffineExpr::Const(c)) if *c > 0 => ((al + c - 1).div_euclid(*c), (ah + c - 1).div_euclid(*c)),
                (Bin::Mod, AffineExpr::Const(c)) if *c > 0 => {
                    // 整段落在同一个周期里时取实际范围，否则 [0, c - 1]
                    if al >= 0 && al.div_euclid(*c) == ah.div_euclid(*c) { (al.rem_euclid(*c), ah.rem_euclid(*c)) } else { (0, c - 1) }
                }
                _ => return None,
            }
        }
    })
}
