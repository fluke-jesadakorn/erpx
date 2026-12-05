//! Dynamic PMS read plans whose closed branches depend on typed flags, a
//! runtime module list or the compiled release artifact. The owner plans the
//! exact statement; the caller executes it on its already-open unit. No SQL is
//! accepted from the wire and no TypeScript SQL remains for these kinds.

use serde_json::Value;
use std::sync::OnceLock;

use crate::adapters::native_read_dynamic_sql as sql;

/// New allow-listed dynamic read kinds. Kept here because their SQL is planned
/// from typed values rather than a single static literal.
pub const PMS_RD_ROLLOUT_ENABLED: &str = "pms_rd_rollout_enabled";
pub const PMS_RD_ROLLOUT_ENABLED_MODULES: &str = "pms_rd_rollout_enabled_modules";
pub const PMS_RD_ROLLOUT_ACTIVE: &str = "pms_rd_rollout_active";
pub const PMS_RD_HOME_TASKS: &str = "pms_rd_home_tasks";
pub const PMS_RD_HOME_TASK_COUNTS: &str = "pms_rd_home_task_counts";
pub const PMS_RD_SOCIAL_SOURCE_RELEASE_NEW: &str = "pms_rd_social_source_release_new";
pub const PMS_RD_SOCIAL_SOURCE_RELEASE_SETTLE: &str = "pms_rd_social_source_release_settle";
pub const PMS_RD_SOCIAL_SOURCE_RELEASE_HISTORY: &str = "pms_rd_social_source_release_history";
pub const PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_NEW: &str = "pms_rd_social_source_release_prod_new";
pub const PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_SETTLE: &str =
    "pms_rd_social_source_release_prod_settle";
pub const PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_HISTORY: &str =
    "pms_rd_social_source_release_prod_history";
pub const PMS_RD_EXEC_METRIC_HOTEL_ROOMS: &str = "pms_rd_exec_metric_hotel_rooms";
pub const PMS_RD_EXEC_METRIC_HOTEL_OCCUPANCY: &str = "pms_rd_exec_metric_hotel_occupancy";
pub const PMS_RD_EXEC_METRIC_HOTEL_ADR: &str = "pms_rd_exec_metric_hotel_adr";
pub const PMS_RD_EXEC_METRIC_HOTEL_REVPAR: &str = "pms_rd_exec_metric_hotel_revpar";
pub const PMS_RD_EXEC_METRIC_HOTEL_GUEST_ACCOUNT_BALANCE: &str =
    "pms_rd_exec_metric_hotel_guest_account_balance";
pub const PMS_RD_EXEC_METRIC_HOTEL_NIGHT_AUDIT_BLOCKERS: &str =
    "pms_rd_exec_metric_hotel_night_audit_blockers";

pub struct PlannedRead {
    pub sql: String,
    pub values: Vec<Value>,
}

const HOME_FLAGS: [&str; 8] = [
    "__PERM_FINANCE_APPROVE__",
    "__PERM_PMS_CASHIER__",
    "__PERM_PMS_APPROVE__",
    "__PERM_PMS_AUDIT__",
    "__PERM_PMS_FRONTDESK__",
    "__PERM_PMS_HOUSEKEEPING__",
    "__PERM_PMS_INSPECT__",
    "__PERM_PMS_MAINTENANCE__",
];

fn release_version() -> &'static str {
    static VERSION: OnceLock<String> = OnceLock::new();
    VERSION
        .get_or_init(|| {
            serde_json::from_str::<Value>(include_str!(
                "../../../../../platform/catalogue/src/release-artifact.json"
            ))
            .ok()
            .and_then(|value| value.get("softwareVersion")?.as_str().map(str::to_owned))
            .unwrap_or_else(|| "unbuilt".to_owned())
        })
        .as_str()
}

fn with_release(template: &str, unbuilt: &str) -> String {
    if release_version() == "unbuilt" {
        unbuilt.to_owned()
    } else {
        template.replace("__PMS_RELEASE__", release_version())
    }
}

fn string(value: &Value) -> Option<&str> {
    value.as_str()
}

fn rollout_enabled(values: &[Value], with_modules: bool) -> Option<PlannedRead> {
    let company = string(values.first()?)?;
    let modules = if with_modules {
        values[1..].iter().map(string).collect::<Option<Vec<_>>>()?
    } else {
        if values.len() != 1 {
            return None;
        }
        Vec::new()
    };
    if modules.len() > 64 {
        return None;
    }
    let mut statement =
        "SELECT module_id FROM company_feature_rollouts f WHERE company_id=?".to_owned();
    if with_modules {
        statement.push_str(" AND module_id IN (");
        statement.push_str(&vec!["?"; modules.len()].join(","));
        statement.push(')');
    }
    statement.push_str(" AND ");
    statement.push_str(&with_release(
        sql::ROLLOUT_ACTIVE,
        sql::ROLLOUT_ACTIVE_UNBUILT,
    ));
    let mut binds = vec![Value::String(company.to_owned())];
    binds.extend(
        modules
            .into_iter()
            .map(|module| Value::String(module.to_owned())),
    );
    Some(PlannedRead {
        sql: statement,
        values: binds,
    })
}

