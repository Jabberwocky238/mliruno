use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, FloatKind, ShapedKind, Type};

use crate::{ConversionRewriter, OpId, ValueId};
use crate::prelude::*;
use mlirformat::llvm;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

#[derive(Debug, Clone, Copy)]
pub struct LibFns {
    pub f32: &'static str,
    pub f64: &'static str,
    pub f32_approx: &'static str,
    pub f16: &'static str,
    pub i32: &'static str,
}

impl LibFns {
    pub const fn float(f32: &'static str, f64: &'static str) -> Self {
        Self { f32, f64, f32_approx: "", f16: "", i32: "" }
    }

    pub const fn approx(f32: &'static str, f64: &'static str, f32_approx: &'static str) -> Self {
        Self { f32, f64, f32_approx, f16: "", i32: "" }
    }

    pub const fn half(f32: &'static str, f64: &'static str, f16: &'static str) -> Self {
        Self { f32, f64, f32_approx: "", f16, i32: "" }
    }

    pub const fn int(i32: &'static str) -> Self {
        Self { f32: "", f64: "", f32_approx: "", f16: "", i32 }
    }

    fn name(&self, t: &Type<'_>, approx: bool) -> &'static str {
        match t {
            Type::Float(FloatKind::F16) => self.f16,
            Type::Float(FloatKind::F32) if approx && !self.f32_approx.is_empty() => self.f32_approx,
            Type::Float(FloatKind::F32) => self.f32,
            Type::Float(FloatKind::F64) => self.f64,
            Type::Integer { width: 32, .. } => self.i32,
            _ => "",
        }
    }
}

/// Calls into the C library (and declaring them) with a conversion rewriter.
pub trait LlvmLibcalls<'a> {
    fn parent_function(&self, op: OpId) -> Option<OpId>;
    fn nearest_llvm_func(&self, op: OpId, name: &str) -> Option<OpId>;
    fn declare_before_function(&mut self, op: OpId, name: &str, ty: Type<'a>) -> Option<()>;
    fn scalarize_1d(&mut self, op: OpId, operands: &[ValueId], vty: Type<'a>) -> ValueId;
    fn scalarize(&mut self, op: OpId, operands: &[ValueId]) -> bool;
    fn lib_call(&mut self, op: OpId, operands: &[ValueId], fns: &LibFns, approx: bool) -> bool;
}

impl<'a> LlvmLibcalls<'a> for Cr<'_, 'a, '_> {
    fn parent_function(&self, op: OpId) -> Option<OpId> {
        let b = &*self.rw.body;
        let mut at = b.parent_op(op);
        while let Some(o) = at {
            if b.has(o, mlirformat::Trait::FunctionOpInterface) {
                return Some(o);
            }
            at = b.parent_op(o);
        }
        None
    }

    fn nearest_llvm_func(&self, op: OpId, name: &str) -> Option<OpId> {
        let b = &*self.rw.body;
        let mut at = b.parent_op(op);
        while let Some(o) = at {
            if b.is_symbol_table(o) {
                return b.lookup(o, name).filter(|f| b[*f].is::<llvm::LLVMFuncOp>());
            }
            at = b.parent_op(o);
        }
        None
    }

    fn declare_before_function(&mut self, op: OpId, name: &str, ty: Type<'a>) -> Option<()> {
        if self.nearest_llvm_func(op, name).is_some() {
            return Some(());
        }
        let parent = self.parent_function(op)?;
        let saved = self.rw.ip;
        self.rw.set_before(parent);
        let loc = self.rw.body[op].loc().as_deref().and_then(crate::file_line_col).map(Into::into);
        let body = self.rw.new_region();
        let linkage = Some(Attribute::dialect("llvm.linkage", "<external>"));
        self.rw.emit(llvm::LLVMFuncOp { linkage, loc: Some(loc.unwrap_or_else(|| "unknown".into())), ..crate::func_op(name, ty, body) });
        self.rw.ip = saved;
        Some(())
    }

    fn scalarize_1d(&mut self, op: OpId, operands: &[ValueId], vty: Type<'a>) -> ValueId {
        let Type::Shaped(s) = &vty else { return operands[0] };
        let n: i64 = s.dims().unwrap_or_default().iter().product();
        let elem = (*s.elem).clone();
        let idx = self.type_converter().and_then(|tc| tc.convert(&Type::Index)).unwrap_or(Type::int(64));
        let mut r = self.poison(vty.clone());
        for i in 0..n {
            let index = self.llvm_constant(Attribute::of_int(i.into(), idx.clone()), idx.clone());
            let scalars: Vec<ValueId> = operands
                .iter()
                .map(|v| if matches!(&self.rw.body[*v].ty, Type::Shaped(s) if s.kind == ShapedKind::Vector) { self.emit(llvm::ExtractElementOp { vector: *v, position: index, vector_ty: self.ty(*v), position_ty: self.ty(index), res: elem.clone(), ..Default::default() }) } else { *v })
                .collect();
            // the op itself on the elements: its operands and result types swapped, its attributes kept
            let mut scalar = self.rw.body[op].op.clone_box();
            {
                let mut parts = scalar.parts_mut();
                parts.operands.iter_mut().flat_map(|g| g.iter_mut()).zip(&scalars).for_each(|(o, v)| *o = *v);
                parts.results.iter_mut().flat_map(|g| g.iter_mut()).for_each(|t| *t = elem.clone());
            }
            let x = self.emit_box(scalar);
            r = self.emit(llvm::InsertElementOp { vector: r, value: x, position: index, value_ty: self.ty(x), position_ty: self.ty(index), res: vty.clone(), ..Default::default() });
        }
        r
    }

    fn scalarize(&mut self, op: OpId, operands: &[ValueId]) -> bool {
        let types = self.rw.body.types(operands);
        if types.iter().any(|t| matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Vector)) {
            let res = self.rw.body[self.rw.body[op].results[0]].ty.clone();
            let Some(vty) = self.converted(&res) else { return false };
            self.rw.set_before(op);
            let r = self.scalarize_1d(op, operands, vty);
            self.replace_values(op, &[r]);
            return true;
        }
        if types.iter().any(|t| matches!(LlvmType::try_from(t), Ok(LlvmType::Array(..)))) {
            self.rw.set_before(op);
            return self.unroll_vectors(op, operands, |cr, ty, pieces| cr.scalarize_1d(op, pieces, ty));
        }
        false
    }

