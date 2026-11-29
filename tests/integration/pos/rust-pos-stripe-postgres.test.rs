//! Native Stripe intentions and lease CAS on the actual migrated Holding
//! schema. Outbound provider calls are absent from these owner transactions.
use erpx_platform_runtime_server::public::postgres::{
    DatabaseConfig, DatabasePool, MigrationTrack, PgTransactionError, PgUnitOfWork, PoolLimits,
    TransactionOptions, connect_pool, load_migrations, migrate_database,
};
use erpx_platform_shared_server::public::BusinessError;
use erpx_pos_server::public::stripe::*;
use sqlx::{AssertSqlSafe, Connection, PgConnection, Row, postgres::PgConnectOptions};
use std::{
    str::FromStr,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};
const NOW: i64 = 1_800_000_000_000;
async fn migrate(pool: &DatabasePool) {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migrations/postgres");
    let files = load_migrations(root, MigrationTrack::HoldingWrite)
        .await
        .unwrap();
    migrate_database(pool, MigrationTrack::HoldingWrite, &files)
        .await
        .unwrap();
}
fn payload(company: &str) -> StripeWorkPayload {
    StripeWorkPayload {
        version: 1,
        actor: StripeJobActor {
            binding_json:serde_json::json!({"userId":"actual-fixture-cashier","assignmentId":"fixture-assignment","holdingId":"h004","companyId":company,"branchId":"ezze-main"}).to_string(),
            user_id: "actual-fixture-cashier".into(),
            assignment_id: "fixture-assignment".into(),
            holding_id: "h004".into(),
            company_id: company.into(),
            branch_id: Some("ezze-main".into()),
        },
        work: StripeWork::Checkout {
            payment: StripePaymentSnapshot {
                payment_id: "payment-1".into(),
                sale_id: "sale-1".into(),
                company_id: company.into(),
                holding_id: "h004".into(),
                holding_slug: "ezze".into(),
                branch_id: "ezze-main".into(),
                account_id: "acct_EzzeSandbox".into(),
                mode: StripeMode::Test,
                currency: "USD".into(),
                amount_minor: 1295,
                sale_number: "POS-EZZE-1".into(),
                created_at: NOW,
                provider_id: None,
            },
            return_url: "https://ezze.example.test/pos?company=ezze&sale=sale-1".into(),
        },
    }
}
fn unit(pool: &DatabasePool) -> PgUnitOfWork {
    PgUnitOfWork::new(pool.clone())
}
fn with_database<F, Fut>(test: F)
where
    F: FnOnce(DatabasePool) -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    sqlx::test_block_on(async move {
        let admin_url = std::env::var("ERPX_TEST_ADMIN_URL")
            .expect("ERPX_TEST_ADMIN_URL required for isolated native Postgres tests");
        let admin_options = PgConnectOptions::from_str(&admin_url).expect("invalid test admin URL");
        assert_eq!(admin_options.get_host(), "127.0.0.1");
        assert_eq!(admin_options.get_port(), 5432);
        assert_eq!(admin_options.get_database(), Some("postgres"));
        assert_eq!(admin_options.get_username(), "erpx_test_admin");
        let mut admin = PgConnection::connect_with(&admin_options)
            .await
            .expect("test administrator unavailable");
        static NEXT_DATABASE: AtomicU64 = AtomicU64::new(0);
        let token = format!(
            "{}{}{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT_DATABASE.fetch_add(1, Ordering::SeqCst)
        );
        let name = format!("erpx_dev_rust_pos_{token}");
        let lease = format!("erpx-rust-pos-test:{token}");
        sqlx::raw_sql(AssertSqlSafe(format!(
            "CREATE DATABASE \"{name}\" TEMPLATE template0"
        )))
        .execute(&mut admin)
        .await
        .unwrap();
        sqlx::raw_sql(AssertSqlSafe(format!(
            "REVOKE CONNECT ON DATABASE \"{name}\" FROM PUBLIC; COMMENT ON DATABASE \"{name}\" IS '{lease}'"
        )))
        .execute(&mut admin)
        .await
        .unwrap();
        let config = DatabaseConfig::from_options(admin_options.clone().database(&name)).unwrap();
        let pool = connect_pool(
            &config,
            PoolLimits {
                max_connections: 2,
                acquire_timeout: Duration::from_secs(5),
            },
        )
        .await
        .unwrap();
        test(pool.clone()).await;
        pool.close().await;
        let ownership = sqlx::query(
            "SELECT pg_get_userbyid(datdba)::text owner,shobj_description(oid,'pg_database') lease FROM pg_database WHERE datname=$1",
        )
        .bind(&name)
        .fetch_one(&mut admin)
        .await
        .unwrap();
        assert_eq!(ownership.get::<String, _>("owner"), "erpx_test_admin");
        assert_eq!(ownership.get::<String, _>("lease"), lease);
        for attempt in 0..30 {
            match sqlx::raw_sql(AssertSqlSafe(format!("DROP DATABASE \"{name}\"")))
                .execute(&mut admin)
                .await
            {
                Ok(_) => break,
                Err(error)
                    if error.as_database_error().and_then(|e| e.code()).as_deref()
                        == Some("55006")
                        && attempt < 29 =>
                {
                    std::thread::sleep(Duration::from_millis(100))
                }
                Err(error) => panic!(
                    "owned test database cleanup failed (SQLSTATE {:?})",
                    error.as_database_error().and_then(|e| e.code())
                ),
            }
        }
    });
}

