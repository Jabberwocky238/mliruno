//! GLSL: a `spirv.module` written as GLSL 4.50 for Vulkan (`SpirvGlsl`, one way).

mod spirv;

pub use spirv::SpirvGlsl;

use alloc::vec::Vec;

use mlirformat::{Error, Ir, Operation};

use crate::{Pool, Write};

impl Write for SpirvGlsl {
    fn name(&self) -> &'static str {
        "glsl"
    }

    fn write(&self, ir: &Ir<'_>, op: &Operation<'_>, _pool: &dyn Pool) -> Result<Vec<u8>, Error> {
        Ok(SpirvGlsl::text(ir, op)?.into_bytes())
    }
}
