//! `convert-index-to-spirv` (upstream `IndexToSPIRV.cpp`): index's ops as SPIR-V ones on the
//! integer `index` becomes (option `use-64bit-index`: `i64`, else `i32`); the divisions that round
//! as sequences of them; types by the SPIR-V type converter of the op's target environment

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, OpId, Type, ValueId, SSA};
use mlirformat::{builtin, index, spirv};
use moremath::Executor;

use crate::dialects::{SpirvConfig, SpirvDefaults, SpirvTypes};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, InDialect, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait IndexSpirvRegistry<'a>:
    mlirformat::Registry<'a>
    + mlirformat::Embed<index::IndexDialect<'a>>
    + Contains<builtin::UnrealizedConversionCast<'a>>
    + Contains<index::AddOp<'a>> + Contains<index::AndOp<'a>> + Contains<index::BoolConstantOp<'a>> + Contains<index::CastSOp<'a>> + Contains<index::CastUOp<'a>> + Contains<index::CeilDivSOp<'a>> + Contains<index::CeilDivUOp<'a>> + Contains<index::CmpOp<'a>> + Contains<index::ConstantOp<'a>> + Contains<index::DivSOp<'a>> + Contains<index::DivUOp<'a>> + Contains<index::FloorDivSOp<'a>> + Contains<index::MaxSOp<'a>> + Contains<index::MaxUOp<'a>> + Contains<index::MinSOp<'a>> + Contains<index::MinUOp<'a>> + Contains<index::MulOp<'a>> + Contains<index::OrOp<'a>> + Contains<index::RemSOp<'a>> + Contains<index::RemUOp<'a>> + Contains<index::ShlOp<'a>> + Contains<index::ShrSOp<'a>> + Contains<index::ShrUOp<'a>> + Contains<index::SizeOfOp<'a>> + Contains<index::SubOp<'a>> + Contains<index::XOrOp<'a>>
    + Contains<spirv::ConstantOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::ISubOp<'a>> + Contains<spirv::IMulOp<'a>> + Contains<spirv::SDivOp<'a>> + Contains<spirv::UDivOp<'a>> + Contains<spirv::SRemOp<'a>> + Contains<spirv::UModOp<'a>> + Contains<spirv::GLSMaxOp<'a>> + Contains<spirv::GLUMaxOp<'a>> + Contains<spirv::GLSMinOp<'a>> + Contains<spirv::GLUMinOp<'a>> + Contains<spirv::ShiftLeftLogicalOp<'a>> + Contains<spirv::ShiftRightArithmeticOp<'a>> + Contains<spirv::ShiftRightLogicalOp<'a>> + Contains<spirv::BitwiseAndOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::BitwiseXorOp<'a>> + Contains<spirv::SConvertOp<'a>> + Contains<spirv::UConvertOp<'a>> + Contains<spirv::SelectOp<'a>> + Contains<spirv::IEqualOp<'a>> + Contains<spirv::INotEqualOp<'a>> + Contains<spirv::SGreaterThanOp<'a>> + Contains<spirv::SGreaterThanEqualOp<'a>> + Contains<spirv::SLessThanOp<'a>> + Contains<spirv::SLessThanEqualOp<'a>> + Contains<spirv::UGreaterThanOp<'a>> + Contains<spirv::UGreaterThanEqualOp<'a>> + Contains<spirv::ULessThanOp<'a>> + Contains<spirv::ULessThanEqualOp<'a>> + Contains<spirv::LogicalAndOp<'a>> + Contains<spirv::LogicalEqualOp<'a>> + Contains<spirv::LogicalNotEqualOp<'a>>
{
}

