//! `convert-arith-to-apfloat`, `convert-math-to-apfloat`: float ops as calls of the APFloat
//! runtime library on their bits
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::any::TypeId;

use mlirformat::{Attribute, FloatKind, FunctionType, Str, Type, arith, func, math, vector};

use crate::{OpId, Pattern, PatternSet, Rewriter, ValueId};

/// What an op lowers to
#[derive(Clone, Copy)]
pub enum ApFloatKind {
    /// `_mlir_apfloat_<name>(sem, lhs, rhs)`
    Binary(&'static str),
    /// `_mlir_apfloat_convert(in sem, out sem, x)`
    FpToFp,
    /// `_mlir_apfloat_convert_to_int(sem, width, unsigned, x)`
    FpToInt(bool),
    /// `_mlir_apfloat_convert_from_int(sem, width, unsigned, x)`
    IntToFp(bool),
    /// `_mlir_apfloat_compare(sem, lhs, rhs)`, its `cmpResult` tested by the predicate
    CmpF,
    /// `_mlir_apfloat_<name>(sem, x)`
    Unary(&'static str),
    /// `_mlir_apfloat_is<name>(sem, x) -> i1`
    Is(&'static str),
    /// `_mlir_apfloat_fused_multiply_add(sem, a, b, c)`
    Fma,
}

/// An op of `root` as `kind`'s APFloat runtime calls, declared in the symbol table `table`
pub struct ApFloatLowering {
    pub root: TypeId,
    pub kind: ApFloatKind,
    pub table: OpId,
}

/// `llvm::APFloat::cmpResult`
const LT: i64 = 0;
const EQ: i64 = 1;
const GT: i64 = 2;
const UN: i64 = 3;

impl ApFloatLowering {
    pub fn arith(set: &mut PatternSet, table: OpId) {
        let mut add = |root, kind| {
            set.add(ApFloatLowering { root, kind, table });
        };
        use ApFloatKind::*;
        add(crate::op_key!(arith::AddF), Binary("add"));
        add(crate::op_key!(arith::SubF), Binary("subtract"));
        add(crate::op_key!(arith::MulF), Binary("multiply"));
        add(crate::op_key!(arith::DivF), Binary("divide"));
        add(crate::op_key!(arith::RemF), Binary("remainder"));
        add(crate::op_key!(arith::MinNumF), Binary("minnum"));
        add(crate::op_key!(arith::MaxNumF), Binary("maxnum"));
        add(crate::op_key!(arith::MinimumF), Binary("minimum"));
        add(crate::op_key!(arith::MaximumF), Binary("maximum"));
        add(crate::op_key!(arith::ExtF), FpToFp);
        add(crate::op_key!(arith::TruncF), FpToFp);
        add(crate::op_key!(arith::CmpF), CmpF);
        add(crate::op_key!(arith::NegF), Unary("neg"));
        add(crate::op_key!(arith::FlushDenormals), Unary("flush_denormals"));
        add(crate::op_key!(arith::FPToSI), FpToInt(false));
        add(crate::op_key!(arith::FPToUI), FpToInt(true));
        add(crate::op_key!(arith::SIToFP), IntToFp(false));
        add(crate::op_key!(arith::UIToFP), IntToFp(true));
    }

    pub fn math(set: &mut PatternSet, table: OpId) {
        let mut add = |root, kind| {
            set.add(ApFloatLowering { root, kind, table });
        };
        use ApFloatKind::*;
        add(crate::op_key!(math::AbsF), Unary("abs"));
        add(crate::op_key!(math::IsFiniteOp), Is("finite"));
        add(crate::op_key!(math::IsInfOp), Is("infinite"));
        add(crate::op_key!(math::IsNaNOp), Is("nan"));
        add(crate::op_key!(math::IsNormalOp), Is("normal"));
        add(crate::op_key!(math::FmaOp), Fma);
    }

    /// `llvm::APFloatBase::SemanticsToEnum` of `k`
    fn semantics(k: FloatKind) -> i64 {
        match k {
            FloatKind::F16 => 0,
            FloatKind::BF16 => 1,
            FloatKind::F32 => 2,
            FloatKind::F64 => 3,
            FloatKind::F128 => 4,
            FloatKind::F8E5M2 => 7,
            FloatKind::F8E5M2FNUZ => 8,
            FloatKind::F8E4M3 => 9,
            FloatKind::F8E4M3FN => 10,
            FloatKind::F8E4M3FNUZ => 11,
            FloatKind::F8E4M3B11FNUZ => 12,
            FloatKind::F8E3M4 => 13,
            FloatKind::TF32 => 14,
            FloatKind::F8E8M0FNU => 15,
            FloatKind::F6E3M2FN => 16,
            FloatKind::F6E2M3FN => 17,
            FloatKind::F4E2M1FN => 18,
            FloatKind::F80 => 19,
        }
    }

    /// Only integers and floats (or vectors of them) of at most 64 bits
    fn supported(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
        let b = &rw.body;
        b[op].operands().iter().chain(b[op].results.iter()).all(|v| {
            let t = b[*v].ty.element_type();
            matches!(t, Type::Integer { .. } | Type::Float(_)) && t.bit_width().is_some_and(|w| w <= 64)
        })
    }

    /// The runtime function `kind` calls: its name, parameters and result
    fn callee<'a>(&self) -> (String, Vec<Type<'a>>, Type<'a>) {
        let (i1, i8, i32, i64) = (Type::I1, Type::int(8), Type::int(32), Type::int(64));
        match self.kind {
            ApFloatKind::Binary(n) => (format!("_mlir_apfloat_{n}"), vec![i32, i64.clone(), i64.clone()], i64),
            ApFloatKind::FpToFp => ("_mlir_apfloat_convert".into(), vec![i32.clone(), i32, i64.clone()], i64),
            ApFloatKind::FpToInt(_) => ("_mlir_apfloat_convert_to_int".into(), vec![i32.clone(), i32, i1, i64.clone()], i64),
            ApFloatKind::IntToFp(_) => ("_mlir_apfloat_convert_from_int".into(), vec![i32.clone(), i32, i1, i64.clone()], i64),
            ApFloatKind::CmpF => ("_mlir_apfloat_compare".into(), vec![i32, i64.clone(), i64], i8),
            ApFloatKind::Unary(n) => (format!("_mlir_apfloat_{n}"), vec![i32, i64.clone()], i64),
            ApFloatKind::Is(n) => (format!("_mlir_apfloat_is{n}"), vec![i32, i64], i1),
            ApFloatKind::Fma => ("_mlir_apfloat_fused_multiply_add".into(), vec![i32, i64.clone(), i64.clone(), i64.clone()], i64),
        }
    }

    /// The declaration `name : (params) -> result` in `table`, made private at its start where
    /// it has none; `None` (with an error) where it has one of another type
    fn declare<'a>(&self, rw: &mut Rewriter<'_, 'a>, name: &str, params: Vec<Type<'a>>, result: Type<'a>) -> Option<()> {
        let fty = Type::Function(Box::new(FunctionType { inputs: params, results: vec![result] }));
        if let Some(f) = rw.body.lookup(self.table, name) {
            let found = rw.body[f].typed::<func::FuncOp<'a>>()?.function_type.clone();
            if found != fty {
                rw.body.emit_error(f, format!("matched function '{name}' but with different type: {found} (expected {fty})"));
                return None;
            }
            return Some(());
        }
        let block = *rw.body[*rw.body[self.table].regions().first()?].blocks.first()?;
        let ip = rw.ip;
        rw.set_start(block);
        let region = rw.new_region();
        let decl = func::FuncOp { sym_name: name.into(), function_type: fty, sym_visibility: Some("private".into()), body: region, ..Default::default() };
        rw.emit_with(Box::new(decl), |b, f| {
            b.add_region(f);
        });
        rw.ip = ip;
        Some(())
    }

    fn constant<'a>(rw: &mut Rewriter<'_, 'a>, v: i64, ty: Type<'a>) -> ValueId {
        rw.put(arith::Constant { value: Attribute::integer(i128::from(v), ty.clone()), result: ty, ..Default::default() })
    }