fn rollout_active(values: &[Value]) -> Option<PlannedRead> {
    if values.len() != 2 {
        return None;
    }
    let company = string(&values[0])?;
    let module = string(&values[1])?;
    Some(PlannedRead {
        sql: format!(
            "SELECT 1 FROM company_feature_rollouts f WHERE company_id=? AND module_id=? AND {}",
            with_release(sql::ROLLOUT_ACTIVE, sql::ROLLOUT_ACTIVE_UNBUILT)
        ),
        values: vec![
            Value::String(company.to_owned()),
            Value::String(module.to_owned()),
        ],
    })
}

fn home(values: &[Value], counts: bool) -> Option<PlannedRead> {
    if values.len() != 19 {
        return None;
    }
    let flags = values[..8]
        .iter()
        .map(|value| value.as_bool())
        .collect::<Option<Vec<_>>>()?;
    let mine = values[8].as_bool()?;
    let mut statement = if mine {
        sql::HOME_TASKS_MINE
    } else {
        sql::HOME_TASKS
    }
    .to_owned();
    for (placeholder, enabled) in HOME_FLAGS.iter().zip(flags) {
        statement = statement.replace(placeholder, if enabled { "TRUE" } else { "FALSE" });
    }
    if counts {
        statement = format!(
            "SELECT label,count(*) count,count(*) FILTER (WHERE urgent) urgent FROM ({statement}) tasks GROUP BY label ORDER BY urgent DESC,count DESC,label"
        );
    }
    Some(PlannedRead {
        sql: statement,
        values: values[9..].to_vec(),
    })
}

fn social(
    values: &[Value],
    template: &str,
    unbuilt: &str,
    production: bool,
) -> Option<PlannedRead> {
    if values.len() != 3 || values.iter().any(|value| string(value).is_none()) {
        return None;
    }
    Some(PlannedRead {
        sql: if production {
            with_release(template, unbuilt)
        } else {
            template.to_owned()
        },
        values: values.to_vec(),
    })
}

fn exec_metric(kind: &str, values: &[Value]) -> Option<PlannedRead> {
    if kind == PMS_RD_EXEC_METRIC_HOTEL_ROOMS {
        return (values.len() == 3).then(|| PlannedRead {
            sql: sql::EXEC_METRIC_HOTEL_ROOMS.to_owned(),
            values: values.to_vec(),
        });
    }
    let breakdown = string(values.first()?)?;
    let binds = values[1..].to_vec();
    let (template, expected) = match kind {
        PMS_RD_EXEC_METRIC_HOTEL_OCCUPANCY => (
            match breakdown {
                "month" => sql::EXEC_METRIC_OCCUPANCY_MONTH,
                "branch" => sql::EXEC_METRIC_OCCUPANCY_BRANCH,
                "property" => sql::EXEC_METRIC_OCCUPANCY_PROPERTY,
                _ => sql::EXEC_METRIC_OCCUPANCY_DEFAULT,
            },
            5,
        ),
        PMS_RD_EXEC_METRIC_HOTEL_ADR => (
            match breakdown {
                "month" => sql::EXEC_METRIC_ADR_MONTH,
                "branch" => sql::EXEC_METRIC_ADR_BRANCH,
                "property" => sql::EXEC_METRIC_ADR_PROPERTY,
                _ => sql::EXEC_METRIC_ADR_DEFAULT,
            },
            8,
        ),
        PMS_RD_EXEC_METRIC_HOTEL_REVPAR => (
            match breakdown {
                "month" => sql::EXEC_METRIC_REVPAR_MONTH,
                "branch" => sql::EXEC_METRIC_REVPAR_BRANCH,
                "property" => sql::EXEC_METRIC_REVPAR_PROPERTY,
                _ => sql::EXEC_METRIC_REVPAR_DEFAULT,
            },
            8,
        ),
        PMS_RD_EXEC_METRIC_HOTEL_GUEST_ACCOUNT_BALANCE => (
            match breakdown {
                "branch" => sql::EXEC_METRIC_GUEST_ACCOUNT_BALANCE_BRANCH,
                "property" => sql::EXEC_METRIC_GUEST_ACCOUNT_BALANCE_PROPERTY,
                _ => sql::EXEC_METRIC_GUEST_ACCOUNT_BALANCE_DEFAULT,
            },
            4,
        ),
        PMS_RD_EXEC_METRIC_HOTEL_NIGHT_AUDIT_BLOCKERS => (
            match breakdown {
                "month" => sql::EXEC_METRIC_NIGHT_AUDIT_BLOCKERS_MONTH,
                "status" => sql::EXEC_METRIC_NIGHT_AUDIT_BLOCKERS_STATUS,
                "property" => sql::EXEC_METRIC_NIGHT_AUDIT_BLOCKERS_PROPERTY,
                _ => sql::EXEC_METRIC_NIGHT_AUDIT_BLOCKERS_DEFAULT,
            },
            5,
        ),
        _ => return None,
    };
    (binds.len() == expected).then(|| PlannedRead {
        sql: template.to_owned(),
        values: binds,
    })
}

