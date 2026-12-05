//! Owner-owned caller-unit analytics reads for CRM. Each kind resolves to
//! the exact retired TypeScript SELECT literal and its positional bind
//! count; the caller executes the statement on its own already-open unit.
//! The scope variants differ only by the closed current-authority
//! predicate selected from the retired `crmLeadProjectionScope` state; no
//! SQL is accepted from the wire.

use super::native_read_sql::NativeReadStatement;

/// Closed current projection-authority predicate shared by the scoped
/// variants. It is emitted once and concatenated at compile time.
macro_rules! crm_projection_scope {
    () => {
        r#"EXISTS(WITH crm_projection_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT lead.* FROM (SELECT lead.id,lead.company_id,lead.branch_id,lead.department_id,
 jsonb_build_object('lead',jsonb_build_array(lead.id,lead.company_id,lead.branch_id,lead.department_id,lead.account_id,lead.contact_id,lead.created_by),'account',jsonb_build_array(account.id,account.company_id,account.kind,account.created_by),'contact',jsonb_build_array(contact.id,contact.company_id,contact.account_id,contact.created_by),'customer',jsonb_build_array(customer.id,customer.company_id,customer.kind)) witness
 FROM crm_leads lead JOIN crm_accounts account ON account.id=lead.account_id AND account.company_id=lead.company_id
 JOIN crm_contacts contact ON contact.id=lead.contact_id AND contact.account_id=account.id AND contact.company_id=lead.company_id
 LEFT JOIN (SELECT id,company_id,kind,status FROM finance_parties) customer ON customer.id=account.finance_party_id AND customer.company_id=lead.company_id AND customer.kind='customer'
 WHERE account.finance_party_id IS NULL OR customer.id IS NOT NULL) lead WHERE NOT EXISTS(SELECT 1 FROM crm_opportunities opportunity WHERE opportunity.lead_id=lead.id) OR EXISTS(SELECT 1 FROM (SELECT lead.id,lead.company_id,lead.branch_id,lead.department_id,jsonb_build_object('lead',lead.witness,'opportunity',jsonb_build_array(opportunity.id,opportunity.lead_id,opportunity.customer_id,opportunity.currency,opportunity.quote_id,opportunity.sales_id,opportunity.reservation_id),'quote',to_jsonb(quote),'sale',to_jsonb(sale),'reservation',to_jsonb(reservation)) witness
 FROM (SELECT lead.id,lead.company_id,lead.branch_id,lead.department_id,
 jsonb_build_object('lead',jsonb_build_array(lead.id,lead.company_id,lead.branch_id,lead.department_id,lead.account_id,lead.contact_id,lead.created_by),'account',jsonb_build_array(account.id,account.company_id,account.kind,account.created_by),'contact',jsonb_build_array(contact.id,contact.company_id,contact.account_id,contact.created_by),'customer',jsonb_build_array(customer.id,customer.company_id,customer.kind)) witness
 FROM crm_leads lead JOIN crm_accounts account ON account.id=lead.account_id AND account.company_id=lead.company_id
 JOIN crm_contacts contact ON contact.id=lead.contact_id AND contact.account_id=account.id AND contact.company_id=lead.company_id
 LEFT JOIN (SELECT id,company_id,kind,status FROM finance_parties) customer ON customer.id=account.finance_party_id AND customer.company_id=lead.company_id AND customer.kind='customer'
 WHERE account.finance_party_id IS NULL OR customer.id IS NOT NULL) lead JOIN crm_leads native ON native.id=lead.id JOIN crm_accounts account ON account.id=native.account_id
 JOIN crm_opportunities opportunity ON opportunity.lead_id=lead.id JOIN (SELECT id,company_id,kind,status FROM finance_parties) customer ON customer.id=opportunity.customer_id AND customer.company_id=lead.company_id AND customer.kind='customer' AND account.finance_party_id=customer.id AND account.reviewed_by IS NOT NULL
 LEFT JOIN (SELECT id,company_id,branch_id,department_id,kind,party_id,currency,source_id FROM commerce_orders) quote ON quote.id=opportunity.quote_id AND quote.company_id=lead.company_id AND quote.branch_id=lead.branch_id AND quote.department_id IS NOT DISTINCT FROM lead.department_id AND quote.party_id=customer.id AND quote.currency=opportunity.currency AND quote.kind='quote'
 LEFT JOIN (SELECT id,company_id,branch_id,department_id,kind,party_id,currency,source_id FROM commerce_orders) sale ON sale.id=opportunity.sales_id AND sale.company_id=lead.company_id AND sale.branch_id=lead.branch_id AND sale.department_id IS NOT DISTINCT FROM lead.department_id AND sale.party_id=customer.id AND sale.currency=opportunity.currency AND sale.kind='sales' AND sale.source_id=quote.id
 LEFT JOIN (SELECT reservation.id,property.company_id,property.branch_id,property.id property_id,reservation.data_json::jsonb->>'guestId' guest_id FROM pms_records reservation JOIN pms_properties property ON property.id=reservation.property_id WHERE reservation.kind='reservation') reservation ON reservation.id=opportunity.reservation_id AND reservation.company_id=lead.company_id AND reservation.branch_id=lead.branch_id AND EXISTS(SELECT 1 FROM crm_guest_links guest_link WHERE guest_link.contact_id=native.contact_id AND guest_link.company_id=lead.company_id AND guest_link.guest_id=reservation.guest_id AND guest_link.property_id=reservation.property_id)
 WHERE (opportunity.quote_id IS NULL OR quote.id IS NOT NULL) AND (opportunity.sales_id IS NULL OR sale.id IS NOT NULL) AND (opportunity.reservation_id IS NULL OR reservation.id IS NOT NULL)) opportunity WHERE opportunity.id=lead.id AND opportunity.company_id=lead.company_id)) crm_projection CROSS JOIN crm_projection_clock WHERE crm_projection.id=l.id AND crm_projection.company_id=l.company_id AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=crm_projection.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'commerce.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=crm_projection.branch_id OR g.scope_kind='department' AND g.scope_node_id=crm_projection.department_id)) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=crm_projection.company_id AND starts_at<=crm_projection_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=crm_projection.company_id AND retained_at<=crm_projection_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1))))"#
    };
}