    fn sem<'a>(rw: &mut Rewriter<'_, 'a>, t: &Type<'a>) -> ValueId {
        let Type::Float(k) = t else { unreachable!("checked float") };
        Self::constant(rw, Self::semantics(*k), Type::int(32))
    }

    fn width(t: &Type<'_>) -> u32 {
        t.bit_width().unwrap_or(64) as u32
    }

    /// `v`'s bits, zero-extended to `i64`
    fn bits<'a>(rw: &mut Rewriter<'_, 'a>, v: ValueId) -> ValueId {
        let t = rw.body[v].ty.clone();
        let int = Type::int(Self::width(&t));
        let cast = rw.put(arith::Bitcast { input: v, in_ty: t, out: int.clone(), ..Default::default() });
        rw.put(arith::ExtUI { input: cast, in_ty: int, out: Type::int(64), ..Default::default() })
    }

    fn call<'a>(rw: &mut Rewriter<'_, 'a>, name: &str, operands: Vec<ValueId>, result: Type<'a>) -> ValueId {
        let arg_types = rw.body.types(&operands);
        rw.put(func::Call { callee: Attribute::SymbolRef(vec![Str::Owned(name.into())]), operands, arg_types, results: vec![result], ..Default::default() })
    }

    /// `bits` (an `i64`) truncated to `float`'s width and as a `float`
    fn as_float<'a>(rw: &mut Rewriter<'_, 'a>, bits: ValueId, float: Type<'a>) -> ValueId {
        let int = Type::int(Self::width(&float));
        let t = rw.put(arith::TruncI { input: bits, in_ty: Type::int(64), out: int.clone(), ..Default::default() });
        rw.put(arith::Bitcast { input: t, in_ty: int, out: float, ..Default::default() })
    }

    /// `v == result`, an `i1`
    fn is_result<'a>(rw: &mut Rewriter<'_, 'a>, v: ValueId, result: i64) -> ValueId {
        let c = Self::constant(rw, result, Type::int(8));
        rw.put(arith::CmpI { predicate: arith::CmpIPredicate::eq, lhs: v, rhs: c, ty: Type::int(8), result: Type::I1, ..Default::default() })
    }

    /// `v` is any of `results`
    fn is_any<'a>(rw: &mut Rewriter<'_, 'a>, v: ValueId, results: &[i64]) -> ValueId {
        let first = Self::is_result(rw, v, results[0]);
        if results.len() == 1 {
            return first;
        }
        let rest = Self::is_any(rw, v, &results[1..]);
        rw.put(arith::OrI { lhs: first, rhs: rest, result: Type::I1, ..Default::default() })
    }

    /// The scalar of the op on `xs`, a result of type `ty`
    fn scalar<'a>(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, name: &str, xs: &[ValueId], ty: Type<'a>) -> ValueId {
        let in_ty = rw.body[xs[0]].ty.clone();
        match self.kind {
            ApFloatKind::Binary(_) | ApFloatKind::Fma => {
                let mut ps: Vec<ValueId> = xs.iter().map(|x| Self::bits(rw, *x)).collect();
                ps.insert(0, Self::sem(rw, &ty));
                let r = Self::call(rw, name, ps, Type::int(64));
                Self::as_float(rw, r, ty)
            }
            ApFloatKind::FpToFp => {
                let x = Self::bits(rw, xs[0]);
                let (i, o) = (Self::sem(rw, &in_ty), Self::sem(rw, &ty));
                let r = Self::call(rw, name, vec![i, o, x], Type::int(64));
                Self::as_float(rw, r, ty)
            }
            ApFloatKind::FpToInt(unsigned) => {
                let x = Self::bits(rw, xs[0]);
                let s = Self::sem(rw, &in_ty);
                let w = Self::constant(rw, i64::from(Self::width(&ty)), Type::int(32));
                let u = Self::constant(rw, i64::from(unsigned), Type::I1);
                let r = Self::call(rw, name, vec![s, w, u, x], Type::int(64));
                rw.put(arith::TruncI { input: r, in_ty: Type::int(64), out: ty, ..Default::default() })
            }
            ApFloatKind::IntToFp(unsigned) => {
                let mut x = xs[0];
                let w = Self::width(&in_ty);
                if w < 64 {
                    x = if unsigned {
                        rw.put(arith::ExtUI { input: x, in_ty: in_ty.clone(), out: Type::int(64), ..Default::default() })
                    } else {
                        rw.put(arith::ExtSI { input: x, in_ty: in_ty.clone(), out: Type::int(64), ..Default::default() })
                    };
                }
                let s = Self::sem(rw, &ty);
                let wv = Self::constant(rw, i64::from(w), Type::int(32));
                let u = Self::constant(rw, i64::from(unsigned), Type::I1);
                let r = Self::call(rw, name, vec![s, wv, u, x], Type::int(64));
                Self::as_float(rw, r, ty)
            }
            ApFloatKind::Unary(_) => {
                let x = Self::bits(rw, xs[0]);
                let s = Self::sem(rw, &in_ty);
                let r = Self::call(rw, name, vec![s, x], Type::int(64));
                Self::as_float(rw, r, in_ty)
            }
            ApFloatKind::Is(_) => {
                let x = Self::bits(rw, xs[0]);
                let s = Self::sem(rw, &in_ty);
                Self::call(rw, name, vec![s, x], Type::I1)
            }
            ApFloatKind::CmpF => {
                let (l, r) = (Self::bits(rw, xs[0]), Self::bits(rw, xs[1]));
                let s = Self::sem(rw, &in_ty);
                let c = Self::call(rw, name, vec![s, l, r], Type::int(8));
                use arith::CmpFPredicate as P;
                let Some(p) = rw.body[op].typed::<arith::CmpF<'a>>().map(|c| c.predicate) else { unreachable!("rooted at arith.cmpf") };
                let any: &[i64] = match p {
                    P::AlwaysFalse => return Self::constant(rw, 0, Type::I1),
                    P::AlwaysTrue => return Self::constant(rw, 1, Type::I1),
                    P::oeq => &[EQ],
                    P::ogt => &[GT],
                    P::oge => &[GT, EQ],
                    P::olt => &[LT],
                    P::ole => &[LT, EQ],
                    P::one => &[LT, GT],
                    P::ord => &[LT, GT, EQ],
                    P::ueq => &[UN, EQ],
                    P::ugt => &[UN, GT],
                    P::uge => &[UN, GT, EQ],
                    P::ult => &[UN, LT],
                    P::ule => &[UN, LT, EQ],
                    P::une => &[LT, GT, UN],
                    P::uno => &[UN],
                };
                Self::is_any(rw, c, any)
            }
        }
    }
}

