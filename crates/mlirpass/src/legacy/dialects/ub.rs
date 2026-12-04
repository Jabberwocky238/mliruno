use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::{Attribute, Extended};

use crate::{Body, Dialect, DialectInliner, InlineAll, OpId};

pub struct UbDialect;

impl Dialect for UbDialect {
    fn namespace(&self) -> &str {
        "ub"
    }

    fn materialize<'a>(&self, value: &mlirformat::Attribute<'a>, ty: &mlirformat::Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        value.is_poison().then(|| alloc::boxed::Box::new(mlirformat::ub::PoisonOp { value: Some(value.clone()), result: ty.clone(), ..Default::default() }) as alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>)
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(&InlineAll { calls: false, regions: false })
    }

    fn constant_value<'a>(&self, b: &Body<'a>, op: OpId) -> Option<Attribute<'a>> {
        let poison = || Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: String::from("ub.poison").into(), body: None, params: Vec::new() }), ty: None };
        Some(b[op].get("value").unwrap_or_else(poison))
    }
}
