use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::Error;

use crate::{Body, OpId};

/// `transform-interpreter` (InterpreterPass.cpp): applies the transform IR's named sequence
/// `entry-point`, found in the op, to the op
#[crate::pass("transform-interpreter")]
pub struct TransformInterpreter {
    #[opt("entry-point", default = String::from("__transform_main"))]
    entry_point: String,
    #[opt("debug-payload-root-tag")]
    debug_payload_root_tag: String,
    #[opt("debug-transform-root-tag")]
    debug_transform_root_tag: String,
    #[opt("transform-library-paths")]
    library_paths: Vec<String>,
}

impl crate::Run for TransformInterpreter {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        if !self.debug_payload_root_tag.is_empty() || !self.debug_transform_root_tag.is_empty() || !self.library_paths.is_empty() {
            return Err(Error(String::from("transform-interpreter: root tags and libraries are not supported")));
        }
        body.interpret_transforms(op, &self.entry_point)
    }
}
