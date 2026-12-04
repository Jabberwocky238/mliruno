//! The C library's math functions in `instcombine` (LLVM's `LibCallSimplifier`), the part of it
//! there is: `log` / `log2` / `log10` of what cannot set `errno` as the intrinsic
//! (`optimizeLog`); `pow` of a constant base of a power of two as `exp2` (`replacePowWithExp`),
//! of an exponent of -1, 0, 1, 2 (`optimizePow`); `sqrt` of a `float` wanted as one as `sqrtf`
//! (`optimizeSqrt`); `abs` as a `select` (`optimizeAbs`).
//!
//! Not (yet): the folds of fast-math calls (`log(pow(x, y))`, `pow(exp(x), y)`, `powi`), `ldexp`,
//! `exp10`, `sqrt`, a known floating-point class but of a constant.

use alloc::format;
use alloc::vec;

use super::super::effects;
use super::super::fold;
use super::Combiner;
use crate::ir::{BinOp, Constant, Flags, InstId, Op, Type, Value};

impl Combiner<'_> {
    /// The suffix of `ty`'s intrinsics (`f64`, `f32`).
    fn float_suffix(ty: &Type) -> Option<&'static str> {
        match ty {
            Type::Float(crate::ir::FloatKind::Double) => Some("f64"),
            Type::Float(crate::ir::FloatKind::Float) => Some("f32"),
            _ => None,
        }
    }

    /// The fast-math flags of call `i`.
    fn call_fmf(&self, i: InstId) -> crate::ir::FastMath {
        match &self.f.inst(i).op {
            Op::Call(c) => c.fmf,
            _ => Default::default(),
        }
    }

    /// A call made of `i` (`emitLibCall`, `CreateUnaryIntrinsic`) with `i`'s fast-math flags.
    fn math_call(&mut self, i: InstId, name: &str, args: vec::Vec<Value>, value: &str) -> Value {
        let ty = self.f.inst(i).ty.clone();
        let fty = Type::Function(alloc::boxed::Box::new(crate::ir::FunctionType { ret: ty.clone(), params: vec![ty; args.len()], vararg: false }));
        self.at = i;
        let fmf = self.call_fmf(i);
        let v = self.emit_call_named(i, name, fty, args, value);
        if let Value::Inst(n) = v
            && let Op::Call(c) = &mut self.f.inst_mut(n).op
        {
            c.fmf = fmf;
        }
        v
    }

    /// LLVM's `optimizeLog`, the part of it there is: the call of an argument known not to set
    /// `errno` (not less than zero, not zero) as `llvm.log` / `llvm.log2` / `llvm.log10`.
    pub(super) fn log(&mut self, i: InstId, lib: &str) -> Option<Value> {
        let fmf = self.call_fmf(i);
        let x = self.arg(i, 1);
        let no_errno = (fmf.nnan && fmf.ninf)
            || x.as_const().and_then(fold::float).is_some_and(|v| v.is_nan() || v > 0.0);
        if !no_errno {
            return None;
        }
        let ty = self.f.inst(i).ty.clone();
        let base = lib.trim_end_matches('f');
        let name = format!("llvm.{base}.{}", Self::float_suffix(&ty)?);
        Some(self.math_call(i, &name, vec![x], ""))
    }

    /// LLVM's `optimizeSqrt`, the part of it there is: `optimizeUnaryDoubleFP` (precise) of a
    /// call all of whose uses are truncations to `float`, of an argument a `float` holds, as
    /// `sqrtf` (`(double) sqrtf((float) x)`).
    pub(super) fn sqrt(&mut self, i: InstId) -> Option<Value> {
        let float = Type::Float(crate::ir::FloatKind::Float);
        if self.users_of(i).iter().any(|&u| !(matches!(self.f.inst(u).op, Op::Cast(crate::ir::CastOp::FPTrunc, _)) && self.f.inst(u).ty == float)) {
            return None;
        }
        // valueHasFloatPrecision
        let x = self.arg(i, 1);
        let narrow = match &x {
            Value::Inst(d) if matches!(self.f.inst(*d).op, Op::Cast(crate::ir::CastOp::FPExt, _)) && self.f.value_type(&self.arg(*d, 0)) == float => self.arg(*d, 0),
            Value::Const(c) => {
                let v = fold::float(c)?;
                let f = v as f32;
                if f64::from(f) != v && !v.is_nan() {
                    return None;
                }
                Value::Const(Constant::f32(f))
            }
            _ => return None,
        };
        // not in `sqrtf` itself
        if self.f.name == "sqrtf" {
            return None;
        }
        let fty = Type::Function(alloc::boxed::Box::new(crate::ir::FunctionType { ret: float.clone(), params: vec![float.clone()], vararg: false }));
        self.at = i;
        let (fmf, attrs) = match &self.f.inst(i).op {
            Op::Call(c) => (c.fmf, c.attrs.clone()),
            _ => return None,
        };
        let r = self.emit_call_named(i, "sqrtf", fty, vec![narrow], "sqrtf");
        if let Value::Inst(n) = r
            && let Op::Call(c) = &mut self.f.inst_mut(n).op
        {
            // emitUnaryFloatFnCall: the call's attributes, its flags not
            c.fmf = fmf;
            c.attrs = attrs;
            c.tail = crate::ir::Tail::None;
        }
        Some(self.build(Op::Cast(crate::ir::CastOp::FPExt, Flags::default()), Type::Float(crate::ir::FloatKind::Double), vec![r], ""))
    }

    /// LLVM's `optimizeAbs`: `abs(x)` as `x < 0 ? -x : x` (the negation `nsw`).
    pub(super) fn abs_call(&mut self, i: InstId) -> Option<Value> {
        let x = self.arg(i, 1);
        let ty = self.f.inst(i).ty.clone();
        let w = ty.int_bits()?;
        if let Some(v) = x.as_const().and_then(Constant::as_signed) {
            // the builder's folds: a constant
            return Some(Value::Const(Constant::int(w, v.unsigned_abs())));
        }
        self.at = i;
        let zero = Value::Const(Constant::int(w, 0));
        let neg = self.build(Op::ICmp(crate::ir::IPred::Slt, Default::default()), Type::I1, vec![x.clone(), zero.clone()], "");
        let mut nf = Flags::default();
        nf.int.nsw = true;
        let negx = self.build(Op::Bin(BinOp::Sub, nf), ty.clone(), vec![zero, x.clone()], "neg");
        Some(self.build(Op::Select(Default::default()), ty, vec![neg, negx, x], ""))
    }

    /// LLVM's `optimizePow`, the part of it there is.
    pub(super) fn pow(&mut self, i: InstId) -> Option<Value> {
        let (base, expo) = (self.arg(i, 1), self.arg(i, 2));
        let ty = self.f.inst(i).ty.clone();
        let fmf = self.call_fmf(i);
        let float = |v: &Value| v.as_const().and_then(fold::float);
        // pow(1.0, x) -> 1.0
        if float(&base) == Some(1.0) {
            return Some(base);
        }
        let readnone = effects::call_memory(self.module, self.f, i) == Some((false, false));
        if let Some(b) = float(&base) {
            // replacePowWithExp: of 2.0 and an integer converted, ldexp, not made here
            if b == 2.0
                && matches!(&expo, Value::Inst(e) if matches!(self.f.inst(*e).op, Op::Cast(crate::ir::CastOp::SIToFP | crate::ir::CastOp::UIToFP, _)))
            {
                return None;
            }
            // pow(2.0 ** n, x) -> exp2(n * x), of 1 / 2.0 ** n too
            let integer = |v: f64| v.abs() < 1e18 && (v as i64) as f64 == v;
            let (whole, recip) = (integer(b), b != 0.0 && integer(1.0 / b));
            let nf = if whole { b } else { 1.0 / b };
            if (whole || recip) && nf > 1.0 && nf < 18446744073709551616.0 && (nf as u64).is_power_of_two() {
                let n = f64::from((nf as u64).trailing_zeros()) * if whole { 1.0 } else { -1.0 };
                let flags = Flags { fmf, ..Default::default() };
                self.at = i;
                let c = Value::Const(fold::make_float(&ty, n)?);
                let mul = self.build(Op::Bin(BinOp::FMul, flags), ty.clone(), vec![expo, c], "mul");
                let sfx = Self::float_suffix(&ty)?;
                return Some(if readnone {
                    self.math_call(i, &format!("llvm.exp2.{sfx}"), vec![mul], "exp2")
                } else {
                    let name = if sfx == "f32" { "exp2f" } else { "exp2" };
                    self.math_call(i, name, vec![mul], name)
                });
            }
            // pow(10.0, x) -> exp10(x), not made here
            if b == 10.0 {
                return None;
            }
        }
        let e = float(&expo);
        let flags = Flags { fmf, ..Default::default() };
        let one = Value::Const(fold::make_float(&ty, 1.0)?);
        self.at = i;
        match e {
            // pow(x, -1.0) -> 1.0 / x
            Some(-1.0) => Some(self.build(Op::Bin(BinOp::FDiv, flags), ty, vec![one, base], "reciprocal")),
            // pow(x, +/-0.0) -> 1.0
            Some(0.0) => Some(one),
            // pow(x, 1.0) -> x
            Some(1.0) => Some(base),
            // pow(x, 2.0) -> x * x
            Some(2.0) if readnone => Some(self.build(Op::Bin(BinOp::FMul, flags), ty, vec![base.clone(), base], "square")),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn math_library_calls() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/libm.ll"), include_str!("../../../tests/opt/instcombine/libm.expected.ll"));
    }
}
