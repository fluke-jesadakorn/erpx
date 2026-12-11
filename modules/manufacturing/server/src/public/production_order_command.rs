//! Public surface for the native Manufacturing production order command.
//!
//! Composition mounts the router, supplies the backend that resolves the
//! Account session and Company/branch scope, runs replay/commit and the
//! owner writes inside the caller Holding transaction, and executes the
//! owner SQL through [`PgProductionOrderRead`]. Consumers never import
//! adapter internals.
pub use crate::adapters::production_order_command_http::{
    ProductionOrderHttpBackend, ProductionOrderHttpFuture, ProductionOrderHttpRequest,
    ProductionOrderHttpResponse, ProductionOrderHttpTarget, production_order_command_router,
};
pub use crate::adapters::production_order_command_postgres::{
    ATTACHMENT_SETS_SQL, OPERATION_SQL, PgProductionOrderRead, REPORT_ACTOR_SQL, SCOPED_ORDER_SQL,
    SPECIFICATION_LINES_SQL,
};
pub use crate::application::production_order_command::{
    AttachmentBindingPlan, AttachmentSetRow, MaterialRequirement, OperationEventPlan,
    OrderCommandPlan, OutputReportPlan, PostingPlan, ProductionOrderFuture,
    ProductionOrderRepository, RoutingOperation, ScopedOrder, SpecificationLine,
    change_manufacturing_order,
};
pub use crate::domain::production_order_command::{
    MaterialLotAllocation, OperationInput, OrderAction, OrderCommand, OutputLotAllocation,
    ProductionOrderActor, ReportInput, parse_order_command, qty_to_milli, money_to_minor, utc_date,
};
