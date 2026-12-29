//! complex 方言自己的结构约束（`ComplexOps.cpp`），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3）。报错同上游。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attribute, Interners, Ty, TypeData};

use crate::shaped::Shaped;
use crate::{Constraint, Printer};

/// `complex.constant`：值是两个整数 / 浮点属性的数组，类型都是结果的元素类型（`ConstantOp::verify`）
pub struct ComplexConstant;

impl Constraint<(&Attribute<'static>, Ty)> for ComplexConstant {
    fn check(itn: &Interners, (value, complex): (&Attribute<'static>, Ty)) -> Result<(), String> {
        let Attribute::Array(xs) = value else { return Ok(()) };
        if xs.len() != 2 {
            return Err(String::from("requires 'value' to be a complex constant, represented as array of two values"));
        }
        // 元素属性的类型；没写类型的整数是 i64、浮点是 f64
        let ty_of = |a: &Attribute<'static>| match a {
            Attribute::Int { ty, .. } => Some(ty.as_ref().map_or(Ty::I64, |t| itn.legacy_ty(t))),
            Attribute::Float { ty, .. } => Some(ty.as_ref().map_or(Ty::F64, |t| itn.legacy_ty(t))),
            _ => None,
        };
        let (Some(re), Some(im)) = (ty_of(&xs[0]), ty_of(&xs[1])) else {
            return Err(String::from("requires attribute's elements to be float or integer attributes"));
        };
        let TypeData::Complex(elem) = itn.ty_data(complex) else { return Ok(()) };
        if *elem != re || *elem != im {
            return Err(format!("requires attribute's element types ('{re}', '{im}') to match the element type of the op's return type ('{}')", Printer::type_text(itn, *elem), re = Printer::type_text(itn, re), im = Printer::type_text(itn, im)));
        }
        Ok(())
    }
}

/// `complex.bitcast`：一边是 complex、另一边是整数或浮点，位宽相同（`BitcastOp::verify`）
pub struct ComplexBitcast;

impl Constraint<(Ty, Ty)> for ComplexBitcast {
    fn check(itn: &Interners, (operand, result): (Ty, Ty)) -> Result<(), String> {
        let src = operand;
        if src == result {
            return Ok(());
        }
        let int_or_float = |t: Ty| matches!(itn.ty_data(t), TypeData::Integer { .. } | TypeData::Float(_));
        let is_complex = |t: Ty| matches!(itn.ty_data(t), TypeData::Complex(_));
        if !int_or_float(src) && !is_complex(src) {
            return Err(String::from("operand must be int/float/complex"));
        }
        if !int_or_float(result) && !is_complex(result) {
            return Err(String::from("result must be int/float/complex"));
        }
        if is_complex(src) == is_complex(result) {
            return Err(String::from("requires that either input or output has a complex type"));
        }
        let (c, scalar) = if is_complex(result) { (result, src) } else { (src, result) };
        let TypeData::Complex(elem) = itn.ty_data(c) else { return Ok(()) };
        if Shaped::bit_width_of(*elem, itn).map(|w| w * 2) != Shaped::bit_width_of(scalar, itn) {
            return Err(String::from("casting bitwidths do not match"));
        }
        Ok(())
    }
}
