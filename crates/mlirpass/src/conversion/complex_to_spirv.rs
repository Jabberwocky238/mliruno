//! `convert-complex-to-spirv` (upstream `ComplexToSPIRV.cpp`): complex values as 2-element
//! vectors (the SPIR-V type converter's), complex's ops on their real and imaginary parts
//! extracted from them

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Const, Contains, Error, OpId, Type, ValueId, SSA};
use mlirformat::{builtin, complex, spirv};
use moremath::Executor;

use crate::dialects::{SpirvConfig, SpirvDefaults, SpirvTypes};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait ComplexSpirvRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::Embed<complex::ComplexDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>>
    + Contains<complex::ConstantOp<'a>> + Contains<complex::CreateOp<'a>> + Contains<complex::ReOp<'a>> + Contains<complex::ImOp<'a>> + Contains<complex::AddOp<'a>> + Contains<complex::SubOp<'a>> + Contains<complex::EqualOp<'a>> + Contains<complex::NotEqualOp<'a>> + Contains<complex::MulOp<'a>> + Contains<complex::DivOp<'a>> + Contains<complex::NegOp<'a>> + Contains<complex::ConjOp<'a>> + Contains<complex::AbsOp<'a>>
    + Contains<spirv::ConstantOp<'a>> + Contains<spirv::CompositeConstructOp<'a>> + Contains<spirv::CompositeExtractOp<'a>> + Contains<spirv::FAddOp<'a>> + Contains<spirv::FSubOp<'a>> + Contains<spirv::FMulOp<'a>> + Contains<spirv::FDivOp<'a>> + Contains<spirv::FNegateOp<'a>> + Contains<spirv::FOrdEqualOp<'a>> + Contains<spirv::FUnordNotEqualOp<'a>> + Contains<spirv::LogicalAndOp<'a>> + Contains<spirv::LogicalOrOp<'a>> + Contains<spirv::GLSqrtOp<'a>> + Contains<spirv::CLSqrtOp<'a>>
{
}

impl<'a, O> ComplexSpirvRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::Embed<complex::ComplexDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>>
        + Contains<complex::ConstantOp<'a>> + Contains<complex::CreateOp<'a>> + Contains<complex::ReOp<'a>> + Contains<complex::ImOp<'a>> + Contains<complex::AddOp<'a>> + Contains<complex::SubOp<'a>> + Contains<complex::EqualOp<'a>> + Contains<complex::NotEqualOp<'a>> + Contains<complex::MulOp<'a>> + Contains<complex::DivOp<'a>> + Contains<complex::NegOp<'a>> + Contains<complex::ConjOp<'a>> + Contains<complex::AbsOp<'a>>
        + Contains<spirv::ConstantOp<'a>> + Contains<spirv::CompositeConstructOp<'a>> + Contains<spirv::CompositeExtractOp<'a>> + Contains<spirv::FAddOp<'a>> + Contains<spirv::FSubOp<'a>> + Contains<spirv::FMulOp<'a>> + Contains<spirv::FDivOp<'a>> + Contains<spirv::FNegateOp<'a>> + Contains<spirv::FOrdEqualOp<'a>> + Contains<spirv::FUnordNotEqualOp<'a>> + Contains<spirv::LogicalAndOp<'a>> + Contains<spirv::LogicalOrOp<'a>> + Contains<spirv::GLSqrtOp<'a>> + Contains<spirv::CLSqrtOp<'a>>
{
}

/// A float op of two operands
#[derive(Clone, Copy)]
enum F {
    Add,
    Sub,
    Mul,
    Div,
}

/// A boolean op of two operands
#[derive(Clone, Copy)]
enum B {
    OrdEq,
    UnordNe,
    And,
    Or,
}

