//! `MathToEmitC`：math 方言的若干 op 换成调 libm 的 `emitc.call_opaque`（MLIR 的 `-convert-math-to-emitc`，
//! `MathToEmitC.cpp`）。操作数与结果都得是 `f32` / `f64`（不是时，除 `roundeven` / `sqrt` 外报错，同上游的非法 op）；`c99` 下 `f32` 的函数名加 `f` 后缀，`cpp11` 下加 `std::` 前缀。

use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{FloatKind, OpId, Ty, TypeData};
use mlirformat::dialects::{emitc, math};
use mlircontext::StaticSingleAssignment;

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 被调函数的语言标准
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LanguageTarget {
    C99,
    Cpp11,
}

/// math → emitc 调用
pub struct MathToEmitC {
    behaviors: Behaviors,
    target: LanguageTarget,
}

impl MathToEmitC {
    pub fn new(target: LanguageTarget) -> Self {
        Self { behaviors: Behaviors::upstream(), target }
    }
}

impl Pass for MathToEmitC {
    fn name(&self) -> &str {
        "convert-math-to-emitc"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let ops: Vec<OpId> = ssa.op(op).preorder().collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for o in ops {
            let Some(name) = callee(rw.ssa(), o) else { continue };
            let ssa = rw.ssa();
            let f32_or_f64 = |t: Ty| matches!(ctx.ty_data(t), TypeData::Float(FloatKind::F32 | FloatKind::F64));
            let operands = ssa.op(o).operands().to_vec();
            let results: Vec<Ty> = ssa.op(o).results().iter().map(|&r| ssa.value(r).ty()).collect();
            if !operands.iter().all(|&v| f32_or_f64(ssa.value(v).ty())) || !results.iter().all(|t| f32_or_f64(*t)) {
                // 同上游：除 `roundeven` / `sqrt` 外都标成了非法，转不了就报错
                if name != "roundeven" && name != "sqrt" {
                    let op_name = String::from(ssa.op(o).name());
                    return Err(PassError::new(self.name(), alloc::format!("failed to legalize operation '{op_name}' that was explicitly marked illegal")).at(o));
                }
                continue;
            }
            let callee = match self.target {
                LanguageTarget::Cpp11 => alloc::format!("std::{name}"),
                LanguageTarget::C99 if matches!(ssa.value(operands[0]).ty(), Ty::F32) => alloc::format!("{name}f"),
                LanguageTarget::C99 => String::from(name),
            };
            let result_ty: Vec<Ty> = (&results).iter().map(|t| t).copied().collect();
            rw.replace_with(o, &emitc::CallOpaqueOp { callee, arg_operands: operands, result: result_ty, ..Default::default() });
        }
        Ok(())
    }
}

/// op 对应的 libm 函数名
fn callee(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<&'static str> {
    let op = ssa.op(o);
    let name = if op.is::<math::FloorOp>() {
        "floor"
    } else if op.is::<math::RoundOp>() {
        "round"
    } else if op.is::<math::RoundEvenOp>() {
        "roundeven"
    } else if op.is::<math::ExpOp>() {
        "exp"
    } else if op.is::<math::CosOp>() {
        "cos"
    } else if op.is::<math::SinOp>() {
        "sin"
    } else if op.is::<math::AcosOp>() {
        "acos"
    } else if op.is::<math::AsinOp>() {
        "asin"
    } else if op.is::<math::Atan2Op>() {
        "atan2"
    } else if op.is::<math::CeilOp>() {
        "ceil"
    } else if op.is::<math::AbsF>() {
        "fabs"
    } else if op.is::<math::PowFOp>() {
        "pow"
    } else if op.is::<math::SqrtOp>() {
        "sqrt"
    } else {
        return None;
    };
    Some(name)
}
