//! 把浮点运算扩到更宽的类型上算，两个 pass 共用：
//!
//! - `ArithEmulateUnsupportedFloats`（MLIR 的 `-arith-emulate-unsupported-floats`，`EmulateUnsupportedFloats.cpp`）：
//!   `source-types` 里的类型换成 `target-type`；作用于 arith op（`bitcast` / `extf` / `truncf` / `constant` / `select`
//!   除外）与几个 vector 归约 / 乘加类 op；
//! - `MathExtendToSupportedTypes`（MLIR 的 `-math-extend-to-supported-types`，`ExtendToSupportedTypes.cpp`）：
//!   f32、f64 与 `extra-types` 以外的浮点类型换成 `target-type`；作用于 math op（`math.fma` 除外）。
//!
//! 操作数先 `arith.extf`（`fastmath<contract>`，每个值只扩一次，建在值的定义之后），同名同属性的 op 在目标类型上算，
//! 结果再 `arith.truncf`（`fastmath<contract>`）回原类型。带 region 的 op 不动。

use mlirformat::Shaped;
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, TypeData, FloatKind, OpId, Sym, Ty, ValueId, Context};
use mlirformat::dialects::arith;
use mlircontext::{At, Def, Mapping, StaticSingleAssignment};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 哪些类型要扩、作用于哪些 op
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    /// `kinds` 是不支持的类型；arith 与 vector 归约类 op
    Arith,
    /// `kinds` 是支持的类型（其余浮点都扩）；math op
    Math,
}

/// 共用的扩宽流程
struct Widening {
    scope: Scope,
    kinds: Vec<FloatKind>,
    target: FloatKind,
    behaviors: Behaviors,
}

fn parse_kind(s: &str) -> Result<FloatKind, String> {
    FloatKind::try_from(s).map_err(|()| alloc::format!("could not map type '{s}' to a known floating-point type"))
}

impl Widening {
    fn widens(&self, k: FloatKind) -> bool {
        match self.scope {
            Scope::Arith => self.kinds.contains(&k),
            Scope::Math => !self.kinds.contains(&k),
        }
    }

    /// 换成目标类型（元素类型也换）；不涉及时为 `None`
    fn convert(&self, ctx: &Context, t: Ty) -> Option<Ty> {
        match ctx.ty_data(t) {
            TypeData::Float(k) if self.widens(*k) => Some(ctx.ty(TypeData::Float(self.target))),
            _ if let Some(_s) = Shaped::of(t, ctx) => match ctx.ty_data(ctx.elem(t)) {
                TypeData::Float(k) if self.widens(*k) => Some(Shaped::with_elem(t, ctx.ty(TypeData::Float(self.target)), ctx)),
                _ => None,
            },
            _ => None,
        }
    }

    /// 要扩宽的 op
    fn candidate(&self, name: &str) -> bool {
        match (self.scope, name.split_once('.')) {
            (Scope::Arith, Some(("arith", m))) => !matches!(m, "bitcast" | "extf" | "truncf" | "constant" | "select"),
            (Scope::Arith, Some(("vector", m))) => matches!(m, "contract" | "reduction" | "multi_reduction" | "fma" | "outerproduct" | "scan"),
            (Scope::Math, Some(("math", m))) => m != "fma",
            _ => false,
        }
    }
}

/// 在 `target` 上模拟不支持的浮点类型的 arith 运算
pub struct ArithEmulateUnsupportedFloats(Widening);

impl ArithEmulateUnsupportedFloats {
    /// 类型名不认识、或目标类型也在源类型里时报错
    pub fn new(sources: &[&str], target: &str) -> Result<Self, String> {
        let target = parse_kind(target)?;
        let kinds = sources.iter().map(|s| parse_kind(s)).collect::<Result<Vec<_>, _>>()?;
        if kinds.contains(&target) {
            return Err(String::from("target type cannot be an unsupported source type"));
        }
        Ok(Self(Widening { scope: Scope::Arith, kinds, target, behaviors: Behaviors::upstream() }))
    }
}

/// math 运算里 f32、f64（与 `extra`）以外的浮点类型扩到 `target` 上算
pub struct MathExtendToSupportedTypes(Widening);

impl MathExtendToSupportedTypes {
    pub fn new(extra: &[&str], target: &str) -> Result<Self, String> {
        let target = parse_kind(target)?;
        let mut kinds = extra.iter().map(|s| parse_kind(s)).collect::<Result<Vec<_>, _>>()?;
        kinds.extend([FloatKind::F64, FloatKind::F32]);
        Ok(Self(Widening { scope: Scope::Math, kinds, target, behaviors: Behaviors::upstream() }))
    }
}

impl Pass for MathExtendToSupportedTypes {
    fn name(&self) -> &str {
        "math-extend-to-supported-types"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.0.run(cx, ssa, op);
        Ok(())
    }
}

fn contract(ctx: &Context) -> Option<Attr> {
    Some(crate::consts::raw_attr(ctx, "arith.fastmath", "<contract>"))
}

impl Pass for ArithEmulateUnsupportedFloats {
    fn name(&self) -> &str {
        "arith-emulate-unsupported-floats"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.0.run(cx, ssa, op);
        Ok(())
    }
}

impl Widening {
    fn run(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId) {
        let ctx = cx.ctx();
        let ops: Vec<OpId> = ssa.op(op).preorder().filter(|&o| o != op && self.candidate(ssa.op(o).name()) && ssa.op(o).regions().is_empty()).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        // 值 → 扩到目标类型的值
        let mut widened: BTreeMap<ValueId, ValueId> = BTreeMap::new();
        for o in ops {
            let involved = rw.ssa().op(o).operands().iter().chain(rw.ssa().op(o).results()).any(|&v| self.convert(ctx, rw.ssa().value(v).ty()).is_some());
            if !involved {
                continue;
            }
            let new = rw.clone(o, &mut Mapping::default(), At::Before(o));
            let operands = rw.ssa().op(o).operands().to_vec();
            for (i, v) in operands.into_iter().enumerate() {
                let Some(to) = self.convert(ctx, rw.ssa().value(v).ty()) else { continue };
                let w = match widened.get(&v) {
                    Some(&w) => w,
                    None => {
                        let at = match rw.ssa().value(v).def() {
                            Def::Result(d, _) => At::After(d),
                            Def::Arg(b, _) => At::Start(b),
                            Def::Forward(_) => continue,
                        };
                        let out_ty = to;
                        let e = rw.create_at(&arith::ExtF { input: v, out: out_ty, fastmath: contract(ctx), ..Default::default() }, at);
                        let w = rw.ssa().op(e).results()[0];
                        widened.insert(v, w);
                        w
                    }
                };
                rw.set_operand(new, i, w);
            }
            let olds = rw.ssa().op(o).results().to_vec();
            let news = rw.ssa().op(new).results().to_vec();
            let mut repl = Vec::with_capacity(olds.len());
            let mut at = At::After(new);
            for (&old, &n) in olds.iter().zip(&news) {
                let old_ty_id = rw.ssa().value(old).ty();
                let old_ty = rw.ty_of(old);
                let Some(to) = self.convert(ctx, old_ty) else {
                    repl.push(n);
                    continue;
                };
                let h_ty = to;
                rw.set_result_type(new, n, h_ty);
                let t = rw.create_at(&arith::TruncF { input: n, out: old_ty_id, fastmath: contract(ctx), ..Default::default() }, at);
                at = At::After(t);
                repl.push(rw.ssa().op(t).results()[0]);
            }
            rw.replace(o, &repl);
        }
    }
}