/// What builds at the rewriter's insertion point
struct S<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: ComplexSpirvRegistry<'a>> S<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    /// Part `i` (0: real, 1: imaginary) of a 2-element vector
    fn part(&mut self, composite: ValueId, i: i64) -> ValueId {
        let composite_ty = self.ty(composite);
        let component = composite_ty.element_type().clone();
        let indices = Attribute::Array(vec![Attribute::integer(i128::from(i), Type::int(32))]);
        self.rw.put(spirv::CompositeExtractOp { indices }, spirv::CompositeExtractOp::state(spirv::CompositeExtractOpParts { composite, composite_ty, component }, Vec::new(), None))
    }

    fn parts(&mut self, v: ValueId) -> (ValueId, ValueId) {
        (self.part(v, 0), self.part(v, 1))
    }

    fn construct(&mut self, constituents: Vec<ValueId>, result: Type<'a>) -> ValueId {
        let constituents_ty = constituents.iter().map(|v| self.ty(*v)).collect();
        self.rw.put(spirv::CompositeConstructOp::default(), spirv::CompositeConstructOp::state(spirv::CompositeConstructOpParts { constituents, constituents_ty, result }, Vec::new(), None))
    }

    fn f(&mut self, to: F, operand1: ValueId, operand2: ValueId) -> ValueId {
        let result = self.ty(operand1);
        let rw = &mut *self.rw;
        match to {
            F::Add => rw.put(spirv::FAddOp::default(), spirv::FAddOp::state(spirv::FAddOpParts { operand1, operand2, result }, Vec::new(), None)),
            F::Sub => rw.put(spirv::FSubOp::default(), spirv::FSubOp::state(spirv::FSubOpParts { operand1, operand2, result }, Vec::new(), None)),
            F::Mul => rw.put(spirv::FMulOp::default(), spirv::FMulOp::state(spirv::FMulOpParts { operand1, operand2, result }, Vec::new(), None)),
            F::Div => rw.put(spirv::FDivOp::default(), spirv::FDivOp::state(spirv::FDivOpParts { operand1, operand2, result }, Vec::new(), None)),
        }
    }

    fn b(&mut self, to: B, operand1: ValueId, operand2: ValueId) -> ValueId {
        let operand1_ty = self.ty(operand1);
        let result = operand1_ty.i1_like();
        let rw = &mut *self.rw;
        match to {
            B::OrdEq => rw.put(spirv::FOrdEqualOp::default(), spirv::FOrdEqualOp::state(spirv::FOrdEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            B::UnordNe => rw.put(spirv::FUnordNotEqualOp::default(), spirv::FUnordNotEqualOp::state(spirv::FUnordNotEqualOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            B::And => rw.put(spirv::LogicalAndOp::default(), spirv::LogicalAndOp::state(spirv::LogicalAndOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
            B::Or => rw.put(spirv::LogicalOrOp::default(), spirv::LogicalOrOp::state(spirv::LogicalOrOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None)),
        }
    }

    fn neg(&mut self, operand: ValueId) -> ValueId {
        let result = self.ty(operand);
        self.rw.put(spirv::FNegateOp::default(), spirv::FNegateOp::state(spirv::FNegateOpParts { operand, result }, Vec::new(), None))
    }
}

/// `complex.constant` as `spirv.Constant dense<[re, im]>`
fn constant<'a, O: ComplexSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let ssa = rw.ssa();
    let Some(value) = ssa.get::<complex::ConstantOp<'a>>(op).map(|c| c.value.clone()) else { return false };
    let Some(dst) = tc.convert(ssa.value_type(ssa.result(op, 0))) else { return false };
    let Type::Shaped(_) = &dst else { return false };
    let Attribute::Array(xs) = &value else { return false };
    let Some(values) = xs.iter().map(|x| Const::try_from(x).ok().and_then(|c| c.splat_value())).collect::<Option<Vec<_>>>() else { return false };
    let dense: Attribute<'a> = Const { ty: dst.clone(), values, elements: true }.into();
    let v = rw.put(spirv::ConstantOp { value: dense }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant: dst }, Vec::new(), None));
    rw.replace_converted(op, &[v]);
    true
}

/// Lowers complex op `op` on the type converter `tc`
fn lower<'a, O: ComplexSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    rw.set_before(op);
    if rw.ssa().is::<complex::ConstantOp<'a>>(op) {
        return constant(rw, tc, op);
    }
    let ssa = rw.ssa();
    let operands: Vec<ValueId> = ssa.operands(op).to_vec();
    let Some(dst) = tc.convert(ssa.value_type(ssa.result(op, 0))) else { return false };
    let gl = tc.env.allows_cap("Shader");
    let kernel = tc.env.allows_cap("Kernel");
    let which = |ssa: &SSA<'a, O>| {
        [ssa.is::<complex::CreateOp<'a>>(op), ssa.is::<complex::ReOp<'a>>(op), ssa.is::<complex::ImOp<'a>>(op), ssa.is::<complex::AddOp<'a>>(op), ssa.is::<complex::SubOp<'a>>(op), ssa.is::<complex::EqualOp<'a>>(op), ssa.is::<complex::NotEqualOp<'a>>(op), ssa.is::<complex::MulOp<'a>>(op), ssa.is::<complex::DivOp<'a>>(op), ssa.is::<complex::NegOp<'a>>(op), ssa.is::<complex::ConjOp<'a>>(op), ssa.is::<complex::AbsOp<'a>>(op)]
    };
    let [create, re, im, add, sub, eq, ne, mul, div, neg, conj, abs] = which(ssa);
    let mut ops = Vec::new();
    for v in &operands {
        let Some(to) = tc.convert(rw.ssa().value_type(*v)) else { return false };
        ops.push(rw.materialize(*v, to));
    }
    let mut s = S { rw };
    let v = if create {
        s.construct(ops.clone(), dst)
    } else if re || im {
        s.part(ops[0], i64::from(im))
    } else if add || sub {
        let to = if add { F::Add } else { F::Sub };
        let ((a, b), (c, d)) = (s.parts(ops[0]), s.parts(ops[1]));
        let (r, i) = (s.f(to, a, c), s.f(to, b, d));
        s.construct(vec![r, i], dst)
    } else if eq || ne {
        let (cmp, combine) = if eq { (B::OrdEq, B::And) } else { (B::UnordNe, B::Or) };
        let ((a, b), (c, d)) = (s.parts(ops[0]), s.parts(ops[1]));
        let (r, i) = (s.b(cmp, a, c), s.b(cmp, b, d));
        s.b(combine, r, i)
    } else if mul {
        let ((a, b), (c, d)) = (s.parts(ops[0]), s.parts(ops[1]));
        let (ac, bd, ad, bc) = (s.f(F::Mul, a, c), s.f(F::Mul, b, d), s.f(F::Mul, a, d), s.f(F::Mul, b, c));
        let (r, i) = (s.f(F::Sub, ac, bd), s.f(F::Add, ad, bc));
        s.construct(vec![r, i], dst)
    } else if div {
        let ((a, b), (c, d)) = (s.parts(ops[0]), s.parts(ops[1]));
        let (ac, bd, bc, ad) = (s.f(F::Mul, a, c), s.f(F::Mul, b, d), s.f(F::Mul, b, c), s.f(F::Mul, a, d));
        let (cc, dd) = (s.f(F::Mul, c, c), s.f(F::Mul, d, d));
        let denom = s.f(F::Add, cc, dd);
        let (nr, ni) = (s.f(F::Add, ac, bd), s.f(F::Sub, bc, ad));
        let (r, i) = (s.f(F::Div, nr, denom), s.f(F::Div, ni, denom));
        s.construct(vec![r, i], dst)
    } else if neg || conj {
        let (a, b) = s.parts(ops[0]);
        let r = if neg { s.neg(a) } else { a };
        let i = s.neg(b);
        s.construct(vec![r, i], dst)
    } else if abs {
        let (a, b) = s.parts(ops[0]);
        let (aa, bb) = (s.f(F::Mul, a, a), s.f(F::Mul, b, b));
        let sum = s.f(F::Add, aa, bb);
        let result = s.ty(sum);
        if gl {
            s.rw.put(spirv::GLSqrtOp::default(), spirv::GLSqrtOp::state(spirv::GLSqrtOpParts { operand: sum, result }, Vec::new(), None))
        } else if kernel {
            s.rw.put(spirv::CLSqrtOp::default(), spirv::CLSqrtOp::state(spirv::CLSqrtOpParts { operand: sum, result }, Vec::new(), None))
        } else {
            return false;
        }
    } else {
        return false;
    };
    s.rw.replace_converted(op, &[v]);
    true
}

/// The lowering of complex's ops, on options `C`
pub struct ComplexToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: ComplexSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for ComplexToSpirv<C> {
    const NAME: &'static str = "ComplexToSpirv";

    fn matches(op: &O) -> bool {
        mlirformat::Embed::<complex::ComplexDialect<'a>>::as_dialect(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        lower(rw, &tc, op)
    }
}

/// The patterns, on options `C`
pub(crate) type PatternsOf<C> = (ComplexToSpirv<C>, ());

/// `convert-complex-to-spirv`, on any op (upstream marks no op illegal)
pub struct ConvertComplexToSpirv;

impl<'a, O: ComplexSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertComplexToSpirv {
    const NAME: &'static str = "convert-complex-to-spirv";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, PatternsOf<SpirvDefaults<false>>> = Selection::all();
        apply_type_conversion::<O, _, (), ()>(ssa, op, &patterns)
    }
}
