//! `populateAsyncStructuralTypeConversionsAndLegality` (AsyncToLLVM.cpp): `async.execute`,
//! `async.await` and `async.yield` of the values the type converter converts

use alloc::boxed::Box;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::Extended;
use mlirformat::{r#async, Type};

use crate::patterns;
use crate::{ConversionRewriter, ConversionTarget, OpId, TypeConverter, ValueId};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct AsyncStructural;

#[patterns(converter)]
impl AsyncStructural {
    /// `ConvertExecuteOpTypes`
    #[convert(r#async::ExecuteOp)]
    fn execute<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], e: r#async::ExecuteOp<'a>) -> bool {
        Self::execute_impl(cr, op, operands, e).is_some()
    }

    /// `ConvertAwaitOpTypes`
    #[convert(r#async::AwaitOp)]
    fn await_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], a: r#async::AwaitOp<'a>) -> bool {
        let Some(&v) = operands.first().and_then(|o| o.first()) else { return false };
        let ty = cr.ty(v);
        let result = Self::unwrapped(&ty).into_iter().collect();
        cr.replace_by(op, r#async::AwaitOp { operand: v, operand_ty: ty, result, ..a });
        true
    }

    /// `ConvertYieldOpTypes`
    #[convert(r#async::YieldOp)]
    fn yield_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], y: r#async::YieldOp<'a>) -> bool {
        let Some(values) = ConversionRewriter::one_to_one(operands) else { return false };
        let tys = cr.rw.body.types(&values);
        cr.replace_by(op, r#async::YieldOp { operands: values, operands_ty: tys, ..y });
        true
    }
}

impl AsyncStructural {
    /// What a value of `!async.value<T>` is when it is there: `T`
    pub(crate) fn unwrapped<'a>(t: &Type<'a>) -> Option<Type<'a>> {
        match t {
            Type::Extended(e) if e.name == "async.value" => mlirformat::Parser::read(e.inner()?, |p| p.ty()).ok().map(|t| t.owned()),
            _ => None,
        }
    }

    fn execute_impl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], e: r#async::ExecuteOp<'a>) -> Option<()> {
        let tc = cr.type_converter()?;
        let current = cr.current?;
        let results: Vec<Type<'a>> = cr.rw.body.types(&cr.rw.body[op].results.clone()).iter().map(|t| tc.convert(t)).collect::<Option<_>>()?;
        let (token, body_results) = results.split_first()?;
        let values = ConversionRewriter::one_to_one(operands)?;
        let (dependencies, body_operands) = values.split_at(e.dependencies.len());
        let old = e.body_region;
        cr.convert_region_types(old, current, None)?;
        cr.rw.set_before(op);
        let region = cr.rw.new_region();
        let new = cr.rw.emit(r#async::ExecuteOp {
            dependencies: dependencies.to_vec(),
            body_operands_ty: cr.rw.body.types(body_operands),
            body_operands: body_operands.to_vec(),
            body_region: region,
            token: token.clone(),
            body_results: body_results.to_vec(),
            ..e
        });
        let into = cr.rw.body[new].regions()[0];
        cr.inline_region(old, into, None);
        let results = cr.rw.body[new].results.clone();
        cr.replace_values(op, &results);
        Some(())
    }

    /// The conversions of `!async.token` (itself) and of `!async.value<T>` (of `T` converted)
    pub fn types(tc: &mut TypeConverter<'_>) {
        tc.conversion_with(|convert, t| match t {
            Type::Extended(e) if e.name == "async.token" => Some(Some(vec![t.clone()])),
            Type::Extended(e) if e.name == "async.value" => {
                let inner = Self::unwrapped(t)?;
                Some(convert(&inner).map(|c| vec![Type::Extended(Box::new(Extended { name: "async.value".into(), body: Some(format!("<{c}>").into()), params: Vec::new() }))]))
            }
            _ => None,
        });
    }

    /// `async.execute`, `async.await` and `async.yield` legal when their operands and results
    /// are of legal types
    pub fn target<'c>(target: &mut ConversionTarget<'c>, tc: &'c TypeConverter<'c>) {
        for key in [mlirpass::op_key!(r#async::ExecuteOp), mlirpass::op_key!(r#async::AwaitOp), mlirpass::op_key!(r#async::YieldOp)] {
            target.dynamic_op(key, move |b, o| Some(tc.is_legal_op(b, o)));
        }
    }
}
