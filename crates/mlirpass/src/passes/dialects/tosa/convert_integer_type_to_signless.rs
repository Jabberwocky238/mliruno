//! `TosaConvertIntegerTypeToSignless`：张量元素里的有符号 / 无符号整数换成同宽的无符号位整数（MLIR 的
//! `-tosa-convert-integer-type-to-signless`，`Dialect/Tosa/Transforms/TosaConvertIntegerTypeToSignless.cpp`）。
//!
//! 所有 op 的结果、块参数和 `func.func` 的签名都换；`tosa.const` 的值按位不变，换成无符号位类型重新解释。

use crate::consts::Signature;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{OpId, ShapedKind, Signedness, Ty, TypeData, Context};
use mlirformat::{Const, Shaped};
use mlirformat::dialects::{func, tosa};

use crate::{Pass, PassError, PassRewriter};

#[derive(Default)]
pub struct TosaConvertIntegerTypeToSignless;

impl TosaConvertIntegerTypeToSignless {
    pub fn new() -> Self {
        Self
    }
}

/// 元素是有符号 / 无符号整数的张量换成无符号位；其余不变（`None`）
fn signless(ctx: &Context, ty: Ty) -> Option<Ty> {
    let Some(s) = Shaped::of(ty, ctx) else { return None };
    match (&s.kind, ctx.ty_data(s.elem)) {
        (ShapedKind::Tensor, TypeData::Integer { signedness, width }) if *signedness != Signedness::Signless => Some(Shaped::with_elem(ty, ctx.int(*width), ctx)),
        _ => None,
    }
}

/// 函数类型的各输入、结果都换
fn signless_function(ctx: &Context, ty: Ty) -> Option<Ty> {
    let Some(f) = Signature::of(ctx, ty) else { return None };
    let conv = |ts: &[Ty]| ts.iter().map(|t| signless(ctx, *t).unwrap_or(*t)).collect::<Vec<_>>();
    let (inputs, results) = (conv(&f.inputs), conv(&f.results));
    let new = TypeData::Function { inputs: inputs.into(), results: results.into() };
    Some(ctx.ty(new)).filter(|n| *n != ty)
}

impl<E: Executor + Sync> Pass<E> for TosaConvertIntegerTypeToSignless {
    fn name(&self) -> &str {
        "tosa-convert-integer-type-to-signless"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        let ctx = rw.ctx();
        let ops: Vec<OpId> = rw.ssa().op(root).preorder().collect();
        for op in ops {
            if let Some(f) = rw.ssa().op(op).get::<func::FuncOp>()
                && let Some(function_type) = signless_function(ctx, f.function_type)
            {
                rw.update(op, &func::FuncOp { function_type, ..f });
            }
            if let Some(c) = rw.ssa().op(op).get::<tosa::ConstOp>()
                && let Some(ty) = signless(ctx, c.output)
            {
                let values = match Const::elements(ctx, c.values) {
                    Some(k) => match signless(ctx, k.ty) {
                        Some(vt) => Const { ty: vt, values: k.values, elements: true }.into_attr(ctx),
                        None => c.values,
                    },
                    None => c.values,
                };
                rw.update(op, &tosa::ConstOp { values, output: ty, ..c });
            }
            let mut values: Vec<_> = rw.ssa().op(op).results().to_vec();
            for &r in rw.ssa().op(op).regions() {
                for &b in rw.ssa().region(r).blocks() {
                    values.extend_from_slice(rw.ssa().block(b).args());
                }
            }
            for v in values {
                if let Some(ty) = signless(ctx, rw.ssa().value(v).ty()) {
                    rw.set_type(v, ty);
                }
            }
        }
        Ok(())
    }
}
