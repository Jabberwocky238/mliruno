//! complex 方言自己的结构约束（`ComplexOps.cpp`），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3）。报错同上游。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attribute, Context, FloatKind, OpId, Type, ValueId};

use crate::{Constraint, SsaCfg};

/// `complex.constant`：值是两个整数 / 浮点属性的数组，类型都是结果的元素类型（`ConstantOp::verify`）
pub struct ComplexConstant;

impl Constraint<(&Attribute<'static>, &Type<'static>)> for ComplexConstant {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (value, complex): (&Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let Attribute::Array(xs) = value else { return Ok(()) };
        if xs.len() != 2 {
            return Err(String::from("requires 'value' to be a complex constant, represented as array of two values"));
        }
        // 元素属性的类型；没写类型的整数是 i64、浮点是 f64
        let ty_of = |a: &Attribute<'static>| match a {
            Attribute::Int { ty, .. } => Some(ty.clone().unwrap_or(Type::int(64))),
            Attribute::Float { ty, .. } => Some(ty.clone().unwrap_or(Type::Float(FloatKind::F64))),
            _ => None,
        };
        let (Some(re), Some(im)) = (ty_of(&xs[0]), ty_of(&xs[1])) else {
            return Err(String::from("requires attribute's elements to be float or integer attributes"));
        };
        let Type::Complex(elem) = complex else { return Ok(()) };
        if **elem != re || **elem != im {
            return Err(format!("requires attribute's element types ('{re}', '{im}') to match the element type of the op's return type ('{elem}')"));
        }
        Ok(())
    }
}

/// `complex.bitcast`：一边是 complex、另一边是整数或浮点，位宽相同（`BitcastOp::verify`）
pub struct ComplexBitcast;

impl Constraint<(&ValueId, &Type<'static>)> for ComplexBitcast {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (operand, result): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*operand).ty();
        if src == result {
            return Ok(());
        }
        let int_or_float = |t: &Type<'_>| matches!(t, Type::Integer { .. } | Type::Float(_));
        let is_complex = |t: &Type<'_>| matches!(t, Type::Complex(_));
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
        let Type::Complex(elem) = c else { return Ok(()) };
        if elem.bit_width().map(|w| w * 2) != scalar.bit_width() {
            return Err(String::from("casting bitwidths do not match"));
        }
        Ok(())
    }
}
