use super::*;

use mlircontext::Attr;

/// Wait for specified hardware counters
#[mlir::op(
    "amdgpu.memory_counter_wait",
    format = "oilist( `load` `(` $load `)` | `store` `(` $store `)` | `ds` `(` $ds `)` | `exp` `(` $exp `)` | `tensor` `(` $tensor `)` ) attr-dict",
    traits(I32Attr(load, store, ds, exp, tensor))
)]
pub struct MemoryCounterWaitOp {
    #[attr(int = "i32")]
    pub load: Option<Attr>,
    #[attr(int = "i32")]
    pub store: Option<Attr>,
    #[attr(int = "i32")]
    pub ds: Option<Attr>,
    #[attr(int = "i32")]
    pub exp: Option<Attr>,
    #[attr(int = "i32")]
    pub tensor: Option<Attr>,
}