impl<'a, O> IndexSpirvRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + mlirformat::Embed<index::IndexDialect<'a>>
        + Contains<builtin::UnrealizedConversionCast<'a>>
        + Contains<index::AddOp<'a>> + Contains<index::AndOp<'a>> + Contains<index::BoolConstantOp<'a>> + Contains<index::CastSOp<'a>> + Contains<index::CastUOp<'a>> + Contains<index::CeilDivSOp<'a>> + Contains<index::CeilDivUOp<'a>> + Contains<index::CmpOp<'a>> + Contains<index::ConstantOp<'a>> + Contains<index::DivSOp<'a>> + Contains<index::DivUOp<'a>> + Contains<index::FloorDivSOp<'a>> + Contains<index::MaxSOp<'a>> + Contains<index::MaxUOp<'a>> + Contains<index::MinSOp<'a>> + Contains<index::MinUOp<'a>> + Contains<index::MulOp<'a>> + Contains<index::OrOp<'a>> + Contains<index::RemSOp<'a>> + Contains<index::RemUOp<'a>> + Contains<index::ShlOp<'a>> + Contains<index::ShrSOp<'a>> + Contains<index::ShrUOp<'a>> + Contains<index::SizeOfOp<'a>> + Contains<index::SubOp<'a>> + Contains<index::XOrOp<'a>>
        + Contains<spirv::ConstantOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::ISubOp<'a>> + Contains<spirv::IMulOp<'a>> + Contains<spirv::SDivOp<'a>> + Contains<spirv::UDivOp<'a>> + Contains<spirv::SRemOp<'a>> + Contains<spirv::UModOp<'a>> + Contains<spirv::GLSMaxOp<'a>> + Contains<spirv::GLUMaxOp<'a>> + Contains<spirv::GLSMinOp<'a>> + Contains<spirv::GLUMinOp<'a>> + Contains<spirv::ShiftLeftLogicalOp<'a>> + Contains<spirv::ShiftRightArithmeticOp<'a>> + Contains<spirv::ShiftRightLogicalOp<'a>> + Contains<spirv::BitwiseAndOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::BitwiseXorOp<'a>> + Contains<spirv::SConvertOp<'a>> + Contains<spirv::UConvertOp<'a>> + Contains<spirv::SelectOp<'a>> + Contains<spirv::IEqualOp<'a>> + Contains<spirv::INotEqualOp<'a>> + Contains<spirv::SGreaterThanOp<'a>> + Contains<spirv::SGreaterThanEqualOp<'a>> + Contains<spirv::SLessThanOp<'a>> + Contains<spirv::SLessThanEqualOp<'a>> + Contains<spirv::UGreaterThanOp<'a>> + Contains<spirv::UGreaterThanEqualOp<'a>> + Contains<spirv::ULessThanOp<'a>> + Contains<spirv::ULessThanEqualOp<'a>> + Contains<spirv::LogicalAndOp<'a>> + Contains<spirv::LogicalEqualOp<'a>> + Contains<spirv::LogicalNotEqualOp<'a>>
{
}

/// A SPIR-V op of two operands
#[derive(Clone, Copy)]
enum Bin {
    Add,
    Sub,
    Mul,
    SDiv,
    UDiv,
    SRem,
    UMod,
    SMax,
    UMax,
    SMin,
    UMin,
    Shl,
    ShrS,
    ShrU,
    And,
    Or,
    Xor,
    Eq,
    Ne,
    Sgt,
    Sge,
    Slt,
    Sle,
    Ugt,
    Uge,
    Ult,
    Ule,
    LogicalAnd,
    LogicalEq,
    LogicalNe,
}

impl Bin {
    /// A comparison, of an `i1` result
    fn is_cmp(self) -> bool {
        matches!(self, Bin::Eq | Bin::Ne | Bin::Sgt | Bin::Sge | Bin::Slt | Bin::Sle | Bin::Ugt | Bin::Uge | Bin::Ult | Bin::Ule | Bin::LogicalAnd | Bin::LogicalEq | Bin::LogicalNe)
    }

    /// The comparison of `index.cmp` predicate `p`
    fn of_pred(p: &str) -> Option<Bin> {
        Some(match p {
            "eq" => Bin::Eq,
            "ne" => Bin::Ne,
            "sgt" => Bin::Sgt,
            "sge" => Bin::Sge,
            "slt" => Bin::Slt,
            "sle" => Bin::Sle,
            "ugt" => Bin::Ugt,
            "uge" => Bin::Uge,
            "ult" => Bin::Ult,
            "ule" => Bin::Ule,
            _ => return None,
        })
    }
}

