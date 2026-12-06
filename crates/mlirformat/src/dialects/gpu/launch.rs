use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "gpu.launch",
    results(async_token),
    traits(AffineScope, AttrSizedOperandSegments, AutomaticAllocationScope, HasRecursiveMemoryEffects)
)]
pub struct LaunchOp {
    #[slot(async_dependencies_ty, name = "asyncDependencies")]
    pub async_dependencies: Vec<ValueId>,
    #[slot(index_ty, name = "gridSizeX")]
    pub grid_size_x: ValueId,
    #[slot(index_ty, name = "gridSizeY")]
    pub grid_size_y: ValueId,
    #[slot(index_ty, name = "gridSizeZ")]
    pub grid_size_z: ValueId,
    #[slot(index_ty, name = "blockSizeX")]
    pub block_size_x: ValueId,
    #[slot(index_ty, name = "blockSizeY")]
    pub block_size_y: ValueId,
    #[slot(index_ty, name = "blockSizeZ")]
    pub block_size_z: ValueId,
    #[slot(index_ty, name = "clusterSizeX")]
    pub cluster_size_x: Vec<ValueId>,
    #[slot(index_ty, name = "clusterSizeY")]
    pub cluster_size_y: Vec<ValueId>,
    #[slot(index_ty, name = "clusterSizeZ")]
    pub cluster_size_z: Vec<ValueId>,
    #[slot(i32_ty, name = "dynamicSharedMemorySize")]
    pub dynamic_shared_memory_size: Vec<ValueId>,
    pub cooperative: bool,
    pub module: Option<Attribute<'static>>,
    pub function: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub workgroup_attributions: Option<Attribute<'static>>,
    pub body: RegionId,
    #[dtype(name = "asyncDependencies_ty")]
    pub async_dependencies_ty: Vec<Type<'static>>,
    #[dtype(name = "index_ty", is = index)]
    pub index_ty: Type<'static>,
    #[dtype(name = "i32_ty", is = i32)]
    pub i32_ty: Type<'static>,
    #[dtype(name = "asyncToken")]
    pub async_token: Vec<Type<'static>>,
}
