//! Legal portal quick-access preferences. The verified Portal actor and
//! context key arrive from composition (`PortalAuthority`); this adapter only
//! delegates to the Work Projection quick-access owner inside one Control
//! transaction. Pins are selectors only.
use erpx_legal_server::public::native_r3_legal_portal::{
    PortalFuture, PortalPreferences, PortalSaveInput, QUICK_ACCESS_SURFACE,
    QuickAccessPreferenceWire,
};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, Clock, FailureKind};
use erpx_work_projection_server::public::quick_access_preferences::{
    SaveQuickAccessInput, read_quick_access, save_quick_access,
};
use std::sync::Arc;

fn business(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => BusinessError::new(
            FailureKind::Unavailable,
            "LEGAL_PORTAL_PREFERENCES_PERSISTENCE",
            "Your Legal portal shortcuts could not be saved.",
        ),
    }
}

fn wire(pinned_ids: Option<Vec<String>>, version: i64) -> QuickAccessPreferenceWire {
    QuickAccessPreferenceWire {
        pinned_ids,
        version,
    }
}

/// Control-pool `PortalPreferences` over the existing quick-access owner,
/// following the account-profile/account-preferences Control transaction
/// pattern (`pools[0]`, `PgUnitOfWork` over `DatabasePool`).
pub struct LegalPortalPreferences {
    control: DatabasePool,
    clock: Arc<dyn Clock + Send + Sync>,
}

impl LegalPortalPreferences {
    pub fn new(control: DatabasePool, clock: Arc<dyn Clock + Send + Sync>) -> Self {
        Self { control, clock }
    }
}

impl PortalPreferences for LegalPortalPreferences {
    fn read<'a>(
        &'a self,
        user_id: &'a str,
        context_key: &'a str,
    ) -> PortalFuture<'a, QuickAccessPreferenceWire> {
        let control = self.control.clone();
        let user_id = user_id.to_owned();
        let context_key = context_key.to_owned();
        Box::pin(async move {
            PgUnitOfWork::new(control)
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |c| {
                    let user_id = user_id.clone();
                    let context_key = context_key.clone();
                    Box::pin(async move {
                        let saved = read_quick_access(
                            c,
                            &user_id,
                            QUICK_ACCESS_SURFACE,
                            &context_key,
                        )
                        .await
                        .map_err(business)?;
                        Ok(wire(saved.pinned_ids, saved.version))
                    })
                })
                .await
                .map_err(business)
        })
    }

    fn save<'a>(
        &'a self,
        input: &'a PortalSaveInput,
    ) -> PortalFuture<'a, QuickAccessPreferenceWire> {
        let control = self.control.clone();
        let clock = self.clock.clone();
        let input = input.clone();
        Box::pin(async move {
            PgUnitOfWork::new(control)
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |c| {
                    let clock = clock.clone();
                    let input = input.clone();
                    Box::pin(async move {
                        let saved = save_quick_access(
                            c,
                            &SaveQuickAccessInput {
                                user_id: input.user_id,
                                surface: input.surface,
                                context_key: input.context_key,
                                pinned_ids: input.pinned_ids,
                                expected_version: input.expected_version,
                                available_ids: input.available_ids,
                                request_key: input.request_key,
                            },
                            clock.now().get(),
                        )
                        .await
                        .map_err(business)?;
                        Ok(wire(saved.pinned_ids, saved.version))
                    })
                })
                .await
                .map_err(business)
        })
    }
}