#[test]
fn native_provider_intent_preserves_exact_original_payload_and_rejects_changed_attempt() {
    with_database(|pool| async move {
        migrate(&pool).await;
        let p = payload("ezze-co");
        let first = unit(&pool)
            .run::<String, BusinessError, _>(TransactionOptions::default(), move |c| {
                let p = p.clone();
                Box::pin(async move {
                    PgStripeWorkRepository::new(c)
                        .enqueue("original-job", "payment-1", &p, NOW)
                        .await
                })
            })
            .await
            .unwrap();
        assert_eq!(first, "original-job");
        let before: String =
            sqlx::query_scalar("SELECT payload_json FROM pos_jobs WHERE id='original-job'")
                .fetch_one(pool.raw())
                .await
                .unwrap();
        let replay = unit(&pool)
            .run::<String, BusinessError, _>(TransactionOptions::default(), move |c| {
                Box::pin(async move {
                    PgStripeWorkRepository::new(c)
                        .enqueue("new-command-job", "payment-1", &payload("ezze-co"), NOW + 1)
                        .await
                })
            })
            .await
            .unwrap();
        assert_eq!(replay, "original-job");
        let changed = unit(&pool)
            .run::<String, BusinessError, _>(TransactionOptions::default(), move |c| {
                Box::pin(async move {
                    let mut p = payload("ezze-co");
                    if let StripeWork::Checkout { payment, .. } = &mut p.work {
                        payment.amount_minor = 1296;
                    }
                    PgStripeWorkRepository::new(c)
                        .enqueue("changed-job", "payment-1", &p, NOW + 2)
                        .await
                })
            })
            .await;
        assert!(matches!(
            changed,
            Err(PgTransactionError::Business(BusinessError {
                code: "POS_STRIPE_INTENT_CHANGED",
                ..
            }))
        ));
        let after: String =
            sqlx::query_scalar("SELECT payload_json FROM pos_jobs WHERE id='original-job'")
                .fetch_one(pool.raw())
                .await
                .unwrap();
        assert_eq!(before, after);
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM pos_jobs")
            .fetch_one(pool.raw())
            .await
            .unwrap();
        assert_eq!(count, 1);
    });
}
#[test]
fn native_leases_are_company_scoped_and_expired_workers_cannot_apply_or_rewrite_originals() {
    with_database(|pool| async move {
        migrate(&pool).await;
        unit(&pool)
            .run::<(), BusinessError, _>(TransactionOptions::default(), move |c| {
                Box::pin(async move {
                    let mut r = PgStripeWorkRepository::new(c);
                    r.enqueue("job-1", "payment-1", &payload("ezze-co"), NOW)
                        .await?;
                    Ok(())
                })
            })
            .await
            .unwrap();
        sqlx::query("INSERT INTO pos_jobs(id,company_id,kind,record_id,state,payload_json,created_at) VALUES('legacy-job','ezze-co','checkout','legacy-payment','pending','{}',$1)").bind(NOW).execute(pool.raw()).await.unwrap();
        let foreign = unit(&pool)
            .run::<Option<LeasedStripeWork>, BusinessError, _>(
                TransactionOptions::default(),
                move |c| {
                    Box::pin(async move {
                        PgStripeWorkRepository::new(c)
                            .lease("other-company", "foreign-token", NOW)
                            .await
                    })
                },
            )
            .await
            .unwrap();
        assert!(foreign.is_none());
        let first = unit(&pool)
            .run::<Option<LeasedStripeWork>, BusinessError, _>(
                TransactionOptions::default(),
                move |c| {
                    Box::pin(async move {
                        PgStripeWorkRepository::new(c)
                            .lease("ezze-co", "lease-token-first", NOW)
                            .await
                    })
                },
            )
            .await
            .unwrap()
            .unwrap();
        assert_eq!(first.id, "job-1");
        let second = unit(&pool)
            .run::<Option<LeasedStripeWork>, BusinessError, _>(
                TransactionOptions::default(),
                move |c| {
                    Box::pin(async move {
                        PgStripeWorkRepository::new(c)
                            .lease("ezze-co", "lease-token-second", NOW + 60_001)
                            .await
                    })
                },
            )
            .await
            .unwrap()
            .unwrap();
        assert_ne!(first.token, second.token);
        assert_eq!(first.payload, second.payload);
        let old = first.clone();
        let stale = unit(&pool)
            .run::<(), BusinessError, _>(TransactionOptions::default(), move |c| {
                let old = old.clone();
                Box::pin(async move {
                    PgStripeWorkRepository::new(c)
                        .complete(&old, NOW + 60_002)
                        .await
                })
            })
            .await;
        assert!(matches!(
            stale,
            Err(PgTransactionError::Business(BusinessError {
                code: "POS_STRIPE_LEASE_CHANGED",
                ..
            }))
        ));
        unit(&pool)
            .run::<(), BusinessError, _>(TransactionOptions::default(), move |c| {
                let job = second.clone();
                Box::pin(async move {
                    PgStripeWorkRepository::new(c)
                        .complete(&job, NOW + 60_002)
                        .await
                })
            })
            .await
            .unwrap();
        let legacy: String = sqlx::query_scalar("SELECT state FROM pos_jobs WHERE id='legacy-job'")
            .fetch_one(pool.raw())
            .await
            .unwrap();
        assert_eq!(legacy, "pending");
        let state: String = sqlx::query_scalar("SELECT state FROM pos_jobs WHERE id='job-1'")
            .fetch_one(pool.raw())
            .await
            .unwrap();
        assert_eq!(state, "completed");
    });
}
#[test]
fn provider_job_apply_rolls_back_and_unknown_retry_retains_original_payload_bytes() {
    with_database(|pool| async move {
        migrate(&pool).await;
        let job = unit(&pool)
            .run::<LeasedStripeWork, BusinessError, _>(TransactionOptions::default(), move |c| {
                Box::pin(async move {
                    let mut r = PgStripeWorkRepository::new(c);
                    r.enqueue("job-1", "payment-1", &payload("ezze-co"), NOW)
                        .await?;
                    Ok(r.lease("ezze-co", "lease-token-first", NOW).await?.unwrap())
                })
            })
            .await
            .unwrap();
        let before: String =
            sqlx::query_scalar("SELECT payload_json FROM pos_jobs WHERE id='job-1'")
                .fetch_one(pool.raw())
                .await
                .unwrap();
        let failed = job.clone();
        let rollback = unit(&pool)
            .run::<(), BusinessError, _>(TransactionOptions::default(), move |c| {
                let failed = failed.clone();
                Box::pin(async move {
                    PgStripeWorkRepository::new(c)
                        .complete(&failed, NOW + 1)
                        .await?;
                    Err(BusinessError::invalid(
                        "TEST_DOWNSTREAM_ROLLBACK",
                        "Downstream owner rejected the same unit.",
                    )
                    .into())
                })
            })
            .await;
        assert!(rollback.is_err());
        let state: String = sqlx::query_scalar("SELECT state FROM pos_jobs WHERE id='job-1'")
            .fetch_one(pool.raw())
            .await
            .unwrap();
        assert_eq!(state, "running");
        unit(&pool)
            .run::<(), BusinessError, _>(TransactionOptions::default(), move |c| {
                let job = job.clone();
                Box::pin(async move {
                    PgStripeWorkRepository::new(c)
                        .retry(&job, "POS_STRIPE_OUTCOME_UNKNOWN", NOW + 2)
                        .await
                })
            })
            .await
            .unwrap();
        let after: String =
            sqlx::query_scalar("SELECT payload_json FROM pos_jobs WHERE id='job-1'")
                .fetch_one(pool.raw())
                .await
                .unwrap();
        assert_eq!(before, after);
        let facts: (String, Option<String>, Option<i64>) =
            sqlx::query_as("SELECT state,lease_token,lease_until FROM pos_jobs WHERE id='job-1'")
                .fetch_one(pool.raw())
                .await
                .unwrap();
        assert_eq!(facts, ("pending".into(), None, None));
    });
}

