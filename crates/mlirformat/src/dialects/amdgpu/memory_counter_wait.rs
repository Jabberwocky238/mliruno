#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.memory_counter_wait`: Wait for specified hardware counters
///
/// Wait for the specified counters to be less-than or equal-to the provided
/// values before continuing.
///
/// Counters can lower to different instructions on different architectires,
/// including clamping to the some HW supported max value or combining multiple
/// counters into one.
#[mlir::op("amdgpu.memory_counter_wait", format = "oilist( `load` `(` $load `)` | `store` `(` $store `)` | `ds` `(` $ds `)` | `exp` `(` $exp `)` | `tensor` `(` $tensor `)` ) attr-dict")]
pub struct MemoryCounterWaitOp<'a> {
    #[attr(int = "i32")]
    pub load: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub store: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub ds: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub exp: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub tensor: Option<Attribute<'a>>,
}
