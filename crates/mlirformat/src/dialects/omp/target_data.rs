#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.target_data`: target data construct
///
/// Map variables to a device data environment for the extent of the region.
///
/// The omp target data directive maps variables to a device data
/// environment, and defines the lexical scope of the data environment
/// that is created. The omp target data directive can reduce data copies
/// to and from the offloading device when multiple target regions are using
/// the same data.
///
/// The optional `if_expr` parameter specifies a boolean result of a conditional
/// check. If this value is 1 or is not provided then the target region runs on
/// a device, if it is 0 then the target region is executed on the host device.
///
/// The optional `device` parameter specifies the device number for the target
/// region.
///
/// The optional `map_vars` maps data from the current task's data environment
/// to the device data environment.
///
/// The optional `map_iterated` holds iterator-produced handles (from
/// `omp.iterator`) whose bodies create `omp.map.info` ops, specifying
/// map entries expanded at runtime via an iterator modifier.
///
/// The optional `use_device_addr_vars` specifies the address of the objects in
/// the device data environment.
///
/// The optional `use_device_ptr_vars` specifies the device pointers to the
/// corresponding list items in the device data environment.
///
/// Generic form only (directive `custom<UseDeviceAddrUseDevicePtrRegion>`).
#[mlir::op("omp.target_data", traits(AttrSizedOperandSegments))]
pub struct TargetDataOp<'a> {
    #[slot(device_ty)]
    pub device: Vec<ValueId>,
    #[slot(if_expr_ty)]
    pub if_expr: Vec<ValueId>,
    #[slot(map_vars_ty)]
    pub map_vars: Vec<ValueId>,
    #[slot(map_iterated_ty)]
    pub map_iterated: Vec<ValueId>,
    #[slot(use_device_addr_vars_ty)]
    pub use_device_addr_vars: Vec<ValueId>,
    #[slot(use_device_ptr_vars_ty)]
    pub use_device_ptr_vars: Vec<ValueId>,
    pub region: RegionId,
    pub device_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_expr_ty: Type<'a>,
    pub map_vars_ty: Vec<Type<'a>>,
    pub map_iterated_ty: Vec<Type<'a>>,
    pub use_device_addr_vars_ty: Vec<Type<'a>>,
    pub use_device_ptr_vars_ty: Vec<Type<'a>>,
}
