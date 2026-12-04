//! Owner-owned caller-unit read plans for the CRM identity, record, attachment
//! and analytics workspaces. Each kind resolves to the exact retired TypeScript
//! SELECT literal and its positional bind count; the caller executes the
//! statement on its own already-open unit. No SQL is accepted from the wire and
//! no TypeScript SQL remains for these kinds.

use super::native_read_sql::NativeReadStatement;

/// Native successor of the fixed CRM account attachment image read.
pub const CRM_RD_ATTACHMENT_ACCOUNT_IMAGE: &str = "crm_rd_attachment_account_image";
const SQL_ATTACHMENT_ACCOUNT_IMAGE: &str = r#"SELECT jsonb_build_object('account',to_jsonb(account),
  'contacts',(SELECT jsonb_agg(to_jsonb(contact) ORDER BY contact.id) FROM crm_contacts contact WHERE contact.account_id=account.id AND contact.company_id=account.company_id),
  'leads',(SELECT jsonb_agg(to_jsonb(lead) ORDER BY lead.id) FROM crm_leads lead WHERE lead.account_id=account.id AND lead.company_id=account.company_id),
  'native',(SELECT jsonb_agg(to_jsonb(native)) FROM (SELECT account.id,account.company_id,NULL::text branch_id,NULL::text department_id,account.created_by,jsonb_build_array(account.id,account.company_id,account.kind,account.created_by) witness FROM crm_accounts account LEFT JOIN (SELECT id,company_id,kind,status FROM finance_parties) customer ON customer.id=account.finance_party_id AND customer.company_id=account.company_id AND customer.kind='customer' WHERE account.finance_party_id IS NULL OR customer.id IS NOT NULL) native WHERE native.id=account.id AND native.company_id=account.company_id))::text image,
  account.finance_party_id customer_id,NULL::text quote_id,NULL::text sales_id,NULL::text reservation_id FROM crm_accounts account WHERE account.id=? AND account.company_id=?"#;
const READ_ATTACHMENT_ACCOUNT_IMAGE: NativeReadStatement = NativeReadStatement { kind: CRM_RD_ATTACHMENT_ACCOUNT_IMAGE, sql: SQL_ATTACHMENT_ACCOUNT_IMAGE, bind_count: 2 };

/// Native successor of the fixed CRM opportunity attachment image read.
pub const CRM_RD_ATTACHMENT_OPPORTUNITY_IMAGE: &str = "crm_rd_attachment_opportunity_image";
const SQL_ATTACHMENT_OPPORTUNITY_IMAGE: &str = r#"SELECT jsonb_build_object('opportunity',to_jsonb(opportunity),'lead',to_jsonb(lead),'account',to_jsonb(account),'contact',to_jsonb(contact),
  'guestLinks',(SELECT jsonb_agg(to_jsonb(link) ORDER BY link.id) FROM crm_guest_links link WHERE link.company_id=lead.company_id AND link.contact_id=lead.contact_id),
  'native',(SELECT jsonb_agg(to_jsonb(native)) FROM (SELECT lead.id,lead.company_id,lead.branch_id,lead.department_id,jsonb_build_object('lead',lead.witness,'opportunity',jsonb_build_array(opportunity.id,opportunity.lead_id,opportunity.customer_id,opportunity.currency,opportunity.quote_id,opportunity.sales_id,opportunity.reservation_id),'quote',to_jsonb(quote),'sale',to_jsonb(sale),'reservation',to_jsonb(reservation)) witness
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
 WHERE (opportunity.quote_id IS NULL OR quote.id IS NOT NULL) AND (opportunity.sales_id IS NULL OR sale.id IS NOT NULL) AND (opportunity.reservation_id IS NULL OR reservation.id IS NOT NULL)) native WHERE native.id=lead.id AND native.company_id=lead.company_id))::text image,
  opportunity.customer_id,opportunity.quote_id,opportunity.sales_id,opportunity.reservation_id FROM crm_opportunities opportunity JOIN crm_leads lead ON lead.id=opportunity.lead_id
  LEFT JOIN crm_accounts account ON account.id=lead.account_id AND account.company_id=lead.company_id
  LEFT JOIN crm_contacts contact ON contact.id=lead.contact_id AND contact.account_id=account.id AND contact.company_id=lead.company_id
  WHERE opportunity.id=? AND lead.company_id=?"#;
const READ_ATTACHMENT_OPPORTUNITY_IMAGE: NativeReadStatement = NativeReadStatement { kind: CRM_RD_ATTACHMENT_OPPORTUNITY_IMAGE, sql: SQL_ATTACHMENT_OPPORTUNITY_IMAGE, bind_count: 2 };

