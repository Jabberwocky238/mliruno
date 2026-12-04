//! `DataLayoutOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/DataLayoutInterfaces.td` defines it.

/// Interface for operations that can have a data layout specification attached.
///
/// The `DataLayout` object, which can be used for data layout queries, can be
/// constructed for such operations. The absence of a data layout specification
/// must be handled without failing.
///
/// Concrete operations must implement the hook returning the data layout
/// specification. They may optionally override the methods used in data layout
/// queries, default implementations of which provide predefined answers for
/// built-in types and dispatch to the type interface for all other types. These
/// methods must be idempotent, that is return the same result on repeated
/// queries with the same parameters. They are declared static and therefore
/// have no access to the operation or its attributes. Instead, they receive a
/// list of data layout entries relevant to the request. The entries are known
/// to have passed the spec and entry verifier.
///
pub trait DataLayoutOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the data layout specification for this op, or null if it does not exist.
    fn get_data_layout_spec(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Returns the target system desc specification for this op, or null if it does not exist.
    fn get_target_system_spec(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Returns the size of the given type computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_type_size(&self, cx: &C::Ir<'a>, op: OpId, type_: Type<'a>, data_layout: &C::DataLayout, params: &[Attribute<'a>]) -> TypeSize;

    /// Returns the size of the given type in bits computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_type_size_in_bits(&self, cx: &C::Ir<'a>, op: OpId, type_: Type<'a>, data_layout: &C::DataLayout, params: &[Attribute<'a>]) -> TypeSize;

    /// Returns the alignment required by the ABI for the given type computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_type_abi_alignment(&self, cx: &C::Ir<'a>, op: OpId, type_: Type<'a>, data_layout: &C::DataLayout, params: &[Attribute<'a>]) -> u64;

    /// Returns the alignment preferred by the given type computed using the relevant entries. The data layoutobject can be used for recursive queries.
    fn get_type_preferred_alignment(&self, cx: &C::Ir<'a>, op: OpId, type_: Type<'a>, data_layout: &C::DataLayout, params: &[Attribute<'a>]) -> u64;

    /// Returns the bitwidth that should be used when performing index computations for the type computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_index_bitwidth(&self, cx: &C::Ir<'a>, op: OpId, type_: Type<'a>, data_layout: &C::DataLayout, params: &[Attribute<'a>]) -> Option<u64>;

    /// Returns the endianness used by the ABI computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_endianness(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the memory space used by the ABI computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_default_memory_space(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the memory space used by the ABI computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_alloca_memory_space(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the mangling mode computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_mangling_mode(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the memory space used by the ABI computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_program_memory_space(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the memory space used by the ABI computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_global_memory_space(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the natural stack alignment in bits computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_stack_alignment(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> u64;

    /// Returns the function pointer alignment in bits computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_function_pointer_alignment(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the legal int widths, each width in bits computed using the relevant entries. The data layout object can be used for recursive queries.
    fn get_legal_int_widths(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Attribute<'a>;

    /// Returns the value of the property, if the property is defined. Otherwise, it returns std::nullopt.
    fn get_device_property_value(&self, cx: &C::Ir<'a>, op: OpId, entry: Attribute<'a>) -> Option<Attribute<'a>>;
}

impl<C: Context> Interface for dyn DataLayoutOpInterface<'static, C> {
    type Dyn<'a> = dyn DataLayoutOpInterface<'a, C> + 'a;
}
