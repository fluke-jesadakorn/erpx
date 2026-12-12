//! Native Work Projection intake/review PostgreSQL ports contract.
pub use crate::adapters::work_intake_review_postgres::{
    ExpenseOptionsScope, PgWorkIntakeReviewPeople, SQL_EXPENSE_ACCOUNTS, SQL_EXPENSE_OPEN_PERIODS,
    SQL_EXPENSE_PAYEES, SQL_EXPENSE_PEOPLE_OPTIONS, SQL_ROUTE_PEOPLE,
    SQL_WORK_REVIEW_REQUESTER_LEGAL_NAME,
};
pub use crate::domain::work_intake_review::{
    ApprovalStepFact, ApprovalViewFact, AttachmentFact, ExpenseDetailFact, FlowFact, FlowStepFact,
    LeaveDetailFact, RequestDetailFact, RequestItemFact, RoutePersonFact, TaskDetailFact,
    WorkReviewFuture, WorkReviewPorts, REVIEW_KINDS,
};
