//! `TosaConvertIntegerTypeToSignless`：张量元素里的有符号 / 无符号整数换成同宽的无符号位整数（MLIR 的
//! `-tosa-convert-integer-type-to-signless`，`Dialect/Tosa/Transforms/TosaConvertIntegerTypeToSignless.cpp`）。
//!
//! 所有 op 的结果、块参数和 `func.func` 的签名都换；`tosa.const` 的值按位不变，换成无符号位类型重新解释。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, ShapedKind, Signedness, Ty, TypeData};
use mlirformat::Const;
use mlirformat::dialects::{func, tosa};
use StaticSingleAssignment;

use crate::{Pass, PassCx, PassError};

#[derive(Default)]
pub struct TosaConvertIntegerTypeToSignless;

impl TosaConvertIntegerTypeToSignless {
    pub fn new() -> Self {
        Self
    }
}

/// 元素是有符号 / 无符号整数的张量换成无符号位；其余不变（`None`）
fn signless(ty: Ty) -> Option<Ty> {
    let TypeData::Shaped(s) = ty else { return None };
    match (&s.kind, &*s.elem) {
        (ShapedKind::Tensor, TypeData::Integer { signedness, width }) if *signedness != Signedness::Signless => Some(ty.with_element(Type::int(*width)).into_static()),
        _ => None,
    }
}

/// 函数类型的各输入、结果都换
fn signless_function(ty: Ty) -> Option<Ty> {
    let TypeData::Function(f) = ty else { return None };
    let conv = |ts: &[Ty]| ts.iter().map(|t| signless(t).unwrap_or_else(|| t.clone().into_static())).collect::<Vec<_>>();
    let (inputs, results) = (conv(&f.inputs), conv(&f.results));
    let new = TypeData::Function(alloc::boxed::Box::new(FunctionType { inputs, results }));
    (new != ty.clone().into_static()).then_some(new)
}

impl Pass for TosaConvertIntegerTypeToSignless {
    fn name(&self) -> &str {
        "tosa-convert-integer-type-to-signless"
    }

    fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(root).preorder().collect();
        for op in ops {
            if let Some(f) = ssa.op(op).get::<func::FuncOp>()
                && let Some(function_type) = signless_function(&f.function_type)
            {
                let _ = ssa.op_mut(op).update(&func::FuncOp { function_type, ..f });
            }
            if let Some(c) = ssa.op(op).get::<tosa::ConstOp>()
                && let Some(ty) = signless(ssa.cfg().interners().legacy_type(c.output))
            {
                let values = match Const::elements_attr(&c.values) {
                    Some(k) => match signless(&k.ty) {
                        Some(vt) => Attribute::from(Const { ty: vt, values: k.values, elements: true }).into_static(),
                        None => c.values.clone(),
                    },
                    None => c.values.clone(),
                };
                let h1 = ssa.cfg().interners().legacy_ty(&ty);
                let _ = ssa.op_mut(op).update(&tosa::ConstOp { values, output: h1, ..c });
            }
            let mut values: Vec<_> = ssa.op(op).results().to_vec();
            for &r in ssa.op(op).regions() {
                for &b in ssa.region(r).blocks() {
                    values.extend_from_slice(ssa.block(b).args());
                }
            }
            for v in values {
                if let Some(ty) = signless(ssa.value(v).ty()) {
                    let h_ty = ssa.cfg().interners().legacy_ty(&ty);
                    ssa.value_mut(v).set_ty(h_ty);
                }
            }
        }
        Ok(())
    }
}
