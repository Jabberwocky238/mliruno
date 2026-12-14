use super::*;

/// Trigger one or more Performance Monitor events.
#[mlir::op(
    "nvvm.pmevent",
    format = "attr-dict (`id` `=` $eventId^)? (`mask` `=` $maskedEventId^)?",
    traits(I16Attr(masked_event_id), I32Attr(event_id), PmEvent(masked_event_id, event_id))
)]
pub struct PMEventOp {
    #[name = "maskedEventId"]
    #[attr(int = "i16")]
    pub masked_event_id: Option<Attribute<'static>>,
    #[name = "eventId"]
    #[attr(int = "i32")]
    pub event_id: Option<Attribute<'static>>,
}