#[test]
fn provider_profile_results_are_immutable_and_never_rebind_an_existing_company_account() {
    with_database(|pool| async move {
        migrate(&pool).await;
        let mut p = payload("ezze-co");
        p.actor.branch_id = None;
        p.actor.binding_json=serde_json::json!({"userId":"actual-fixture-cashier","assignmentId":"fixture-assignment","holdingId":"h004","companyId":"ezze-co","branchId":null}).to_string();
        p.work = StripeWork::Connect {
            country: "US".into(),
            settlement_currency: "USD".into(),
            holding_slug: "ezze".into(),
            return_url: "https://ezze.example.test/pos/settings?company=ezze".into(),
        };
        let p2 = p.clone();
        let job = unit(&pool)
            .run::<LeasedStripeWork, BusinessError, _>(TransactionOptions::default(), move |c| {
                let p = p2.clone();
                Box::pin(async move {
                    let mut r = PgStripeWorkRepository::new(c);
                    r.enqueue("connect-1", "ezze-co", &p, NOW).await?;
                    Ok(r.lease("ezze-co", "connection-lease", NOW).await?.unwrap())
                })
            })
            .await
            .unwrap();
        let profile=StripeAccountProfile::from_provider(&serde_json::json!({"id":"acct_EzzeSandbox","object":"account","country":"US","default_currency":"usd","charges_enabled":true,"payouts_enabled":false,"capabilities":{"card_payments":"active"},"requirements":{"currently_due":[]}}),&serde_json::json!({"id":"US","object":"country_spec","supported_payment_currencies":["usd","eur"]}),"acct_EzzeSandbox").unwrap();
        let saved = profile.clone();
        unit(&pool)
            .run::<(), BusinessError, _>(TransactionOptions::default(), move |c| {
                let job = job.clone();
                let profile = saved.clone();
                Box::pin(async move {
                    let mut r = PgStripeWorkRepository::new(c);
                    r.save_connection(&job, &profile, NOW + 1).await?;
                    let facts = serde_json::to_value(&profile).unwrap();
                    r.store_result(
                        &job,
                        "connection",
                        "ezze-co",
                        &profile.account_id,
                        &profile.account_id,
                        &facts,
                        NOW + 1,
                    )
                    .await?;
                    r.complete(&job, NOW + 1).await
                })
            })
            .await
            .unwrap();
        let facts:(String,String,bool)=sqlx::query_as("SELECT account_id,native_profile_json,livemode FROM pos_connections WHERE company_id='ezze-co'").fetch_one(pool.raw()).await.unwrap();
        assert_eq!(facts.0, "acct_EzzeSandbox");
        assert_eq!(
            serde_json::from_str::<StripeAccountProfile>(&facts.1).unwrap(),
            profile
        );
        assert!(!facts.2);
        assert!(sqlx::query("UPDATE pos_stripe_provider_results SET provider_id='acct_Other' WHERE job_id='connect-1'").execute(pool.raw()).await.is_err());
        assert!(
            sqlx::query("DELETE FROM pos_stripe_provider_results WHERE job_id='connect-1'")
                .execute(pool.raw())
                .await
                .is_err()
        );
        sqlx::query("INSERT INTO pos_connections(company_id,account_id,livemode,state,charges_enabled,payouts_enabled) VALUES('legacy-company','acct_ExistingTH',false,'ready',true,true)").execute(pool.raw()).await.unwrap();
        p.actor.company_id = "legacy-company".into();
        p.actor.binding_json=serde_json::json!({"userId":"actual-fixture-cashier","assignmentId":"fixture-assignment","holdingId":"h004","companyId":"legacy-company","branchId":null}).to_string();
        let wrong = unit(&pool)
            .run::<(), BusinessError, _>(TransactionOptions::default(), move |c| {
                let p = p.clone();
                let profile = profile.clone();
                Box::pin(async move {
                    let mut r = PgStripeWorkRepository::new(c);
                    r.enqueue("connect-other", "legacy-company", &p, NOW + 2)
                        .await?;
                    let job = r
                        .lease("legacy-company", "other-connect-lease", NOW + 2)
                        .await?
                        .unwrap();
                    r.save_connection(&job, &profile, NOW + 3).await
                })
            })
            .await;
        assert!(matches!(
            wrong,
            Err(PgTransactionError::Business(BusinessError {
                code: "POS_CONNECTION_IN_USE",
                ..
            }))
        ));
        let legacy:(String,Option<String>,bool,bool)=sqlx::query_as("SELECT account_id,native_profile_json,charges_enabled,payouts_enabled FROM pos_connections WHERE company_id='legacy-company'").fetch_one(pool.raw()).await.unwrap();
        assert_eq!(legacy, ("acct_ExistingTH".into(), None, true, true));
    });
}
#[test]
fn opaque_dispatch_source_cannot_cross_the_owner_transaction() {
    with_database(|pool| async move {
        migrate(&pool).await;
        let job = unit(&pool)
            .run::<LeasedStripeWork, BusinessError, _>(TransactionOptions::default(), move |c| {
                Box::pin(async move {
                    let mut r = PgStripeWorkRepository::new(c);
                    r.enqueue("dispatch-job", "payment-1", &payload("ezze-co"), NOW)
                        .await?;
                    Ok(r.lease("ezze-co", "native-dispatch-lease", NOW)
                        .await?
                        .unwrap())
                })
            })
            .await
            .unwrap();
        let source = unit(&pool)
            .run::<CurrentStripeDispatchSource, BusinessError, _>(
                TransactionOptions::default(),
                move |c| {
                    let job = job.clone();
                    Box::pin(async move {
                        let mut r = PgStripeWorkRepository::new(c);
                        let source = r.capture_dispatch_source(&job, NOW + 1).await?;
                        r.require_dispatch_source(&source, NOW + 1).await?;
                        Ok(source)
                    })
                },
            )
            .await
            .unwrap();
        // PgUnitOfWork may retry its closure; share the opaque, immutable witness.
        let source = std::sync::Arc::new(source);
        let result = unit(&pool)
            .run::<(), BusinessError, _>(TransactionOptions::default(), move |c| {
                let source = source.clone();
                Box::pin(async move {
                    PgStripeWorkRepository::new(c)
                        .require_dispatch_source(&source, NOW + 2)
                        .await
                })
            })
            .await;
        assert!(matches!(
            result,
            Err(PgTransactionError::Business(BusinessError {
                code: "POS_STRIPE_SOURCE_CHANGED",
                ..
            }))
        ));
    });
}

