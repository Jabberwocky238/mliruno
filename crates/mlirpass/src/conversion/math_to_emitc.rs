//! `convert-math-to-emitc` (upstream `ConvertMathToEmitC`): f32 / f64 math ops as
//! `emitc.call_opaque`s of libm (`floorf`, `floor`) or, for C++11, `std::` functions
//!
//! Option `language-target` (`c99`, `cpp11`) is the patterns' const parameter, picked by `match`.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, FloatKind, OpId, Type, SSA};
use mlirformat::{emitc, math};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait MathEmitcRegistry<'a>:
    mlirformat::Registry<'a> + Contains<emitc::CallOpaqueOp<'a>> + Contains<math::FloorOp<'a>> + Contains<math::RoundOp<'a>> + Contains<math::RoundEvenOp<'a>> + Contains<math::ExpOp<'a>> + Contains<math::CosOp<'a>> + Contains<math::SinOp<'a>> + Contains<math::AcosOp<'a>> + Contains<math::AsinOp<'a>> + Contains<math::Atan2Op<'a>> + Contains<math::CeilOp<'a>> + Contains<math::AbsF<'a>> + Contains<math::PowFOp<'a>> + Contains<math::SqrtOp<'a>>
{
}

impl<'a, O> MathEmitcRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Contains<emitc::CallOpaqueOp<'a>> + Contains<math::FloorOp<'a>> + Contains<math::RoundOp<'a>> + Contains<math::RoundEvenOp<'a>> + Contains<math::ExpOp<'a>> + Contains<math::CosOp<'a>> + Contains<math::SinOp<'a>> + Contains<math::AcosOp<'a>> + Contains<math::AsinOp<'a>> + Contains<math::Atan2Op<'a>> + Contains<math::CeilOp<'a>> + Contains<math::AbsF<'a>> + Contains<math::PowFOp<'a>> + Contains<math::SqrtOp<'a>>
{
}

/// A math op and the C function it calls
#[derive(Clone, Copy)]
enum Callee {
    Floor,
    Round,
    RoundEven,
    Exp,
    Cos,
    Sin,
    Acos,
    Asin,
    Atan2,
    Ceil,
    Fabs,
    Pow,
    Sqrt,
}

impl Callee {
    fn callee(self) -> &'static str {
        match self {
            Callee::Floor => "floor",
            Callee::Round => "round",
            Callee::RoundEven => "roundeven",
            Callee::Exp => "exp",
            Callee::Cos => "cos",
            Callee::Sin => "sin",
            Callee::Acos => "acos",
            Callee::Asin => "asin",
            Callee::Atan2 => "atan2",
            Callee::Ceil => "ceil",
            Callee::Fabs => "fabs",
            Callee::Pow => "pow",
            Callee::Sqrt => "sqrt",
        }
    }

    fn is_for<'a, O: MathEmitcRegistry<'a>>(self, op: &O) -> bool {
        match self {
            Callee::Floor => Contains::<math::FloorOp<'a>>::as_op(op).is_some(),
            Callee::Round => Contains::<math::RoundOp<'a>>::as_op(op).is_some(),
            Callee::RoundEven => Contains::<math::RoundEvenOp<'a>>::as_op(op).is_some(),
            Callee::Exp => Contains::<math::ExpOp<'a>>::as_op(op).is_some(),
            Callee::Cos => Contains::<math::CosOp<'a>>::as_op(op).is_some(),
            Callee::Sin => Contains::<math::SinOp<'a>>::as_op(op).is_some(),
            Callee::Acos => Contains::<math::AcosOp<'a>>::as_op(op).is_some(),
            Callee::Asin => Contains::<math::AsinOp<'a>>::as_op(op).is_some(),
            Callee::Atan2 => Contains::<math::Atan2Op<'a>>::as_op(op).is_some(),
            Callee::Ceil => Contains::<math::CeilOp<'a>>::as_op(op).is_some(),
            Callee::Fabs => Contains::<math::AbsF<'a>>::as_op(op).is_some(),
            Callee::Pow => Contains::<math::PowFOp<'a>>::as_op(op).is_some(),
            Callee::Sqrt => Contains::<math::SqrtOp<'a>>::as_op(op).is_some(),
        }
    }
}

/// A lowering, as a type
trait Lowering {
    const FN: Callee;
    const NAME: &'static str;
}