/// What builds at the rewriter's insertion point
struct S<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: IndexSpirvRegistry<'a>> S<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    /// `to` of `l` and `r`
    fn bin(&mut self, to: Bin, l: ValueId, r: ValueId) -> ValueId {
        let ty = self.ty(l);
        let (operand1, operand2) = (l, r);
        let rw = &mut *self.rw;
        if to.is_cmp() {
            let (operand1_ty, result) = (ty.clone(), ty.i1_like());
            return match to {
                Bin::Eq => rw.put(spirv::IEqualOp::default(), spirv::IEqualOp::state(spirv::IEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
                Bin::Ne => rw.put(spirv::INotEqualOp::default(), spirv::INotEqualOp::state(spirv::INotEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
                Bin::Sgt => rw.put(spirv::SGreaterThanOp::default(), spirv::SGreaterThanOp::state(spirv::SGreaterThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
                Bin::Sge => rw.put(spirv::SGreaterThanEqualOp::default(), spirv::SGreaterThanEqualOp::state(spirv::SGreaterThanEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
                Bin::Slt => rw.put(spirv::SLessThanOp::default(), spirv::SLessThanOp::state(spirv::SLessThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
                Bin::Sle => rw.put(spirv::SLessThanEqualOp::default(), spirv::SLessThanEqualOp::state(spirv::SLessThanEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
                Bin::Ugt => rw.put(spirv::UGreaterThanOp::default(), spirv::UGreaterThanOp::state(spirv::UGreaterThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
                Bin::Uge => rw.put(spirv::UGreaterThanEqualOp::default(), spirv::UGreaterThanEqualOp::state(spirv::UGreaterThanEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
                Bin::Ult => rw.put(spirv::ULessThanOp::default(), spirv::ULessThanOp::state(spirv::ULessThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
                Bin::Ule => rw.put(spirv::ULessThanEqualOp::default(), spirv::ULessThanEqualOp::state(spirv::ULessThanEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
                Bin::LogicalAnd => rw.put(spirv::LogicalAndOp::default(), spirv::LogicalAndOp::state(spirv::LogicalAndOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
                Bin::LogicalEq => rw.put(spirv::LogicalEqualOp::default(), spirv::LogicalEqualOp::state(spirv::LogicalEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
                _ => rw.put(spirv::LogicalNotEqualOp::default(), spirv::LogicalNotEqualOp::state(spirv::LogicalNotEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            };
        }
        let result = ty;
        let (lhs, rhs) = (l, r);
        match to {
            Bin::Add => rw.put(spirv::IAddOp::default(), spirv::IAddOp::state(spirv::IAddOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::Sub => rw.put(spirv::ISubOp::default(), spirv::ISubOp::state(spirv::ISubOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::Mul => rw.put(spirv::IMulOp::default(), spirv::IMulOp::state(spirv::IMulOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::SDiv => rw.put(spirv::SDivOp::default(), spirv::SDivOp::state(spirv::SDivOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::UDiv => rw.put(spirv::UDivOp::default(), spirv::UDivOp::state(spirv::UDivOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::SRem => rw.put(spirv::SRemOp::default(), spirv::SRemOp::state(spirv::SRemOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::UMod => rw.put(spirv::UModOp::default(), spirv::UModOp::state(spirv::UModOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::SMax => rw.put(spirv::GLSMaxOp::default(), spirv::GLSMaxOp::state(spirv::GLSMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::UMax => rw.put(spirv::GLUMaxOp::default(), spirv::GLUMaxOp::state(spirv::GLUMaxOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::SMin => rw.put(spirv::GLSMinOp::default(), spirv::GLSMinOp::state(spirv::GLSMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::UMin => rw.put(spirv::GLUMinOp::default(), spirv::GLUMinOp::state(spirv::GLUMinOpParts { lhs, rhs, result }, Vec::new(), None)),
            Bin::Shl => {
                let operand2_ty = self_ty(rw, operand2);
                rw.put(spirv::ShiftLeftLogicalOp::default(), spirv::ShiftLeftLogicalOp::state(spirv::ShiftLeftLogicalOpParts { operand1, operand2, operand2_ty, result }, Vec::new(), None))
            }
            Bin::ShrS => {
                let operand2_ty = self_ty(rw, operand2);
                rw.put(spirv::ShiftRightArithmeticOp::default(), spirv::ShiftRightArithmeticOp::state(spirv::ShiftRightArithmeticOpParts { operand1, operand2, operand2_ty, result }, Vec::new(), None))
            }
            Bin::ShrU => {
                let operand2_ty = self_ty(rw, operand2);
                rw.put(spirv::ShiftRightLogicalOp::default(), spirv::ShiftRightLogicalOp::state(spirv::ShiftRightLogicalOpParts { operand1, operand2, operand2_ty, result }, Vec::new(), None))
            }
            Bin::And => rw.put(spirv::BitwiseAndOp::default(), spirv::BitwiseAndOp::state(spirv::BitwiseAndOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::Or => rw.put(spirv::BitwiseOrOp::default(), spirv::BitwiseOrOp::state(spirv::BitwiseOrOpParts { operand1, operand2, result }, Vec::new(), None)),
            _ => rw.put(spirv::BitwiseXorOp::default(), spirv::BitwiseXorOp::state(spirv::BitwiseXorOpParts { operand1, operand2, result }, Vec::new(), None)),
        }
    }

    /// The constant `v` of integer type `ty`
    fn int(&mut self, ty: &Type<'a>, v: i64) -> ValueId {
        self.constant(Attribute::integer(i128::from(v), ty.clone()), ty.clone())
    }

    fn constant(&mut self, value: Attribute<'a>, constant: Type<'a>) -> ValueId {
        self.rw.put(spirv::ConstantOp { value }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant }, Vec::new(), None))
    }

    /// `spirv.Select` of `condition`
    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> ValueId {
        let (condition_ty, result) = (self.ty(condition), self.ty(true_value));
        self.rw.put(spirv::SelectOp::default(), spirv::SelectOp::state(spirv::SelectOpParts { condition, true_value, false_value, condition_ty, result }, Vec::new(), None))
    }

    /// `ceildivs(n, m)`: `(n > 0) == (m > 0) && n != 0 ? (n + (m > 0 ? -1 : 1)) / m + 1 : -(-n / m)`
    fn ceildivs(&mut self, n: ValueId, m: ValueId) -> ValueId {
        let t = self.ty(n);
        let (zero, pos_one, neg_one) = (self.int(&t, 0), self.int(&t, 1), self.int(&t, -1));
        let m_pos = self.bin(Bin::Sgt, m, zero);
        let x = self.select(m_pos, neg_one, pos_one);
        let n_plus_x = self.bin(Bin::Add, n, x);
        let q = self.bin(Bin::SDiv, n_plus_x, m);
        let pos = self.bin(Bin::Add, q, pos_one);
        let neg_n = self.bin(Bin::Sub, zero, n);
        let neg_q = self.bin(Bin::SDiv, neg_n, m);
        let neg = self.bin(Bin::Sub, zero, neg_q);
        let n_pos = self.bin(Bin::Sgt, n, zero);
        let same = self.bin(Bin::LogicalEq, n_pos, m_pos);
        let nz = self.bin(Bin::Ne, n, zero);
        let cmp = self.bin(Bin::LogicalAnd, same, nz);
        self.select(cmp, pos, neg)
    }

    /// `ceildivu(n, m)`: `n == 0 ? 0 : (n - 1) / m + 1`
    fn ceildivu(&mut self, n: ValueId, m: ValueId) -> ValueId {
        let t = self.ty(n);
        let (zero, one) = (self.int(&t, 0), self.int(&t, 1));
        let minus_one = self.bin(Bin::Sub, n, one);
        let q = self.bin(Bin::UDiv, minus_one, m);
        let plus_one = self.bin(Bin::Add, q, one);
        let cmp = self.bin(Bin::Eq, n, zero);
        self.select(cmp, zero, plus_one)
    }

    /// `floordivs(n, m)`: `(n < 0) != (m < 0) && n != 0 ? -1 - ((m < 0 ? 1 : -1) - n) / m : n / m`
    fn floordivs(&mut self, n: ValueId, m: ValueId) -> ValueId {
        let t = self.ty(n);
        let (zero, pos_one, neg_one) = (self.int(&t, 0), self.int(&t, 1), self.int(&t, -1));
        let m_neg = self.bin(Bin::Slt, m, zero);
        let x = self.select(m_neg, pos_one, neg_one);
        let x_minus_n = self.bin(Bin::Sub, x, n);
        let q = self.bin(Bin::SDiv, x_minus_n, m);
        let neg = self.bin(Bin::Sub, neg_one, q);
        let pos = self.bin(Bin::SDiv, n, m);
        let n_neg = self.bin(Bin::Slt, n, zero);
        let diff = self.bin(Bin::LogicalNe, n_neg, m_neg);
        let nz = self.bin(Bin::Ne, n, zero);
        let cmp = self.bin(Bin::LogicalAnd, diff, nz);
        self.select(cmp, neg, pos)
    }
}

fn self_ty<'a, O: IndexSpirvRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, v: ValueId) -> Type<'a> {
    rw.ssa().value_type(v).clone()
}

/// The SPIR-V op of an index op of two operands, its result the operands' type
fn binary_of<'a, O: IndexSpirvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Bin> {
    Some(if ssa.is::<index::AddOp<'a>>(op) {
        Bin::Add
    } else if ssa.is::<index::SubOp<'a>>(op) {
        Bin::Sub
    } else if ssa.is::<index::MulOp<'a>>(op) {
        Bin::Mul
    } else if ssa.is::<index::DivSOp<'a>>(op) {
        Bin::SDiv
    } else if ssa.is::<index::DivUOp<'a>>(op) {
        Bin::UDiv
    } else if ssa.is::<index::RemSOp<'a>>(op) {
        Bin::SRem
    } else if ssa.is::<index::RemUOp<'a>>(op) {
        Bin::UMod
    } else if ssa.is::<index::MaxSOp<'a>>(op) {
        Bin::SMax
    } else if ssa.is::<index::MaxUOp<'a>>(op) {
        Bin::UMax
    } else if ssa.is::<index::MinSOp<'a>>(op) {
        Bin::SMin
    } else if ssa.is::<index::MinUOp<'a>>(op) {
        Bin::UMin
    } else if ssa.is::<index::ShlOp<'a>>(op) {
        Bin::Shl
    } else if ssa.is::<index::ShrSOp<'a>>(op) {
        Bin::ShrS
    } else if ssa.is::<index::ShrUOp<'a>>(op) {
        Bin::ShrU
    } else if ssa.is::<index::AndOp<'a>>(op) {
        Bin::And
    } else if ssa.is::<index::OrOp<'a>>(op) {
        Bin::Or
    } else if ssa.is::<index::XOrOp<'a>>(op) {
        Bin::Xor
    } else {
        return None;
    })
}

/// Lowers index op `op` on the type converter `tc`
fn lower<'a, O: IndexSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, tc: &SpirvTypes) -> bool {
    let index_ty: Type<'a> = tc.index();
    let operand = |rw: &mut Rewriter<'_, 'a, O>, i: usize| -> Option<ValueId> {
        let v = rw.ssa().operand(op, i);
        let to = tc.convert(rw.ssa().value_type(v))?;
        Some(rw.materialize(v, to))
    };
    let ssa = rw.ssa();
    if let Some(c) = ssa.get::<index::ConstantOp<'a>>(op) {
        let value = Attribute::integer(i128::from(c.value), index_ty.clone());
        let v = S { rw }.constant(value, index_ty);
        rw.replace_converted(op, &[v]);
        return true;
    }
    if let Some(c) = ssa.get::<index::BoolConstantOp<'a>>(op) {
        let value = c.value.clone();
        let v = S { rw }.constant(value, Type::I1);
        rw.replace_converted(op, &[v]);
        return true;
    }
    if ssa.is::<index::SizeOfOp<'a>>(op) {
        let w = index_ty.bit_width().unwrap_or(32);
        let v = S { rw }.int(&index_ty, i64::from(w));
        rw.replace_converted(op, &[v]);
        return true;
    }
    if let Some(signed) = if ssa.is::<index::CastSOp<'a>>(op) {
        Some(true)
    } else if ssa.is::<index::CastUOp<'a>>(op) {
        Some(false)
    } else {
        None
    } {
        // the input's converted type, the result's own unless it is `index`
        let Some(input) = operand(rw, 0) else { return false };
        let src = rw.ssa().value_type(input).clone();
        let dst = match rw.ssa().value_type(rw.ssa().result(op, 0)) {
            Type::Index => index_ty,
            t => t.clone(),
        };
        let v = if src == dst {
            input
        } else if signed {
            rw.put(spirv::SConvertOp::default(), spirv::SConvertOp::state(spirv::SConvertOpParts { operand: input, operand_ty: src, result: dst }, Vec::new(), None))
        } else {
            rw.put(spirv::UConvertOp::default(), spirv::UConvertOp::state(spirv::UConvertOpParts { operand: input, operand_ty: src, result: dst }, Vec::new(), None))
        };
        rw.replace_converted(op, &[v]);
        return true;
    }
    let cmp = ssa.get::<index::CmpOp<'a>>(op).map(|c| {
        let text = c.pred.case_of("index.cmp_predicate").map(alloc::string::String::from);
        text.and_then(|t| Bin::of_pred(t.trim().trim_start_matches('<').trim_end_matches('>').rsplit(' ').next().unwrap_or("")))
    });
    let kind = if ssa.is::<index::CeilDivSOp<'a>>(op) {
        0
    } else if ssa.is::<index::CeilDivUOp<'a>>(op) {
        1
    } else if ssa.is::<index::FloorDivSOp<'a>>(op) {
        2
    } else {
        3
    };
    let bin = binary_of(ssa, op);
    if cmp.is_none() && bin.is_none() && kind == 3 {
        return false;
    }
    let (Some(l), Some(r)) = (operand(rw, 0), operand(rw, 1)) else { return false };
    let mut s = S { rw };
    let v = match (cmp, bin, kind) {
        (Some(Some(c)), _, _) => s.bin(c, l, r),
        (Some(None), _, _) => return false,
        (None, Some(b), _) => s.bin(b, l, r),
        (None, None, 0) => s.ceildivs(l, r),
        (None, None, 1) => s.ceildivu(l, r),
        _ => s.floordivs(l, r),
    };
    rw.replace_converted(op, &[v]);
    true
}

/// The lowering of index's ops, on options `C`
pub struct IndexToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: IndexSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for IndexToSpirv<C> {
    const NAME: &'static str = "IndexToSpirv";

    fn matches(op: &O) -> bool {
        mlirformat::Embed::<index::IndexDialect<'a>>::as_dialect(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        lower(rw, op, &tc)
    }
}

/// The patterns, on options `C`
pub(crate) type PatternsOf<C> = (IndexToSpirv<C>, ());

/// `convert-index-to-spirv`, on any op: index illegal; option `use-64bit-index`
pub struct ConvertIndexToSpirv;

impl<'a, O: IndexSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertIndexToSpirv {
    const NAME: &'static str = "convert-index-to-spirv";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        if options.flag("use-64bit-index", false)? {
            let patterns: Selection<'a, O, PatternsOf<SpirvDefaults<true>>> = Selection::all();
            apply_type_conversion::<O, _, (), (InDialect<index::IndexDialect<'a>>, ())>(ssa, op, &patterns)
        } else {
            let patterns: Selection<'a, O, PatternsOf<SpirvDefaults<false>>> = Selection::all();
            apply_type_conversion::<O, _, (), (InDialect<index::IndexDialect<'a>>, ())>(ssa, op, &patterns)
        }
    }
}
