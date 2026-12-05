//! acc's attributes and their checks: `#acc.par_dims<[..]>` of `gpu.processor` names
use alloc::string::{String, ToString};

use crate::{Invalid, VerifyCx};
use crate::Attribute;

keywords! {
    enum Processor {
        BlockX = "block_x",
        BlockY = "block_y",
        BlockZ = "block_z",
        ThreadX = "thread_x",
        ThreadY = "thread_y",
        ThreadZ = "thread_z",
        Sequential = "sequential",
    }
}

impl crate::VerifyDialect for super::AccDialect<'_> {
    fn verify_attr<'a, O: crate::Registry<'a>>(_v: &crate::VerifyCx<'_, 'a, O>, a: &Attribute<'_>) -> Result<(), Invalid> {
        let Attribute::Extended { ext, .. } = a else { return Ok(()) };
        let Some(dims) = ext.body.as_deref().and_then(|b| b.trim().strip_prefix('<')?.trim_start().strip_prefix("par_dims")?.trim().strip_prefix('[')?.strip_suffix(">")?.trim_end().strip_suffix(']')) else {
            return Ok(());
        };
        match dims.split(',').map(|d| d.trim().trim_matches('"')).find(|d| Processor::try_from(*d).is_err()) {
            Some(_) => Err(Invalid::DialectAttr { attr: a.to_string(), why: "expected one of ::mlir::gpu::Processor enum names".into() }),
            None => Ok(()),
        }
    }
}