/// Whether a kind is an allow-listed dynamic owner read.
pub fn is_dynamic_read(kind: &str) -> bool {
    matches!(
        kind,
        PMS_RD_ROLLOUT_ENABLED
            | PMS_RD_ROLLOUT_ENABLED_MODULES
            | PMS_RD_ROLLOUT_ACTIVE
            | PMS_RD_HOME_TASKS
            | PMS_RD_HOME_TASK_COUNTS
            | PMS_RD_SOCIAL_SOURCE_RELEASE_NEW
            | PMS_RD_SOCIAL_SOURCE_RELEASE_SETTLE
            | PMS_RD_SOCIAL_SOURCE_RELEASE_HISTORY
            | PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_NEW
            | PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_SETTLE
            | PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_HISTORY
            | PMS_RD_EXEC_METRIC_HOTEL_ROOMS
            | PMS_RD_EXEC_METRIC_HOTEL_OCCUPANCY
            | PMS_RD_EXEC_METRIC_HOTEL_ADR
            | PMS_RD_EXEC_METRIC_HOTEL_REVPAR
            | PMS_RD_EXEC_METRIC_HOTEL_GUEST_ACCOUNT_BALANCE
            | PMS_RD_EXEC_METRIC_HOTEL_NIGHT_AUDIT_BLOCKERS
    )
}