#[test]
fn retained_typescript_lease_selector_cannot_claim_or_modify_native_provider_jobs() {
    with_database(|pool| async move {
        migrate(&pool).await;
        unit(&pool).run::<(),BusinessError,_>(TransactionOptions::default(),move|c|Box::pin(async move{
   PgStripeWorkRepository::new(c).enqueue("native-first","payment-1",&payload("ezze-co"),NOW).await?;
   sqlx::query("INSERT INTO pos_jobs(id,company_id,kind,record_id,state,payload_json,created_at) VALUES('legacy-later','ezze-co','checkout','legacy-payment','pending','{}',$1)").bind(NOW+1).execute(&mut *c).await?;
   let plan=erpx_pos_server::public::owner_writes_http::owner_write_statement(c,&erpx_platform_shared_server::public::CompanyId::new("ezze-co").unwrap(),"stripe_readposjobs1_307",vec![serde_json::json!("legacy-token"),serde_json::json!(NOW+120000),serde_json::json!(NOW+2),serde_json::json!(NOW+2),serde_json::json!("ezze-co"),serde_json::json!("ezze-co")]).await?;
   let mut chunks=plan.sql.split('?');let mut sql=chunks.next().unwrap().to_owned();for (index,chunk) in chunks.enumerate(){sql.push_str(&format!("${}{}",index+1,chunk));}
   let row=sqlx::query(AssertSqlSafe(sql)).bind("legacy-token").bind(NOW+120000).bind(NOW+2).bind(NOW+2).bind("ezze-co").bind("ezze-co").fetch_one(&mut *c).await?;assert_eq!(row.get::<String,_>("id"),"legacy-later");Ok(())
  })).await.unwrap();
        let native: (String, i64, Option<String>) = sqlx::query_as(
            "SELECT state,attempts,lease_token FROM pos_jobs WHERE id='native-first'",
        )
        .fetch_one(pool.raw())
        .await
        .unwrap();
        assert_eq!(native, ("pending".into(), 0, None));
    });
}

