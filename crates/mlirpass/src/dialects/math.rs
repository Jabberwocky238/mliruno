use crate::{Dialect, DialectInliner, InlineAll};

pub struct MathDialect;

impl Dialect for MathDialect {
    fn namespace(&self) -> &str {
        "math"
    }

    fn materialize<'a>(&self, value: &mlirformat::Attribute<'a>, ty: &mlirformat::Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        if value.is_poison() { Some(alloc::boxed::Box::new(mlirformat::ub::PoisonOp { value: Some(value.clone()), result: ty.clone(), ..Default::default() })) } else { crate::ArithCanon::materialize(value, ty) }
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(&InlineAll { calls: false, regions: false })
    }
}