/// Native successor of the fixed CRM account attachment source witness read.
pub const CRM_RD_ATTACHMENT_ACCOUNT_SOURCE: &str = "crm_rd_attachment_account_source";
const SQL_ATTACHMENT_ACCOUNT_SOURCE: &str = r#"SELECT (SELECT jsonb_build_object('account',to_jsonb(account)-'version'-'updated_at','native',native.witness)::text
 FROM crm_accounts account JOIN (SELECT account.id,account.company_id,NULL::text branch_id,NULL::text department_id,account.created_by,jsonb_build_array(account.id,account.company_id,account.kind,account.created_by) witness FROM crm_accounts account LEFT JOIN (SELECT id,company_id,kind,status FROM finance_parties) customer ON customer.id=account.finance_party_id AND customer.company_id=account.company_id AND customer.kind='customer' WHERE account.finance_party_id IS NULL OR customer.id IS NOT NULL) native ON native.id=account.id AND native.company_id=account.company_id
 WHERE account.id=? AND account.company_id=? AND (?::text IS NULL OR account.created_by=? OR EXISTS(SELECT 1 FROM crm_leads lead WHERE lead.account_id=account.id AND lead.company_id=account.company_id AND lead.branch_id=? AND (?::text IS NULL OR lead.department_id=?)))) witness"#;
const READ_ATTACHMENT_ACCOUNT_SOURCE: NativeReadStatement = NativeReadStatement { kind: CRM_RD_ATTACHMENT_ACCOUNT_SOURCE, sql: SQL_ATTACHMENT_ACCOUNT_SOURCE, bind_count: 7 };

/// Native successor of the fixed CRM opportunity attachment source witness read.
pub const CRM_RD_ATTACHMENT_OPPORTUNITY_SOURCE: &str = "crm_rd_attachment_opportunity_source";
const SQL_ATTACHMENT_OPPORTUNITY_SOURCE: &str = r#"SELECT (SELECT jsonb_build_object('opportunity',to_jsonb(opportunity)-'version'-'updated_at','lead',to_jsonb(lead)-'version'-'updated_at','native',native.witness)::text
 FROM crm_opportunities opportunity JOIN crm_leads lead ON lead.id=opportunity.lead_id JOIN (SELECT lead.id,lead.company_id,lead.branch_id,lead.department_id,jsonb_build_object('lead',lead.witness,'opportunity',jsonb_build_array(opportunity.id,opportunity.lead_id,opportunity.customer_id,opportunity.currency,opportunity.quote_id,opportunity.sales_id,opportunity.reservation_id),'quote',to_jsonb(quote),'sale',to_jsonb(sale),'reservation',to_jsonb(reservation)) witness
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
 WHERE (opportunity.quote_id IS NULL OR quote.id IS NOT NULL) AND (opportunity.sales_id IS NULL OR sale.id IS NOT NULL) AND (opportunity.reservation_id IS NULL OR reservation.id IS NOT NULL)) native ON native.id=lead.id AND native.company_id=lead.company_id
 WHERE opportunity.id=? AND lead.company_id=? AND (?::text IS NULL OR lead.branch_id=?) AND (?::text IS NULL OR lead.department_id=?)) witness"#;
const READ_ATTACHMENT_OPPORTUNITY_SOURCE: NativeReadStatement = NativeReadStatement { kind: CRM_RD_ATTACHMENT_OPPORTUNITY_SOURCE, sql: SQL_ATTACHMENT_OPPORTUNITY_SOURCE, bind_count: 6 };

/// Native successor of the fixed CRM analytics property option read.
pub const CRM_RD_ANALYTICS_PROPERTY_OPTIONS: &str = "crm_rd_analytics_property_options";
const SQL_ANALYTICS_PROPERTY_OPTIONS: &str = r#"WITH report_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT property.id,property.name FROM pms_properties property CROSS JOIN report_clock WHERE property.company_id=? AND (?::text IS NULL OR property.branch_id=?)  ORDER BY property.name"#;
const READ_ANALYTICS_PROPERTY_OPTIONS: NativeReadStatement = NativeReadStatement { kind: CRM_RD_ANALYTICS_PROPERTY_OPTIONS, sql: SQL_ANALYTICS_PROPERTY_OPTIONS, bind_count: 3 };