#[test]
fn unknown_outcome_reuses_original_post_body_and_key_across_a_newer_worker() {
    with_database(|pool| async move {
        migrate(&pool).await;
        let job = unit(&pool)
            .run::<LeasedStripeWork, BusinessError, _>(TransactionOptions::default(), move |c| {
                Box::pin(async move {
                    let mut r = PgStripeWorkRepository::new(c);
                    r.enqueue("request-job", "payment-1", &payload("ezze-co"), NOW)
                        .await?;
                    Ok(r.lease("ezze-co", "request-lease", NOW).await?.unwrap())
                })
            })
            .await
            .unwrap();
        let StripeWork::Checkout {
            payment,
            return_url,
        } = &job.payload.work
        else {
            panic!("checkout fixture")
        };
        let request = erpx_pos_server::public::stripe_provider::StripeProviderRequest::checkout(
            payment, return_url, NOW,
        )
        .unwrap();
        let j = job.clone();
        let candidate = request.clone();
        let saved=unit(&pool).run::<erpx_pos_server::public::stripe_provider::StripeProviderRequest,BusinessError,_>(TransactionOptions::default(),move|c|{let j=j.clone();let request=candidate.clone();Box::pin(async move{PgStripeWorkRepository::new(c).retain_request(&j,&request,NOW+1).await})}).await.unwrap();
        assert_eq!(saved, request);
        let mut changed = request.clone();
        changed.idempotency_key = Some("different-worker-generated-key".into());
        changed.form.push((
            "new_worker_field".into(),
            "must not replace original".into(),
        ));
        let j = job.clone();
        let original=unit(&pool).run::<erpx_pos_server::public::stripe_provider::StripeProviderRequest,BusinessError,_>(TransactionOptions::default(),move|c|{let j=j.clone();let changed=changed.clone();Box::pin(async move{PgStripeWorkRepository::new(c).retain_request(&j,&changed,NOW+2).await})}).await.unwrap();
        assert_eq!(original, request);
        assert!(sqlx::query("UPDATE pos_stripe_provider_requests SET request_json='{}' WHERE job_id='request-job'").execute(pool.raw()).await.is_err());
        assert!(
            sqlx::query("UPDATE pos_jobs SET payload_json='{}' WHERE id='request-job'")
                .execute(pool.raw())
                .await
                .is_err()
        );
        assert!(
            sqlx::query("DELETE FROM pos_jobs WHERE id='request-job'")
                .execute(pool.raw())
                .await
                .is_err()
        );
    });
}
