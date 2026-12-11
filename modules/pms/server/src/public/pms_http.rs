//! Native PMS room-board and front-desk HTTP ingress and owner-local router.
pub use crate::adapters::pms_http::{
    PmsHttpBackend, PmsHttpBookingDrainRequest, PmsHttpBookingPaymentStatusRequest,
    PmsHttpBookingReconcileRequest,
    PmsHttpCreateReservationRequest,
    PmsHttpFrontDeskRequest, PmsHttpFuture, PmsHttpPublicCancelRequest,
    PmsHttpPublicChangeConfirmRequest, PmsHttpPublicChangeQuoteRequest, PmsHttpPublicOffersRequest,
    PmsHttpPublicQuoteRequest,
    PmsHttpReadRequest, PmsHttpRefundContextRequest, PmsHttpRefundRequest, PmsHttpResponse,
    PmsHttpTarget, REFUND_ACTIONS, parse_booking_payment_status_attempt,
    parse_create_reservation_command, parse_public_offers_command, parse_public_quote_command,
    parse_refund_command, pms_http_router,
};
pub use crate::domain::refund::PmsRefundContextSelection;
