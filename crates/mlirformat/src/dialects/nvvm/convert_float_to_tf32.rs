use super::*;

use mlircontext::Attr;

/// Convert the given float input to TF32
#[mlir::op(
    "nvvm.convert.float.to.tf32",
    format = "$src attr-dict",
    traits(BoolAttr(relu), F32(src), I32(res), ConvertToTf32(rnd, relu))
)]
pub struct ConvertFloatToTF32Op {
    #[dtype(is = f32)]
    pub src: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<NONE>")]
    pub rnd: Option<Attr>,
    #[attr(dialect = "nvvm.sat_mode", default = "<NONE>")]
    pub sat: Option<Attr>,
    #[attr(default = "false")]
    pub relu: Option<Attr>,
    #[dtype(is = i32)]
    pub res: Ty,
}