const CRM_PROJECTION_SCOPE: &str = crm_projection_scope!();

/// Legacy (non-enforced) owner option directory.
const SQL_ANALYTICS_OWNER_OPTIONS: &str = r#"SELECT DISTINCT l.owner_id id,COALESCE(person.legal_name,l.owner_id) name FROM crm_leads l LEFT JOIN (SELECT "id","user_id","company_id","legal_name","preferred_name","email","phone","country_code","status","version","created_by","created_at","updated_at","merged_into_id","work_email","work_phone" FROM hr_people) person ON person.user_id=l.owner_id AND person.company_id=l.company_id AND person.merged_into_id IS NULL WHERE l.company_id=? AND (?::text IS NULL OR l.branch_id=?) AND TRUE ORDER BY name"#;
/// Scoped owner option directory with the current assignment and purchased history.
const SQL_ANALYTICS_OWNER_OPTIONS_SCOPED: &str = concat!(
    r#"SELECT DISTINCT l.owner_id id,COALESCE(person.legal_name,l.owner_id) name FROM crm_leads l LEFT JOIN (SELECT "id","user_id","company_id","legal_name","preferred_name","email","phone","country_code","status","version","created_by","created_at","updated_at","merged_into_id","work_email","work_phone" FROM hr_people) person ON person.user_id=l.owner_id AND person.company_id=l.company_id AND person.merged_into_id IS NULL WHERE l.company_id=? AND (?::text IS NULL OR l.branch_id=?) AND "#,
    crm_projection_scope!(),
    r#" ORDER BY name"#,
);
/// Native successor of the legacy owner option directory.
pub const CRM_RD_ANALYTICS_OWNER_OPTIONS: &str = "crm_rd_analytics_owner_options";
const READ_ANALYTICS_OWNER_OPTIONS: NativeReadStatement = NativeReadStatement {
    kind: CRM_RD_ANALYTICS_OWNER_OPTIONS,
    sql: SQL_ANALYTICS_OWNER_OPTIONS,
    bind_count: 3,
};
/// Native successor of the scoped owner option directory.
pub const CRM_RD_ANALYTICS_OWNER_OPTIONS_SCOPED: &str = "crm_rd_analytics_owner_options_scoped";
const READ_ANALYTICS_OWNER_OPTIONS_SCOPED: NativeReadStatement = NativeReadStatement {
    kind: CRM_RD_ANALYTICS_OWNER_OPTIONS_SCOPED,
    sql: SQL_ANALYTICS_OWNER_OPTIONS_SCOPED,
    bind_count: 6,
};

