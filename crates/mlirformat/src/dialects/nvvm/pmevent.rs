use super::*;

/// Trigger one or more Performance Monitor events.
#[mlir::op(
    "nvvm.pmevent",
    format = "attr-dict (`id` `=` $eventId^)? (`mask` `=` $maskedEventId^)?"
)]
pub struct PMEventOp {
    #[name = "maskedEventId"]
    #[attr(int = "i16")]
    pub masked_event_id: Option<Attribute<'static>>,
    #[name = "eventId"]
    #[attr(int = "i32")]
    pub event_id: Option<Attribute<'static>>,
}
