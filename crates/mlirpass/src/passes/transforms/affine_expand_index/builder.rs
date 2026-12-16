//! 展开时建 arith op 的插入点：都建在被展开的 op 之前。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{ApInt, Attribute, Const, IntoStatic, OpId, Scalar, Type, ValueId};
use mlirformat::dialects::{arith, vector};
use mlirformat::OverflowFlags;

use crate::Rewriter;

pub(super) struct IndexBuilder<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    before: OpId,
    /// 结果类型：`index` 或 `vector<..xindex>`
    ty: Type<'static>,
}

impl<'r, 's, 'a> IndexBuilder<'r, 's, 'a> {
    pub(super) fn new(rw: &'r mut Rewriter<'s, 'a>, before: OpId, ty: Type<'static>) -> Self {
        Self { rw, before, ty }
    }

    pub(super) fn rw(&mut self) -> &mut Rewriter<'s, 'a> {
        self.rw
    }

    fn put<T: mlircontext::Op<'a>>(&mut self, t: &T) -> ValueId {
        let o = self.rw.create(t, self.before);
        self.rw.ssa().op(o).result(0)
    }

    /// `arith.constant <c>`，类型为 `ty`（向量时是 splat）
    fn constant_of(&mut self, c: i64, ty: Type<'static>) -> ValueId {
        let k = Const { ty: ty.clone(), values: vec![Scalar::Int(ApInt::new(64, i128::from(c)))], elements: ty != Type::Index };
        self.put(&arith::Constant { value: Attribute::from(k).into_static(), result: self.rw.ssa().interners().legacy_ty(&ty), ..Default::default() })
    }

    /// `arith.constant <c> : index`
    pub(super) fn index(&mut self, c: i64) -> ValueId {
        self.constant_of(c, Type::Index)
    }

    /// 和结果同类型的 0
    pub(super) fn zero(&mut self) -> ValueId {
        self.constant_of(0, self.ty.clone())
    }

    /// 标量 `index` 的值配成结果类型：向量时广播（常量步长直接建 splat 常量，同上游广播折叠的结果）
    pub(super) fn broadcast(&mut self, v: ValueId) -> ValueId {
        if *self.rw.ssa().value(v).ty() == self.ty {
            return v;
        }
        if let Some(c) = self.rw.behaviors().fold().constant_of(self.rw.ctx(), self.rw.ssa(), v).and_then(|k| k.scalar_i64()) {
            return self.constant_of(c, self.ty.clone());
        }
        let vector = self.rw.ssa().interners().legacy_ty(&self.ty);
        self.put(&vector::BroadcastOp { source: v, vector, ..Default::default() })
    }

    fn flags(names: &str) -> OverflowFlags {
        names.split(',').map(str::trim).fold(OverflowFlags::NONE, |f, w| f.union(if w == "nuw" { OverflowFlags::NUW } else { OverflowFlags::NSW }))
    }

    /// `arith.muli lhs, rhs overflow<flags>`，类型同 `lhs`
    pub(super) fn mul(&mut self, lhs: ValueId, rhs: ValueId, flags: &str) -> ValueId {
        let result_id = self.rw.ssa().value(lhs).ty_id();
        let result = self.rw.ssa().value(lhs).ty().owned();
        self.put(&arith::MulI { lhs, rhs, overflow_flags: Self::flags(flags), result: result_id, ..Default::default() })
    }

    /// `arith.addi lhs, rhs overflow<nsw>`
    pub(super) fn add(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result_id = self.rw.ssa().value(lhs).ty_id();
        let result = self.rw.ssa().value(lhs).ty().owned();
        self.put(&arith::AddI { lhs, rhs, overflow_flags: Self::flags("nsw"), result: result_id, ..Default::default() })
    }

    pub(super) fn floordiv(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.put(&arith::FloorDivSI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&self.ty), ..Default::default() })
    }

    pub(super) fn div(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.put(&arith::DivSI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&self.ty), ..Default::default() })
    }

    /// 非负余数：`r = x rem s; r < 0 ? r + s : r`
    pub(super) fn modulo(&mut self, x: ValueId, s: ValueId, zero: ValueId) -> ValueId {
        let r = self.put(&arith::RemSI { lhs: x, rhs: s, result: self.rw.ssa().interners().legacy_ty(&self.ty), ..Default::default() });
        let neg = self.put(&arith::CmpI { predicate: arith::CmpIPredicate::slt, lhs: r, rhs: zero, result: self.rw.ssa().interners().legacy_ty(&self.ty.i1_like()), ..Default::default() });
        let corrected = self.add(r, s);
        self.put(&arith::Select { condition: neg, true_value: corrected, false_value: r, result: self.rw.ssa().interners().legacy_ty(&self.ty), ..Default::default() })
    }

    /// 上游 `computeStrides`：基（不含最外界）的各后缀积，含整个基的积；`dynamic` 多出的在前面，不用
    pub(super) fn strides(&mut self, dynamic: &[ValueId], statics: &[i64], non_negative: bool) -> Vec<ValueId> {
        let flags = if non_negative { "nsw, nuw" } else { "nsw" };
        let mut out = Vec::with_capacity(statics.len());
        let mut di = dynamic.len();
        let mut dynamic_part: Option<ValueId> = None;
        let mut static_part = 1i64;
        for &e in statics.iter().rev() {
            if e == i64::MIN {
                let d = dynamic[di - 1];
                dynamic_part = Some(match dynamic_part {
                    Some(p) => self.mul(p, d, flags),
                    None => d,
                });
                di -= 1;
            } else {
                static_part *= e;
            }
            match dynamic_part {
                Some(p) if static_part == 1 => out.push(p),
                _ => {
                    let c = self.index(static_part);
                    out.push(match dynamic_part {
                        Some(p) => self.mul(p, c, flags),
                        None => c,
                    });
                }
            }
        }
        out.reverse();
        out
    }
}