impl Pattern for ApFloatLowering {
    fn name(&self) -> &str {
        "ApFloatLowering"
    }

    fn root(&self) -> Option<TypeId> {
        Some(self.root)
    }

    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        if !Self::supported(rw, op) {
            return false;
        }
        let (name, params, result) = self.callee();
        if self.declare(rw, &name, params, result).is_none() {
            return false;
        }
        rw.set_before(op);
        let operands = rw.body[op].operands().to_vec();
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        let Type::Shaped(vt) = rw.body[operands[0]].ty.clone() else {
            let r = self.scalar(rw, op, &name, &operands, ty);
            rw.replace_op(op, &[r]);
            return true;
        };
        let elems: Vec<Vec<ValueId>> = operands
            .iter()
            .map(|v| {
                let source_ty = rw.body[*v].ty.clone();
                let n = source_ty.element_count().unwrap_or(0);
                let e = rw.emit(vector::ToElementsOp { source: *v, source_ty, elements: vec![(*vt.elem).clone(); n], ..Default::default() });
                rw.body[e].results.to_vec()
            })
            .collect();
        let elem_ty = ty.element_type().clone();
        let results: Vec<ValueId> = (0..elems[0].len()).map(|i| {
            let xs: Vec<ValueId> = elems.iter().map(|e| e[i]).collect();
            self.scalar(rw, op, &name, &xs, elem_ty.clone())
        }).collect();
        let mut dest = (*vt).clone();
        dest.elem = Box::new(rw.body[results[0]].ty.clone());
        let elements_ty = rw.body.types(&results);
        let r = rw.put(vector::FromElementsOp { elements: results, elements_ty, dest: Type::Shaped(Box::new(dest)), ..Default::default() });
        rw.replace_op(op, &[r]);
        true
    }
}
