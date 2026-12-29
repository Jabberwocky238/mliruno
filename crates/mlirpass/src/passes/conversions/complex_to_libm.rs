//! `ComplexToLibm`：complex 方言的若干 op 换成调 libm 的 `func.call`（MLIR 的 `-convert-complex-to-libm`，
//! `ComplexToLibm.cpp`）。元素是 `f32` 用带 `f` 的名字（`cpowf`），`f64` 用不带的（`cpow`）；`abs` / `angle` 看结果的浮点类型。
//! 最近的符号表里还没有这个名字时，在它开头补一个 `func.func private` 声明（同上游，后补的在前）。
//! 元素类型别的时同上游的非法 op 报错。

use crate::consts::Signature;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, FloatKind, TypeData, OpId, Sym, Ty};
use mlirformat::dialects::{complex, func};
use mlircontext::{At, StaticSingleAssignment};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// complex → libm 调用
pub struct ComplexToLibm {
    behaviors: Behaviors,
}

impl ComplexToLibm {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Default for ComplexToLibm {
    fn default() -> Self {
        Self::new()
    }
}

/// op 对应的 libm 名（`f32` 版本、`f64` 版本）
fn names(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<(&'static str, &'static str)> {
    let op = ssa.op(o);
    Some(if op.is::<complex::PowOp>() {
        ("cpowf", "cpow")
    } else if op.is::<complex::SqrtOp>() {
        ("csqrtf", "csqrt")
    } else if op.is::<complex::TanhOp>() {
        ("ctanhf", "ctanh")
    } else if op.is::<complex::CosOp>() {
        ("ccosf", "ccos")
    } else if op.is::<complex::SinOp>() {
        ("csinf", "csin")
    } else if op.is::<complex::ConjOp>() {
        ("conjf", "conj")
    } else if op.is::<complex::LogOp>() {
        ("clogf", "clog")
    } else if op.is::<complex::AbsOp>() {
        ("cabsf", "cabs")
    } else if op.is::<complex::AngleOp>() {
        ("cargf", "carg")
    } else if op.is::<complex::TanOp>() {
        ("ctanf", "ctan")
    } else {
        return None;
    })
}

impl Pass for ComplexToLibm {
    fn name(&self) -> &str {
        "convert-complex-to-libm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let ops: Vec<OpId> = ssa.op(op).preorder().collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for o in ops {
            let Some((f, d)) = names(rw.ssa(), o) else { continue };
            let ssa = rw.ssa();
            let res_id = ssa.value(ssa.op(o).results()[0]).ty();
            let res = ssa.value(ssa.op(o).results()[0]).ty();
            let elem = match ctx.ty_data(res) {
                TypeData::Complex(e) => &*e,
                t => t,
            };
            let name = match elem {
                Ty::F32 => f,
                Ty::F64 => d,
                _ => {
                    let n = String::from(ssa.op(o).name());
                    return Err(PassError::new(self.name(), alloc::format!("failed to legalize operation '{n}' that was explicitly marked illegal")).at(o));
                }
            };
            let operands = ssa.op(o).operands().to_vec();
            let inputs: Vec<Ty> = operands.iter().map(|&v| ssa.value(v).ty()).collect();
            // 最近的符号表（模块）里没有就在开头补声明
            let top = ssa.op(o).ancestors().find(|&p| ssa.op(p).is::<mlirformat::dialects::builtin::ModuleOp>()).and_then(|t| ssa.op(t).regions().first().copied()).and_then(|r| ssa.region(r).blocks().first().copied());
            if let Some(top) = top
                && !ssa.block(top).ops().any(|x| ssa.op(x).get::<func::FuncOp>().is_some_and(|y| y.sym_name == name))
            {
                let sig = Signature { inputs, results: vec![res.clone()] };
                rw.create_at(&func::FuncOp { sym_name: String::from(name), function_type: sig.ty(ctx), sym_visibility: Some(String::from("private")), ..Default::default() }, At::Start(top));
            }
            let results = vec![res_id];
            let call = func::Call { callee: ctx.attr(AttrData::SymbolRef((vec![ctx.sym(&name)]).into())), operands, results, ..Default::default() };
            rw.replace_with(o, &call);
        }
        Ok(())
    }
}