macro_rules! lowering {
    ($($t:ident, $f:ident;)*) => {$(
        #[doc = concat!("`", stringify!($t), "`")]
        pub struct $t;

        impl Lowering for $t {
            const FN: Callee = Callee::$f;
            const NAME: &'static str = stringify!($t);
        }
    )*};
}

lowering! {
    Floor, Floor;
    Round, Round;
    RoundEven, RoundEven;
    Exp, Exp;
    Cos, Cos;
    Sin, Sin;
    Acos, Acos;
    Asin, Asin;
    Atan2, Atan2;
    Ceil, Ceil;
    Fabs, Fabs;
    Pow, Pow;
    Sqrt, Sqrt;
}

/// The pattern of lowering `K` (`CPP11`: `std::` calls)
pub struct ToCallOpaque<K, const CPP11: bool>(core::marker::PhantomData<K>);

impl<'a, O: MathEmitcRegistry<'a>, K: Lowering, const CPP11: bool> Pattern<'a, O> for ToCallOpaque<K, CPP11> {
    const NAME: &'static str = K::NAME;

    fn matches(op: &O) -> bool {
        K::FN.is_for(op)
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let ssa = rw.ssa();
        let f32_or_f64 = |v: &mlircontext::ValueId| matches!(ssa.value_type(*v), Type::Float(FloatKind::F32 | FloatKind::F64));
        if !ssa.operands(op).iter().chain(ssa.results(op)).all(f32_or_f64) {
            return false;
        }
        let base = K::FN.callee();
        let callee: String = match (CPP11, ssa.value_type(ssa.operand(op, 0))) {
            (true, _) => format!("std::{base}"),
            (false, Type::Float(FloatKind::F32)) => format!("{base}f"),
            _ => String::from(base),
        };
        let arg_operands = ssa.operands(op).to_vec();
        let arg_operands_ty = arg_operands.iter().map(|v| ssa.value_type(*v).clone()).collect();
        let result = ssa.results(op).iter().map(|v| ssa.value_type(*v).clone()).collect();
        let call = emitc::CallOpaqueOp { callee: Attribute::str(&callee), ..Default::default() };
        rw.replace_with(op, call, emitc::CallOpaqueOp::state(emitc::CallOpaqueOpParts { arg_operands, arg_operands_ty, result }, Vec::new(), None));
        true
    }
}

type Patterns<const C: bool> = (ToCallOpaque<Floor, C>, (ToCallOpaque<Round, C>, (ToCallOpaque<RoundEven, C>, (ToCallOpaque<Exp, C>, (ToCallOpaque<Cos, C>, (ToCallOpaque<Sin, C>, (ToCallOpaque<Acos, C>, (ToCallOpaque<Asin, C>, (ToCallOpaque<Atan2, C>, (ToCallOpaque<Ceil, C>, (ToCallOpaque<Fabs, C>, (ToCallOpaque<Pow, C>, (ToCallOpaque<Sqrt, C>, ())))))))))))));

type Illegal<'a> = (IsOp<math::FloorOp<'a>>, (IsOp<math::RoundOp<'a>>, (IsOp<math::RoundEvenOp<'a>>, (IsOp<math::ExpOp<'a>>, (IsOp<math::CosOp<'a>>, (IsOp<math::SinOp<'a>>, (IsOp<math::AcosOp<'a>>, (IsOp<math::AsinOp<'a>>, (IsOp<math::Atan2Op<'a>>, (IsOp<math::CeilOp<'a>>, (IsOp<math::AbsF<'a>>, (IsOp<math::PowFOp<'a>>, (IsOp<math::SqrtOp<'a>>, ())))))))))))));

/// `convert-math-to-emitc`, on any op: option `language-target`
pub struct ConvertMathToEmitc;

impl<'a, O: MathEmitcRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertMathToEmitc {
    const NAME: &'static str = "convert-math-to-emitc";
    const OPTIONS: &'static [&'static str] = &["language-target"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        match options.get("language-target").unwrap_or("c99") {
            "c99" => apply_partial_conversion::<O, _, (), Illegal<'a>>(ssa, op, &Selection::<'a, O, Patterns<false>>::all()),
            "cpp11" => apply_partial_conversion::<O, _, (), Illegal<'a>>(ssa, op, &Selection::<'a, O, Patterns<true>>::all()),
            t => Err(Error(format!("option `language-target`: bad value `{t}`"))),
        }
    }
}
