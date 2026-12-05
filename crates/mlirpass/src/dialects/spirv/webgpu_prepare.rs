//! `spirv-webgpu-prepare` (upstream `WebGPUPreparePass`, SPIRV/Transforms/SPIRVWebGPUTransforms.cpp):
//! the ops WebGPU does not have expanded: 32-bit `spirv.SMulExtended` / `spirv.UMulExtended` into
//! 16-bit pieces, `spirv.IAddCarry` / `spirv.ISubBorrow` into the plain op and a compare,
//! `spirv.IsInf` / `spirv.IsNan` into `false`

use alloc::boxed::Box;

use alloc::vec::Vec;
use mlircontext::{ApInt, Attribute, Const, Contains, Error, OpId, Scalar, Shaped, Type, ValueId, SSA};
use mlirformat::spirv;
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

/// The ops the patterns look at or make
pub(crate) trait WebgpuRegistry<'a>:
    mlirformat::Registry<'a> + Contains<spirv::SMulExtendedOp<'a>> + Contains<spirv::UMulExtendedOp<'a>> + Contains<spirv::IAddCarryOp<'a>> + Contains<spirv::ISubBorrowOp<'a>> + Contains<spirv::IsInfOp<'a>> + Contains<spirv::IsNanOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::BitwiseAndOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::ShiftRightLogicalOp<'a>> + Contains<spirv::ShiftRightArithmeticOp<'a>> + Contains<spirv::ShiftLeftLogicalOp<'a>> + Contains<spirv::IMulOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::ISubOp<'a>> + Contains<spirv::ULessThanOp<'a>> + Contains<spirv::SelectOp<'a>> + Contains<spirv::CompositeConstructOp<'a>>
{
}

impl<'a, O> WebgpuRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Contains<spirv::SMulExtendedOp<'a>> + Contains<spirv::UMulExtendedOp<'a>> + Contains<spirv::IAddCarryOp<'a>> + Contains<spirv::ISubBorrowOp<'a>> + Contains<spirv::IsInfOp<'a>> + Contains<spirv::IsNanOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::BitwiseAndOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::ShiftRightLogicalOp<'a>> + Contains<spirv::ShiftRightArithmeticOp<'a>> + Contains<spirv::ShiftLeftLogicalOp<'a>> + Contains<spirv::IMulOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::ISubOp<'a>> + Contains<spirv::ULessThanOp<'a>> + Contains<spirv::SelectOp<'a>> + Contains<spirv::CompositeConstructOp<'a>>
{
}

fn scalar_or_splat<'a>(ty: &Type<'a>, v: i128) -> Attribute<'a> {
    let w = ty.element_type().bit_width().unwrap_or(32);
    match ty {
        Type::Shaped(_) => Const::splat(Scalar::Int(ApInt::new(w, v)), ty.clone()).into(),
        t => Attribute::integer(v, t.clone()),
    }
}

/// `ty` with element type `i1`
fn bools<'a>(ty: &Type<'a>) -> Type<'a> {
    match ty {
        Type::Shaped(s) => Type::Shaped(Box::new(Shaped { elem: Type::int(1).into(), ..*s.clone() })),
        _ => Type::int(1),
    }
}

/// The two operands of `op` and their type, where it is of 32-bit integers
fn i32_operands<'a, O: WebgpuRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<(ValueId, ValueId, Type<'a>)> {
    let [l, r] = ssa.operands(op)[..] else { return None };
    let ty = ssa.value_type(l).clone();
    matches!(ty.element_type(), Type::Integer { width: 32, .. }).then_some((l, r, ty))
}

/// What the expansions build with
struct W<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
    ty: Type<'a>,
}

#[derive(Clone, Copy)]
enum Bin {
    And,
    Or,
    Mul,
    Add,
    Sub,
}

#[derive(Clone, Copy)]
enum Shift {
    RightLogical,
    RightArithmetic,
    Left,
}