/// Resolve a dynamic kind to its exact statement and SQL binds. The returned
/// values exclude any planning flags that only selected closed SQL branches.
pub fn plan_dynamic_read(kind: &str, values: &[Value]) -> Option<PlannedRead> {
    match kind {
        PMS_RD_ROLLOUT_ENABLED => rollout_enabled(values, false),
        PMS_RD_ROLLOUT_ENABLED_MODULES => rollout_enabled(values, true),
        PMS_RD_ROLLOUT_ACTIVE => rollout_active(values),
        PMS_RD_HOME_TASKS => home(values, false),
        PMS_RD_HOME_TASK_COUNTS => home(values, true),
        PMS_RD_SOCIAL_SOURCE_RELEASE_NEW => social(values, sql::SOCIAL_RELEASE_NEW, "", false),
        PMS_RD_SOCIAL_SOURCE_RELEASE_SETTLE => {
            social(values, sql::SOCIAL_RELEASE_SETTLE, "", false)
        }
        PMS_RD_SOCIAL_SOURCE_RELEASE_HISTORY => {
            social(values, sql::SOCIAL_RELEASE_HISTORY, "", false)
        }
        PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_NEW => social(
            values,
            sql::SOCIAL_RELEASE_PROD_NEW,
            sql::SOCIAL_RELEASE_PROD_NEW_UNBUILT,
            true,
        ),
        PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_SETTLE => social(
            values,
            sql::SOCIAL_RELEASE_PROD_SETTLE,
            sql::SOCIAL_RELEASE_PROD_SETTLE_UNBUILT,
            true,
        ),
        PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_HISTORY => social(
            values,
            sql::SOCIAL_RELEASE_PROD_HISTORY,
            sql::SOCIAL_RELEASE_PROD_HISTORY_UNBUILT,
            true,
        ),
        PMS_RD_EXEC_METRIC_HOTEL_ROOMS
        | PMS_RD_EXEC_METRIC_HOTEL_OCCUPANCY
        | PMS_RD_EXEC_METRIC_HOTEL_ADR
        | PMS_RD_EXEC_METRIC_HOTEL_REVPAR
        | PMS_RD_EXEC_METRIC_HOTEL_GUEST_ACCOUNT_BALANCE
        | PMS_RD_EXEC_METRIC_HOTEL_NIGHT_AUDIT_BLOCKERS => exec_metric(kind, values),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rollout_kinds_plan_closed_module_lists() {
        let enabled =
            plan_dynamic_read(PMS_RD_ROLLOUT_ENABLED, &[json!("company")]).expect("enabled");
        assert_eq!(enabled.values, vec![json!("company")]);
        assert!(enabled.sql.starts_with(
            "SELECT module_id FROM company_feature_rollouts f WHERE company_id=? AND (CASE"
        ));
        assert!(!enabled.sql.contains("module_id IN"));
        let modules = plan_dynamic_read(
            PMS_RD_ROLLOUT_ENABLED_MODULES,
            &[json!("company"), json!("pms"), json!("finance")],
        )
        .expect("enabled modules");
        assert_eq!(
            modules.values,
            vec![json!("company"), json!("pms"), json!("finance")]
        );
        assert!(modules.sql.contains("module_id IN (?,?)"));
        let active = plan_dynamic_read(PMS_RD_ROLLOUT_ACTIVE, &[json!("company"), json!("pms")])
            .expect("active");
        assert_eq!(active.values, vec![json!("company"), json!("pms")]);
        assert!(active.sql.starts_with(
            "SELECT 1 FROM company_feature_rollouts f WHERE company_id=? AND module_id=? AND (CASE"
        ));
        assert!(!is_dynamic_read("pms_rd_rollout_unknown"));
    }

    #[test]
    fn home_kinds_replace_closed_permission_flags() {
        let mut values = vec![
            json!(true),
            json!(false),
            json!(true),
            json!(false),
            json!(true),
            json!(false),
            json!(true),
            json!(false),
            json!(true),
        ];
        values.extend((0..10).map(|index| json!(format!("value-{index}"))));
        let tasks = plan_dynamic_read(PMS_RD_HOME_TASKS, &values).expect("tasks");
        assert_eq!(tasks.values.len(), 10);
        assert!(tasks.sql.contains("TRUE AND NOT"));
        assert!(!tasks.sql.contains("__PERM_"));
        let counts = plan_dynamic_read(PMS_RD_HOME_TASK_COUNTS, &values).expect("counts");
        assert!(counts.sql.starts_with("SELECT label,count(*) count"));
        assert!(
            counts
                .sql
                .contains("FROM (WITH operational AS MATERIALIZED")
        );
        assert!(!counts.sql.contains("__PERM_"));
        assert!(plan_dynamic_read(PMS_RD_HOME_TASKS, &values[..18]).is_none());
    }

    #[test]
    fn social_release_kinds_keep_three_binds() {
        let values = [json!("role"), json!("company"), json!("[\"source\"]")];
        for kind in [
            PMS_RD_SOCIAL_SOURCE_RELEASE_NEW,
            PMS_RD_SOCIAL_SOURCE_RELEASE_SETTLE,
            PMS_RD_SOCIAL_SOURCE_RELEASE_HISTORY,
            PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_NEW,
            PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_SETTLE,
            PMS_RD_SOCIAL_SOURCE_RELEASE_PROD_HISTORY,
        ] {
            let plan = plan_dynamic_read(kind, &values).expect("social release");
            assert_eq!(plan.values, values, "{kind}");
            assert!(
                plan.sql.contains(
                    "social_pms_source.id IN(SELECT jsonb_array_elements_text(?::jsonb))"
                ),
                "{kind}"
            );
            assert!(
                plan.sql
                    .starts_with("WITH social_purchase_actor AS(SELECT ?::text role"),
                "{kind}"
            );
            assert!(!plan.sql.contains("__PMS_RELEASE__"), "{kind}");
        }
    }

    #[test]
    fn exec_metric_kinds_select_closed_breakdown_sql() {
        let rooms = plan_dynamic_read(
            PMS_RD_EXEC_METRIC_HOTEL_ROOMS,
            &[json!("company"), json!("branch"), json!("branch")],
        )
        .expect("rooms");
        assert_eq!(rooms.values.len(), 3);
        assert!(rooms.sql.contains("GROUP BY p.id,p.name"));
        let occupancy = plan_dynamic_read(
            PMS_RD_EXEC_METRIC_HOTEL_OCCUPANCY,
            &[
                json!("month"),
                json!("company"),
                json!("branch"),
                json!("branch"),
                json!("from"),
                json!("to"),
            ],
        )
        .expect("occupancy");
        assert_eq!(occupancy.values.len(), 5);
        assert!(
            occupancy
                .sql
                .contains("substring(r.data_json::jsonb->>'date',1,7)")
        );
        let blockers = plan_dynamic_read(
            PMS_RD_EXEC_METRIC_HOTEL_NIGHT_AUDIT_BLOCKERS,
            &[
                json!("status"),
                json!("company"),
                json!("branch"),
                json!("branch"),
                json!("from"),
                json!("to"),
            ],
        )
        .expect("blockers");
        assert!(
            blockers
                .sql
                .contains("COALESCE(j.error_code,'PMS_JOB_FAILED')")
        );
        assert!(
            plan_dynamic_read(
                PMS_RD_EXEC_METRIC_HOTEL_ADR,
                &[
                    json!("month"),
                    json!("company"),
                    json!("branch"),
                    json!("branch"),
                    json!("THB"),
                    json!("from"),
                    json!("to"),
                    json!("from")
                ],
            )
            .is_none()
        );
    }
}