/// Native successor of the scoped CRM analytics property option read.
pub const CRM_RD_ANALYTICS_PROPERTY_OPTIONS_SCOPED: &str = "crm_rd_analytics_property_options_scoped";
const SQL_ANALYTICS_PROPERTY_OPTIONS_SCOPED: &str = r#"WITH report_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT property.id,property.name FROM pms_properties property CROSS JOIN report_clock WHERE property.company_id=? AND (?::text IS NULL OR property.branch_id=?) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=property.company_id AND starts_at<=report_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=property.company_id AND retained_at<=report_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1))) AND EXISTS(SELECT 1 FROM (SELECT property.company_id,property.branch_id,?::text department_id) hotel_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=hotel_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'pms.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=hotel_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=hotel_scope.department_id))) ORDER BY property.name"#;
const READ_ANALYTICS_PROPERTY_OPTIONS_SCOPED: NativeReadStatement = NativeReadStatement { kind: CRM_RD_ANALYTICS_PROPERTY_OPTIONS_SCOPED, sql: SQL_ANALYTICS_PROPERTY_OPTIONS_SCOPED, bind_count: 7 };

/// Native successor of the fixed CRM native identity existence probe.
pub const CRM_RD_NATIVE_IDENTITY_EXISTS: &str = "crm_rd_native_identity_exists";
const SQL_NATIVE_IDENTITY_EXISTS: &str = r#"SELECT 1 FROM (SELECT id FROM crm_leads UNION ALL SELECT id FROM crm_lead_activities UNION ALL SELECT id FROM crm_opportunities UNION ALL SELECT id FROM crm_accounts UNION ALL SELECT id FROM crm_contacts UNION ALL SELECT id FROM crm_guest_links) actual WHERE id=?"#;
const READ_NATIVE_IDENTITY_EXISTS: NativeReadStatement = NativeReadStatement { kind: CRM_RD_NATIVE_IDENTITY_EXISTS, sql: SQL_NATIVE_IDENTITY_EXISTS, bind_count: 1 };

/// Allow-listed fixed reads owned by the CRM identity, record, attachment and
/// analytics workspaces. Callers supply only the positional values.
pub const READS: &[NativeReadStatement] = &[
    READ_ATTACHMENT_ACCOUNT_IMAGE,
    READ_ATTACHMENT_OPPORTUNITY_IMAGE,
    READ_ATTACHMENT_ACCOUNT_SOURCE,
    READ_ATTACHMENT_OPPORTUNITY_SOURCE,
    READ_ANALYTICS_PROPERTY_OPTIONS,
    READ_ANALYTICS_PROPERTY_OPTIONS_SCOPED,
    READ_NATIVE_IDENTITY_EXISTS,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_declare_matching_placeholder_counts_and_stay_ledger_free() {
        for read in READS {
            assert_eq!(read.sql.matches('?').count(), read.bind_count, "{}", read.kind);
            assert!(read.sql.to_ascii_uppercase().contains("SELECT"), "{}", read.kind);
            let upper = read.sql.to_ascii_uppercase();
            assert!(!upper.contains("INSERT"), "{}", read.kind);
            assert!(!upper.contains("UPDATE "), "{}", read.kind);
            assert!(!upper.contains("DELETE "), "{}", read.kind);
            assert!(!upper.contains("FOR UPDATE"), "{}", read.kind);
            assert!(!upper.contains("LOCK TABLE"), "{}", read.kind);
        }
    }

    #[test]
    fn duplicate_or_write_kinds_are_not_admitted() {
        let mut kinds = std::collections::BTreeSet::new();
        for read in READS {
            assert!(kinds.insert(read.kind), "{}", read.kind);
            assert!(crate::adapters::native_read_sql::read_statement(read.kind).is_some(), "{}", read.kind);
        }
        assert!(crate::adapters::native_read_sql::read_statement("crm_rd_not_registered").is_none());
    }

    #[test]
    fn small_fixed_literals_are_byte_identical() {
        assert_eq!(
            READ_NATIVE_IDENTITY_EXISTS.sql,
            "SELECT 1 FROM (SELECT id FROM crm_leads UNION ALL SELECT id FROM crm_lead_activities UNION ALL SELECT id FROM crm_opportunities UNION ALL SELECT id FROM crm_accounts UNION ALL SELECT id FROM crm_contacts UNION ALL SELECT id FROM crm_guest_links) actual WHERE id=?"
        );
        assert_eq!(READ_ANALYTICS_PROPERTY_OPTIONS.bind_count, 3);
        assert_eq!(READ_ANALYTICS_PROPERTY_OPTIONS_SCOPED.bind_count, 7);
        assert!(READ_ANALYTICS_PROPERTY_OPTIONS_SCOPED.sql.contains("hotel_scope"));
        assert!(!READ_ANALYTICS_PROPERTY_OPTIONS.sql.contains("hotel_scope"));
    }
}
