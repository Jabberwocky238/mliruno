//! tosa 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `TosaTypesBase.td`。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Dim, Interners, OpId, StaticSingleAssignment, Ty, ValueId};

use crate::{Const, ContextConstraint, Printer};
use crate::shaped::Shaped;
use crate::traits::TosaTy;

/// `tosa.const_shape` 定义的值：它的各个整数
fn const_shape_values(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<Vec<i64>> {
    let c = ssa.value(v).defining::<crate::dialects::tosa::ConstShapeOp>()?;
    let itn = ssa.cfg().interners();
    let k = Const::of(itn, c.values)?;
    let n = Shaped::tensor(k.ty, itn)?.shape?.iter().map(Shaped::dim_len).product::<i64>();
    (0..n as usize).map(|i| k.at(i).int().and_then(|x| x.as_i64())).collect()
}

/// `TileMultiples(input1, multiples, output)`（`TileOp::verify`）
pub struct TileMultiples;

impl ContextConstraint<(&ValueId, &ValueId, Ty)> for TileMultiples {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (input, multiples, output): (&ValueId, &ValueId, Ty)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let it = ssa.value(*input).ty();
        TosaTy::same_elem(itn, it, output, "input", "output")?;
        let Some(m) = TosaTy::shape_rank(itn, ssa.value(*multiples).ty()) else { return Ok(()) };
        match (TosaTy::tensor_dims(itn, it), TosaTy::tensor_dims(itn, output)) {
            (Some(Some(i)), o) => {
                if i.len() != m {
                    return Err(format!("expect 'multiples' to have rank {} but got {m}.", i.len()));
                }
                if let Some(Some(_)) = o {
                    TosaTy::ranks_match(itn, it, output, "input", "output")?;
                }
            }
            (_, Some(Some(o))) if o.len() != m => return Err(format!("expect 'multiples' array to have length {} but got {m}.", o.len())),
            _ => {}
        }
        if const_shape_values(ssa, *multiples).is_some_and(|ms| ms.iter().any(|&v| v <= 0 && v != -1)) {
            return Err(String::from("expect element of 'multiples' to be positive integer or -1."));
        }
        Ok(())
    }
}

/// 值由 `tosa.const` 定义时的全部整数元素
fn const_ints(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<Vec<i64>> {
    let c = ssa.value(v).defining::<crate::dialects::tosa::ConstOp>()?;
    let itn = ssa.cfg().interners();
    let k = Const::of(itn, c.values)?;
    let n = Shaped::tensor(k.ty, itn)?.shape?.iter().map(Shaped::dim_len).product::<i64>();
    (0..n as usize).map(|i| k.at(i).int().and_then(|x| x.as_i64())).collect()
}

/// 上游 `getZeroPoint`：值由 `tosa.const` 定义时它的第 0 个元素；浮点为 0 时得 0，其余浮点得 -1（让检查报错）
fn zero_point_value(ssa: &StaticSingleAssignment<'_>, zp: ValueId) -> Option<i64> {
    let c = ssa.value(zp).defining::<crate::dialects::tosa::ConstOp>()?;
    let k = Const::of(ssa.cfg().interners(), c.values)?;
    let x = k.at(0);
    match x.float() {
        Some(f) => Some(if f.is_zero() { 0 } else { -1 }),
        None => x.int().and_then(|v| v.as_i64()),
    }
}

/// 上游 `verifyZeroPoint`（一般的 op）：零点不是 i8 时必须是 0
fn zero_point(ssa: &StaticSingleAssignment<'_>, zp: ValueId, operand: &str) -> Result<(), String> {
    let itn = ssa.cfg().interners();
    let Some(z) = zero_point_value(ssa, zp) else { return Ok(()) };
    let et = Shaped::elem_of(ssa.value(zp).ty(), itn);
    if !TosaTy::int_w(itn, et, 8) && z != 0 {
        return Err(format!("{} zero point must be zero for non-int8 integer types", operand.to_ascii_lowercase()));
    }
    Ok(())
}

/// 两个形状相容（上游 `verifyCompatibleShapes`）：都有秩时秩相同、各维相同或有一边动态
fn compatible_shapes(itn: &Interners, a: Ty, b: Ty) -> bool {
    match (TosaTy::tensor_dims(itn, a).flatten(), TosaTy::tensor_dims(itn, b).flatten()) {
        (Some(x), Some(y)) => x.len() == y.len() && x.iter().zip(&y).all(|(p, q)| *p == Dim::Dynamic || *q == Dim::Dynamic || p == q),
        _ => true,
    }
}

/// `NegateOperands(input1, input1_zp, output_zp, output)`（`NegateOp::verify`）
pub struct NegateOperands;

impl ContextConstraint<(&ValueId, &ValueId, &ValueId, Ty)> for NegateOperands {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (input, izp, ozp, output): (&ValueId, &ValueId, &ValueId, Ty)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let it = ssa.value(*input).ty();
        TosaTy::same_elem(itn, it, output, "input", "output")?;
        if !compatible_shapes(itn, it, output) {
            return Err(String::from("requires the same shape for input1 and output"));
        }
        let e = |t: Ty| Shaped::elem_of(t, itn);
        let (ie, ize) = (e(it), e(ssa.value(*izp).ty()));
        if ie != ize {
            return Err(format!("expect both input1 and its zero point are the same element type, got {ie} and {ize}", ie = Printer::type_text(itn, ie), ize = Printer::type_text(itn, ize)));
        }
        let (oe, oze) = (e(output), e(ssa.value(*ozp).ty()));
        if oe != oze {
            return Err(format!("expect both output and its zero point are the same element type, got {oe} and {oze}", oe = Printer::type_text(itn, oe), oze = Printer::type_text(itn, oze)));
        }
        zero_point(ssa, *izp, "Input1")?;
        zero_point(ssa, *ozp, "Output")
    }
}

/// `PadShape(input1, padding, pad_const, output)`（`PadOp::verify`）
pub struct PadShape;

impl ContextConstraint<(&ValueId, &ValueId, &ValueId, Ty)> for PadShape {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (input, padding, pad_const, output): (&ValueId, &ValueId, &ValueId, Ty)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let it = ssa.value(*input).ty();
        TosaTy::same_elem(itn, it, output, "input", "output")?;
        TosaTy::same_elem(itn, ssa.value(*pad_const).ty(), output, "input", "output")?;
        let (Some(Some(i)), Some(Some(o))) = (TosaTy::tensor_dims(itn, it), TosaTy::tensor_dims(itn, output)) else { return Ok(()) };
        TosaTy::ranks_match(itn, it, output, "input", "output")?;
        let Some(pads) = const_shape_values(ssa, *padding).or_else(|| const_ints(ssa, *padding)) else { return Ok(()) };
        let r = i.len();
        if pads.len() != r * 2 {
            return Err(format!("padding tensor must have {r} * 2 = {} elements, but got {}", r * 2, pads.len()));
        }
        for k in 0..r {
            let (s, e) = (pads[2 * k], pads[2 * k + 1]);
            if (s < 0 && s != -1) || (e < 0 && e != -1) {
                return Err(format!("invalid padding values at dimension {k}: values must be non-negative or -1 for dynamic padding, got [{s}, {e}]"));
            }
            if let (Dim::Static(a), Dim::Static(b)) = (&i[k], &o[k])
                && *b != a + s + e
            {
                return Err(format!("mismatch in output shape at dimension {k}: expected {a} + {s} + {e} = {}, but got {b}", a + s + e));
            }
        }
        Ok(())
    }
}