    fn lib_call(&mut self, op: OpId, operands: &[ValueId], fns: &LibFns, approx: bool) -> bool {
        let res = self.rw.body[self.rw.body[op].results[0]].ty.clone();
        let boolean = matches!(res, Type::Integer { width: 1, .. });
        if self.parent_function(op).is_none() {
            return false;
        }
        self.rw.set_before(op);
        let f32t = Type::Float(FloatKind::F32);
        let mut casted = Vec::new();
        for v in operands {
            let t = self.rw.body[*v].ty.clone();
            let keep = !matches!(t, Type::Float(FloatKind::F16 | FloatKind::BF16)) || (!fns.f16.is_empty() && t == Type::Float(FloatKind::F16));
            casted.push(if keep { *v } else { self.emit(llvm::FPExtOp { arg: *v, arg_ty: self.ty(*v), res: f32t.clone(), ..Default::default() }) });
        }
        let cty = self.rw.body[casted[0]].ty.clone();
        let rty = if boolean { Type::int(32) } else { cty.clone() };
        let name = fns.name(&cty, approx);
        if name.is_empty() {
            return false;
        }
        let fty: Type<'a> = LlvmType::Func { ret: rty.clone().into(), params: self.rw.body.types(&casted), vararg: false }.into();
        if self.declare_before_function(op, name, fty).is_none() {
            return false;
        }
        let call = self.llvm_call(name, &casted, &[rty.clone()]);
        let r = self.rw.body[call].results[0];
        let orig = self.rw.body[operands[0]].ty.clone();
        let out = if rty == orig {
            r
        } else if boolean {
            let zero = self.llvm_constant(Attribute::i32(0), Type::int(32));
            self.emit(llvm::ICmpOp { lhs: r, rhs: zero, predicate: llvm::ICmpPredicate::Ne, lhs_ty: self.ty(r), res: Type::int(1), ..Default::default() })
        } else {
            self.emit(llvm::FPTruncOp { arg: r, arg_ty: self.ty(r), res: orig, ..Default::default() })
        };
        self.replace_values(op, &[out]);
        true
    }
}

pub fn file_line_col(loc: &str) -> Option<String> {
    let b = loc.as_bytes();
    let mut i = 0;
    while let Some(q) = loc[i..].find('"').map(|q| q + i) {
        let mut j = q + 1;
        while j < b.len() && b[j] != b'"' {
            j += if b[j] == b'\\' { 2 } else { 1 };
        }
        let rest = &loc[(j + 1).min(loc.len())..];
        let nums: Vec<&str> = rest.splitn(3, ':').skip(1).take(2).collect();
        if nums.len() == 2 {
            let line = nums[0];
            let col: String = nums[1].chars().take_while(char::is_ascii_digit).collect();
            if !line.is_empty() && line.chars().all(|c| c.is_ascii_digit()) && !col.is_empty() {
                return Some(alloc::format!("{}:{line}:{col}", &loc[q..=j]));
            }
        }
        i = j + 1;
        if i >= loc.len() {
            break;
        }
    }
    None
}
