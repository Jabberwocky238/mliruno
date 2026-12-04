//! GLSL: a `spirv.module` written as GLSL 4.50 for Vulkan (`SpirvGlsl`, one way).

mod spirv;

pub use spirv::SpirvGlsl;

use alloc::string::String;

use mlirformat::{Error, Item, OpId};

use crate::{Body, Emit};

impl Emit for SpirvGlsl {
    type Output = String;

    fn emit<X: moremath::Executor + Sync>(&self, body: &Body<'_>, op: OpId, x: &X) -> Result<String, Error> {
        let m = body.operation(op, x);
        let Some(Item::Op(o)) = m.items.first() else { return Err(Error::from("glsl: no op to write")) };
        SpirvGlsl::text(&m.ir, o)
    }
}