impl<'a, O: WebgpuRegistry<'a>> W<'_, '_, 'a, O> {
    fn constant(&mut self, v: i128) -> ValueId {
        let ty = self.ty.clone();
        self.rw.put(spirv::ConstantOp { value: scalar_or_splat(&ty, v) }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant: ty }, Vec::new(), None))
    }

    fn bin(&mut self, k: Bin, operand1: ValueId, operand2: ValueId) -> ValueId {
        let result = self.ty.clone();
        let rw = &mut *self.rw;
        match k {
            Bin::And => rw.put(spirv::BitwiseAndOp::default(), spirv::BitwiseAndOp::state(spirv::BitwiseAndOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::Or => rw.put(spirv::BitwiseOrOp::default(), spirv::BitwiseOrOp::state(spirv::BitwiseOrOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::Mul => rw.put(spirv::IMulOp::default(), spirv::IMulOp::state(spirv::IMulOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::Add => rw.put(spirv::IAddOp::default(), spirv::IAddOp::state(spirv::IAddOpParts { operand1, operand2, result }, Vec::new(), None)),
            Bin::Sub => rw.put(spirv::ISubOp::default(), spirv::ISubOp::state(spirv::ISubOpParts { operand1, operand2, result }, Vec::new(), None)),
        }
    }

    fn shift(&mut self, k: Shift, operand1: ValueId, operand2: ValueId) -> ValueId {
        let result = self.ty.clone();
        let operand2_ty = self.rw.ssa().value_type(operand2).clone();
        let rw = &mut *self.rw;
        match k {
            Shift::RightLogical => rw.put(spirv::ShiftRightLogicalOp::default(), spirv::ShiftRightLogicalOp::state(spirv::ShiftRightLogicalOpParts { operand1, operand2, operand2_ty, result }, Vec::new(), None)),
            Shift::RightArithmetic => rw.put(spirv::ShiftRightArithmeticOp::default(), spirv::ShiftRightArithmeticOp::state(spirv::ShiftRightArithmeticOpParts { operand1, operand2, operand2_ty, result }, Vec::new(), None)),
            Shift::Left => rw.put(spirv::ShiftLeftLogicalOp::default(), spirv::ShiftLeftLogicalOp::state(spirv::ShiftLeftLogicalOpParts { operand1, operand2, operand2_ty, result }, Vec::new(), None)),
        }
    }

    /// `a + b`, `b` itself where `a` is the zero constant (upstream's folded `spirv.IAdd`)
    fn add_or_fold(&mut self, a: ValueId, b: ValueId, zero: ValueId) -> ValueId {
        if a == zero { b } else { self.bin(Bin::Add, a, b) }
    }

    /// `op` replaced by the composite of `parts`
    fn composite(&mut self, op: OpId, parts: [ValueId; 2]) {
        let ssa = self.rw.ssa();
        let result = ssa.value_type(ssa.result(op, 0)).clone();
        let constituents_ty = parts.iter().map(|v| ssa.value_type(*v).clone()).collect();
        let v = self.rw.put(spirv::CompositeConstructOp::default(), spirv::CompositeConstructOp::state(spirv::CompositeConstructOpParts { constituents: parts.to_vec(), constituents_ty, result }, Vec::new(), None));
        self.rw.replace_op(op, &[v]);
    }

    /// The 64-bit product of `lhs` and `rhs` as two 32-bit halves, in 16-bit pieces
    fn extended_mul(&mut self, op: OpId, lhs: ValueId, rhs: ValueId, signed: bool) {
        let mask = self.constant((1 << 16) - 1);
        let c16 = self.constant(16);
        let c0 = self.constant(0);
        let (ll, lh) = (self.bin(Bin::And, lhs, mask), self.shift(Shift::RightLogical, lhs, c16));
        let le = if signed {
            let s = self.shift(Shift::RightArithmetic, lhs, c16);
            self.shift(Shift::RightLogical, s, c16)
        } else {
            c0
        };
        let (rl, rh) = (self.bin(Bin::And, rhs, mask), self.shift(Shift::RightLogical, rhs, c16));
        let re = if signed {
            let s = self.shift(Shift::RightArithmetic, rhs, c16);
            self.shift(Shift::RightLogical, s, c16)
        } else {
            c0
        };
        let (ld, rd) = ([ll, lh, le, le], [rl, rh, re, re]);
        let mut res = [c0; 4];
        for (i, l) in ld.iter().enumerate() {
            for (j, r) in rd.iter().enumerate() {
                if i + j >= 4 || *l == c0 || *r == c0 {
                    continue;
                }
                let mul = self.bin(Bin::Mul, *l, *r);
                let cur = self.add_or_fold(res[i + j], mul, c0);
                res[i + j] = self.bin(Bin::And, cur, mask);
                if i + j + 1 != 4 {
                    let h = self.shift(Shift::RightLogical, cur, c16);
                    res[i + j + 1] = self.add_or_fold(res[i + j + 1], h, c0);
                }
            }
        }
        let hb = self.shift(Shift::Left, res[1], c16);
        let lo = self.bin(Bin::Or, res[0], hb);
        let hb = self.shift(Shift::Left, res[3], c16);
        let hi = self.bin(Bin::Or, res[2], hb);
        self.composite(op, [lo, hi]);
    }

    /// `l + r` / `l - r` and its carry / borrow as a composite
    fn carry_borrow(&mut self, op: OpId, l: ValueId, r: ValueId, sub: bool) {
        let one = self.constant(1);
        let zero = self.constant(0);
        let out = self.bin(if sub { Bin::Sub } else { Bin::Add }, l, r);
        let [a, b] = if sub { [l, r] } else { [out, l] };
        let operand1_ty = self.ty.clone();
        let cmp = self.rw.put(spirv::ULessThanOp::default(), spirv::ULessThanOp::state(spirv::ULessThanOpParts { operand1: a, operand2: b, operand1_ty, result: bools(&self.ty) }, Vec::new(), None));
        let condition_ty = self.rw.ssa().value_type(cmp).clone();
        let result = self.ty.clone();
        let flag = self.rw.put(spirv::SelectOp::default(), spirv::SelectOp::state(spirv::SelectOpParts { condition: cmp, true_value: one, false_value: zero, condition_ty, result }, Vec::new(), None));
        self.composite(op, [out, flag]);
    }
}

/// Which expansion a pattern is
#[derive(Clone, Copy)]
enum Kind {
    SMulExtended,
    UMulExtended,
    IAddCarry,
    ISubBorrow,
    IsInf,
    IsNan,
}

/// An expansion, as a type
trait Expansion {
    const KIND: Kind;
    const NAME: &'static str;
}

/// `ExpandSMulExtendedPattern`
pub struct ExpandSMulExtendedPattern;
/// `ExpandUMulExtendedPattern`
pub struct ExpandUMulExtendedPattern;
/// `ExpandAddCarryPattern`
pub struct ExpandAddCarryPattern;
/// `ExpandSubBorrowPattern`
pub struct ExpandSubBorrowPattern;
/// `ExpandIsInfPattern`
pub struct ExpandIsInfPattern;
/// `ExpandIsNanPattern`
pub struct ExpandIsNanPattern;

impl Expansion for ExpandSMulExtendedPattern {
    const KIND: Kind = Kind::SMulExtended;
    const NAME: &'static str = "ExpandSMulExtendedPattern";
}

impl Expansion for ExpandUMulExtendedPattern {
    const KIND: Kind = Kind::UMulExtended;
    const NAME: &'static str = "ExpandUMulExtendedPattern";
}

impl Expansion for ExpandAddCarryPattern {
    const KIND: Kind = Kind::IAddCarry;
    const NAME: &'static str = "ExpandAddCarryPattern";
}

impl Expansion for ExpandSubBorrowPattern {
    const KIND: Kind = Kind::ISubBorrow;
    const NAME: &'static str = "ExpandSubBorrowPattern";
}

impl Expansion for ExpandIsInfPattern {
    const KIND: Kind = Kind::IsInf;
    const NAME: &'static str = "ExpandIsInfPattern";
}

impl Expansion for ExpandIsNanPattern {
    const KIND: Kind = Kind::IsNan;
    const NAME: &'static str = "ExpandIsNanPattern";
}

/// The pattern of expansion `E`
pub struct Expand<E>(core::marker::PhantomData<E>);

impl<'a, O: WebgpuRegistry<'a>, E: Expansion> Pattern<'a, O> for Expand<E> {
    const NAME: &'static str = E::NAME;

    fn matches(op: &O) -> bool {
        match E::KIND {
            Kind::SMulExtended => Contains::<spirv::SMulExtendedOp<'a>>::as_op(op).is_some(),
            Kind::UMulExtended => Contains::<spirv::UMulExtendedOp<'a>>::as_op(op).is_some(),
            Kind::IAddCarry => Contains::<spirv::IAddCarryOp<'a>>::as_op(op).is_some(),
            Kind::ISubBorrow => Contains::<spirv::ISubBorrowOp<'a>>::as_op(op).is_some(),
            Kind::IsInf => Contains::<spirv::IsInfOp<'a>>::as_op(op).is_some(),
            Kind::IsNan => Contains::<spirv::IsNanOp<'a>>::as_op(op).is_some(),
        }
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        if let Kind::IsInf | Kind::IsNan = E::KIND {
            let ssa = rw.ssa();
            let ty = ssa.value_type(ssa.result(op, 0)).clone();
            rw.replace_with(op, spirv::ConstantOp { value: scalar_or_splat(&ty, 0) }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant: ty }, Vec::new(), None));
            return true;
        }
        let Some((l, r, ty)) = i32_operands(rw.ssa(), op) else { return false };
        rw.set_before(op);
        let w = &mut W { rw, ty };
        match E::KIND {
            Kind::SMulExtended => w.extended_mul(op, l, r, true),
            Kind::UMulExtended => w.extended_mul(op, l, r, false),
            Kind::IAddCarry => w.carry_borrow(op, l, r, false),
            _ => w.carry_borrow(op, l, r, true),
        }
        true
    }
}

/// `spirv-webgpu-prepare`, on a `spirv.module`
pub struct SpirvWebgpuPrepare;

impl<'a, O: Rewrites<'a> + WebgpuRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for SpirvWebgpuPrepare {
    const NAME: &'static str = "spirv-webgpu-prepare";
    const ANCHOR: Option<&'static str> = Some("spirv.module");

    fn run(ssa: &mut SSA<'a, O>, module: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (Expand<ExpandSMulExtendedPattern>, (Expand<ExpandUMulExtendedPattern>, (Expand<ExpandAddCarryPattern>, (Expand<ExpandSubBorrowPattern>, (Expand<ExpandIsInfPattern>, (Expand<ExpandIsNanPattern>, ()))))))> = Selection::all();
        let _ = apply_greedily::<O, _, Folding>(ssa, module, &patterns, &GreedyConfig::default());
        Ok(())
    }
}
