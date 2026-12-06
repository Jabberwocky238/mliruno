use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "gpu.func",
    traits(AffineScope, AutomaticAllocationScope, IsIsolatedFromAbove)
)]
pub struct Func {
    #[attr]
    pub function_type: Type<'static>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub workgroup_attrib_attrs: Option<Attribute<'static>>,
    pub private_attrib_attrs: Option<Attribute<'static>>,
    pub known_block_size: Option<Attribute<'static>>,
    pub known_grid_size: Option<Attribute<'static>>,
    pub known_cluster_size: Option<Attribute<'static>>,
    pub workgroup_attributions: Option<Attribute<'static>>,
    pub kernel: bool,
    pub body: RegionId,
}