/// Legacy (non-enforced) case event read.
const SQL_ANALYTICS_EVENTS: &str = r#"SELECT event.lead_id,event.opportunity_id,event.action,event.snapshot_json,event.created_at FROM crm_case_events event JOIN crm_leads l ON l.id=event.lead_id WHERE l.company_id=? AND event.created_at<=? AND (?::text IS NULL OR l.branch_id=?) AND (?::text IS NULL OR l.department_id=?) AND TRUE ORDER BY event.created_at,event.id"#;
/// Scoped case event read with the current assignment and purchased history.
const SQL_ANALYTICS_EVENTS_SCOPED: &str = concat!(
    r#"SELECT event.lead_id,event.opportunity_id,event.action,event.snapshot_json,event.created_at FROM crm_case_events event JOIN crm_leads l ON l.id=event.lead_id WHERE l.company_id=? AND event.created_at<=? AND (?::text IS NULL OR l.branch_id=?) AND (?::text IS NULL OR l.department_id=?) AND "#,
    crm_projection_scope!(),
    r#" ORDER BY event.created_at,event.id"#,
);
/// Native successor of the legacy case event read.
pub const CRM_RD_ANALYTICS_EVENTS: &str = "crm_rd_analytics_events";
const READ_ANALYTICS_EVENTS: NativeReadStatement = NativeReadStatement {
    kind: CRM_RD_ANALYTICS_EVENTS,
    sql: SQL_ANALYTICS_EVENTS,
    bind_count: 6,
};
/// Native successor of the scoped case event read.
pub const CRM_RD_ANALYTICS_EVENTS_SCOPED: &str = "crm_rd_analytics_events_scoped";
const READ_ANALYTICS_EVENTS_SCOPED: NativeReadStatement = NativeReadStatement {
    kind: CRM_RD_ANALYTICS_EVENTS_SCOPED,
    sql: SQL_ANALYTICS_EVENTS_SCOPED,
    bind_count: 9,
};

/// Legacy (non-enforced) overdue activity read.
const SQL_ANALYTICS_OVERDUE: &str = r#"SELECT activity.id,activity.lead_id FROM crm_lead_activities activity JOIN crm_leads l ON l.id=activity.lead_id AND l.company_id=activity.company_id WHERE activity.company_id=? AND activity.status='open' AND activity.due_date<? AND (?::text IS NULL OR l.branch_id=?) AND (?::text IS NULL OR activity.owner_id=?) AND TRUE"#;
/// Scoped overdue activity read with the current assignment and purchased history.
const SQL_ANALYTICS_OVERDUE_SCOPED: &str = concat!(
    r#"SELECT activity.id,activity.lead_id FROM crm_lead_activities activity JOIN crm_leads l ON l.id=activity.lead_id AND l.company_id=activity.company_id WHERE activity.company_id=? AND activity.status='open' AND activity.due_date<? AND (?::text IS NULL OR l.branch_id=?) AND (?::text IS NULL OR activity.owner_id=?) AND "#,
    crm_projection_scope!(),
    r#""#,
);
/// Native successor of the legacy overdue activity read.
pub const CRM_RD_ANALYTICS_OVERDUE: &str = "crm_rd_analytics_overdue";
const READ_ANALYTICS_OVERDUE: NativeReadStatement = NativeReadStatement {
    kind: CRM_RD_ANALYTICS_OVERDUE,
    sql: SQL_ANALYTICS_OVERDUE,
    bind_count: 6,
};
/// Native successor of the scoped overdue activity read.
pub const CRM_RD_ANALYTICS_OVERDUE_SCOPED: &str = "crm_rd_analytics_overdue_scoped";
const READ_ANALYTICS_OVERDUE_SCOPED: NativeReadStatement = NativeReadStatement {
    kind: CRM_RD_ANALYTICS_OVERDUE_SCOPED,
    sql: SQL_ANALYTICS_OVERDUE_SCOPED,
    bind_count: 9,
};

