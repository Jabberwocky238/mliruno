use super::*;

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
    pub rnd: Option<Attribute<'static>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<NONE>")]
    pub sat: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    #[dtype(is = i32)]
    pub res: Type<'static>,
}
