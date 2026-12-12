//! Ports for the native R3 people-access reads. No SQL and no HTTP here:
//! the assembled `AccessData` needs the IAM overview, organization nodes,
//! directory identities and hierarchy snapshots (cross-owner), supplied by
//! composition; the People-owned people rows are read in `postgres`.

use super::domain::{AccessActor, AccessData};
use erpx_platform_shared_server::public::BusinessError;
use serde_json::Value;
use std::{future::Future, pin::Pin};

pub type AccessFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// Builds the retained `peopleAccessData` visibility boundary for one
/// actor. Composition supplies the IAM overview / org nodes / identities /
/// hierarchies ports (the People-owned people rows come from
/// [`super::application::PeopleAccessPeopleRead`]).
pub trait PeopleAccessDataPort: Send + Sync {
    fn data<'a>(&'a self, actor: &'a AccessActor) -> AccessFuture<'a, AccessData>;
}

/// People-owned `people` rows (`rd_people_access_people`) used while
/// assembling the access data.
pub trait PeopleAccessPeopleRead: Send + Sync {
    fn people<'a>(&'a self, company_id: &'a str) -> AccessFuture<'a, Vec<Value>>;
}