/// Legacy (non-enforced) qualification event read.
const SQL_ANALYTICS_QUALIFICATION_EVENTS: &str = r#"SELECT DISTINCT event.lead_id FROM crm_case_events event JOIN crm_leads l ON l.id=event.lead_id WHERE l.company_id=? AND event.action='qualify' AND event.created_at<=? AND TRUE"#;
/// Scoped qualification event read with the current assignment and purchased history.
const SQL_ANALYTICS_QUALIFICATION_EVENTS_SCOPED: &str = concat!(
    r#"SELECT DISTINCT event.lead_id FROM crm_case_events event JOIN crm_leads l ON l.id=event.lead_id WHERE l.company_id=? AND event.action='qualify' AND event.created_at<=? AND "#,
    crm_projection_scope!(),
    r#""#,
);
/// Native successor of the legacy qualification event read.
pub const CRM_RD_ANALYTICS_QUALIFICATION_EVENTS: &str = "crm_rd_analytics_qualification_events";
const READ_ANALYTICS_QUALIFICATION_EVENTS: NativeReadStatement = NativeReadStatement {
    kind: CRM_RD_ANALYTICS_QUALIFICATION_EVENTS,
    sql: SQL_ANALYTICS_QUALIFICATION_EVENTS,
    bind_count: 2,
};
/// Native successor of the scoped qualification event read.
pub const CRM_RD_ANALYTICS_QUALIFICATION_EVENTS_SCOPED: &str =
    "crm_rd_analytics_qualification_events_scoped";
const READ_ANALYTICS_QUALIFICATION_EVENTS_SCOPED: NativeReadStatement = NativeReadStatement {
    kind: CRM_RD_ANALYTICS_QUALIFICATION_EVENTS_SCOPED,
    sql: SQL_ANALYTICS_QUALIFICATION_EVENTS_SCOPED,
    bind_count: 5,
};

/// Allow-listed fixed CRM analytics reads. The package-enforcement mode and
/// current report permission select the closed legacy/scoped variant.
pub const READS: &[NativeReadStatement] = &[
    READ_ANALYTICS_OWNER_OPTIONS,
    READ_ANALYTICS_OWNER_OPTIONS_SCOPED,
    READ_ANALYTICS_EVENTS,
    READ_ANALYTICS_EVENTS_SCOPED,
    READ_ANALYTICS_OVERDUE,
    READ_ANALYTICS_OVERDUE_SCOPED,
    READ_ANALYTICS_QUALIFICATION_EVENTS,
    READ_ANALYTICS_QUALIFICATION_EVENTS_SCOPED,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_declare_matching_placeholder_counts_and_stay_ledger_free() {
        for read in READS {
            assert_eq!(
                read.sql.matches('?').count(),
                read.bind_count,
                "{}",
                read.kind
            );
            let upper = read.sql.to_ascii_uppercase();
            assert!(upper.starts_with("SELECT "), "{}", read.kind);
            assert!(!upper.contains("INSERT"), "{}", read.kind);
            assert!(!upper.contains(" UPDATE "), "{}", read.kind);
            assert!(!upper.contains("DELETE "), "{}", read.kind);
            assert!(!upper.contains("FOR UPDATE"), "{}", read.kind);
            assert!(!upper.contains("LOCK TABLE"), "{}", read.kind);
        }
    }

    #[test]
    fn duplicate_kinds_are_not_admitted() {
        let mut kinds = std::collections::BTreeSet::new();
        for read in READS {
            assert!(kinds.insert(read.kind), "{}", read.kind);
            assert_eq!(
                crate::adapters::native_read_sql::read_statement(read.kind).map(|item| item.kind),
                Some(read.kind)
            );
        }
        assert!(crate::adapters::native_read_sql::read_statement(
            "crm_rd_analytics_not_registered"
        )
        .is_none());
    }

    #[test]
    fn scoped_variants_share_one_current_authority_predicate() {
        assert_eq!(CRM_PROJECTION_SCOPE.matches('?').count(), 3);
        for read in READS.iter().filter(|read| read.kind.ends_with("_scoped")) {
            assert!(read.sql.contains(CRM_PROJECTION_SCOPE), "{}", read.kind);
        }
    }
}
