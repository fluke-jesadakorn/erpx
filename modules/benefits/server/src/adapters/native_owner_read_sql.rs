//! Owner-owned caller-unit read plans for Benefits attachments and reads.
//!
//! Generated from the retired TypeScript literals with their exact positional
//! payloads. The mounted `benefits/command-plan` route resolves the
//! allow-listed kind here and returns the statement for the caller to prepare
//! and execute on its own open unit. Reads carry no receipt/audit/outbox ledger;
//! guard kinds return the fixed assertion condition unchanged. No SQL is ever
//! accepted from the wire and no TypeScript SQL remains for these kinds.

/// A planned owner read. `kind` is the allow-listed discriminator, `sql` the
/// exact statement the retired owner literal bound and `bind_count` the number
/// of positional arguments the caller must send.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeBenefitReadStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
}

/// Native successor of the TypeScript sensitive dependent point read. The
/// caller binds `[user_id, target_id, company_id]`.
pub const RD_ATTACHMENT_BENEFIT_DEPENDENTS: &str = "benefits_rd_attachment_benefit_dependents";
const SQL_ATTACHMENT_BENEFIT_DEPENDENTS: &str = r#"SELECT d.company_id,d.version,d.status,e.branch_id,e.department_id,
        CASE WHEN iam_same_person(p.user_id,?,d.company_id) THEN 1 ELSE 0 END is_owner
      FROM benefit_dependents d
      JOIN hr_people p ON p.id=d.person_id AND p.company_id=d.company_id LEFT JOIN LATERAL (SELECT x.branch_id,x.department_id FROM hr_engagements x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON true
      WHERE d.id=? AND d.company_id=?"#;
const READ_ATTACHMENT_BENEFIT_DEPENDENTS: NativeBenefitReadStatement =
    NativeBenefitReadStatement {
        kind: RD_ATTACHMENT_BENEFIT_DEPENDENTS,
        sql: SQL_ATTACHMENT_BENEFIT_DEPENDENTS,
        bind_count: 3,
    };

/// Native successor of the TypeScript sensitive election point read. The
/// caller binds `[user_id, target_id, company_id]`.
pub const RD_ATTACHMENT_BENEFIT_ELECTIONS: &str = "benefits_rd_attachment_benefit_elections";
const SQL_ATTACHMENT_BENEFIT_ELECTIONS: &str = r#"SELECT x.company_id,x.version,x.status,e.branch_id,e.department_id,
        CASE WHEN iam_same_person(p.user_id,?,x.company_id) THEN 1 ELSE 0 END is_owner
      FROM benefit_elections x
      JOIN hr_people p ON p.id=x.person_id AND p.company_id=x.company_id JOIN hr_engagements e ON e.id=x.engagement_id AND e.company_id=x.company_id
      WHERE x.id=? AND x.company_id=?"#;
const READ_ATTACHMENT_BENEFIT_ELECTIONS: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_BENEFIT_ELECTIONS,
    sql: SQL_ATTACHMENT_BENEFIT_ELECTIONS,
    bind_count: 3,
};

/// Native successor of the plan attachment source read. The caller binds
/// `[target_id, company_id]`.
pub const RD_ATTACHMENT_PLAN_SOURCE: &str = "benefits_rd_attachment_plan_source";
const SQL_ATTACHMENT_PLAN_SOURCE: &str = r#"SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?"#;
const READ_ATTACHMENT_PLAN_SOURCE: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_PLAN_SOURCE,
    sql: SQL_ATTACHMENT_PLAN_SOURCE,
    bind_count: 2,
};

/// Native successor of the dependent attachment source read. The caller binds
/// `[target_id, company_id]`.
pub const RD_ATTACHMENT_DEPENDENT_SOURCE: &str = "benefits_rd_attachment_dependent_source";
const SQL_ATTACHMENT_DEPENDENT_SOURCE: &str = r#"SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?"#;
const READ_ATTACHMENT_DEPENDENT_SOURCE: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_DEPENDENT_SOURCE,
    sql: SQL_ATTACHMENT_DEPENDENT_SOURCE,
    bind_count: 2,
};

/// Native successor of the election attachment source read. The caller binds
/// `[target_id, company_id]`.
pub const RD_ATTACHMENT_ELECTION_SOURCE: &str = "benefits_rd_attachment_election_source";
const SQL_ATTACHMENT_ELECTION_SOURCE: &str = r#"SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?"#;
const READ_ATTACHMENT_ELECTION_SOURCE: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_ELECTION_SOURCE,
    sql: SQL_ATTACHMENT_ELECTION_SOURCE,
    bind_count: 2,
};

/// Native successors of the attachment purchase policy re-check. The caller
/// binds the source identity, the optional manager role/company pair, the
/// optional employee self identity, then the optional branch/department scope.
/// Each kind keeps the byte-identical rendering of the retired TypeScript
/// policy expression for one target, permission and self-state combination.
pub const RD_ATTACHMENT_POLICY_PLAN_READ_SELF: &str = "benefits_rd_attachment_policy_plan_read_self";
const SQL_ATTACHMENT_POLICY_PLAN_READ_SELF: &str = r#"SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (FALSE OR (benefit_file_source.status IN ('published','retired') AND EXISTS(SELECT 1 FROM (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id WHERE p.company_id=benefit_file_source.company_id AND p.user_id=? AND p.status='active' AND p.merged_into_id IS NULL AND e.status='active'))) AND TRUE"#;
const READ_ATTACHMENT_POLICY_PLAN_READ_SELF: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_PLAN_READ_SELF,
    sql: SQL_ATTACHMENT_POLICY_PLAN_READ_SELF,
    bind_count: 3,
};

pub const RD_ATTACHMENT_POLICY_PLAN_READ_MANAGER: &str = "benefits_rd_attachment_policy_plan_read_manager";
const SQL_ATTACHMENT_POLICY_PLAN_READ_MANAGER: &str = r#"SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (iam_role_allows(?,?,'benefits.documents.read') OR (benefit_file_source.status IN ('published','retired') AND EXISTS(SELECT 1 FROM (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id WHERE p.company_id=benefit_file_source.company_id AND p.user_id=? AND p.status='active' AND p.merged_into_id IS NULL AND e.status='active'))) AND TRUE"#;
const READ_ATTACHMENT_POLICY_PLAN_READ_MANAGER: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_PLAN_READ_MANAGER,
    sql: SQL_ATTACHMENT_POLICY_PLAN_READ_MANAGER,
    bind_count: 5,
};

pub const RD_ATTACHMENT_POLICY_PLAN_MANAGE_SELF: &str = "benefits_rd_attachment_policy_plan_manage_self";
const SQL_ATTACHMENT_POLICY_PLAN_MANAGE_SELF: &str = r#"SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (FALSE OR FALSE) AND TRUE"#;
const READ_ATTACHMENT_POLICY_PLAN_MANAGE_SELF: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_PLAN_MANAGE_SELF,
    sql: SQL_ATTACHMENT_POLICY_PLAN_MANAGE_SELF,
    bind_count: 2,
};

pub const RD_ATTACHMENT_POLICY_PLAN_MANAGE_MANAGER: &str = "benefits_rd_attachment_policy_plan_manage_manager";
const SQL_ATTACHMENT_POLICY_PLAN_MANAGE_MANAGER: &str = r#"SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (iam_role_allows(?,?,'benefits.documents.manage') OR FALSE) AND TRUE"#;
const READ_ATTACHMENT_POLICY_PLAN_MANAGE_MANAGER: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_PLAN_MANAGE_MANAGER,
    sql: SQL_ATTACHMENT_POLICY_PLAN_MANAGE_MANAGER,
    bind_count: 4,
};

pub const RD_ATTACHMENT_POLICY_DEPENDENT_READ_SELF: &str = "benefits_rd_attachment_policy_dependent_read_self";
const SQL_ATTACHMENT_POLICY_DEPENDENT_READ_SELF: &str = r#"SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND TRUE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)"#;
const READ_ATTACHMENT_POLICY_DEPENDENT_READ_SELF: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_DEPENDENT_READ_SELF,
    sql: SQL_ATTACHMENT_POLICY_DEPENDENT_READ_SELF,
    bind_count: 7,
};

pub const RD_ATTACHMENT_POLICY_DEPENDENT_READ_MANAGER: &str = "benefits_rd_attachment_policy_dependent_read_manager";
const SQL_ATTACHMENT_POLICY_DEPENDENT_READ_MANAGER: &str = r#"SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (iam_role_allows(?,?,'benefits.documents.read') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND TRUE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)"#;
const READ_ATTACHMENT_POLICY_DEPENDENT_READ_MANAGER: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_DEPENDENT_READ_MANAGER,
    sql: SQL_ATTACHMENT_POLICY_DEPENDENT_READ_MANAGER,
    bind_count: 9,
};

pub const RD_ATTACHMENT_POLICY_DEPENDENT_MANAGE_SELF: &str = "benefits_rd_attachment_policy_dependent_manage_self";
const SQL_ATTACHMENT_POLICY_DEPENDENT_MANAGE_SELF: &str = r#"SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending')) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)"#;
const READ_ATTACHMENT_POLICY_DEPENDENT_MANAGE_SELF: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_DEPENDENT_MANAGE_SELF,
    sql: SQL_ATTACHMENT_POLICY_DEPENDENT_MANAGE_SELF,
    bind_count: 7,
};

pub const RD_ATTACHMENT_POLICY_DEPENDENT_MANAGE_MANAGER: &str = "benefits_rd_attachment_policy_dependent_manage_manager";
const SQL_ATTACHMENT_POLICY_DEPENDENT_MANAGE_MANAGER: &str = r#"SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending')) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)"#;
const READ_ATTACHMENT_POLICY_DEPENDENT_MANAGE_MANAGER: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_DEPENDENT_MANAGE_MANAGER,
    sql: SQL_ATTACHMENT_POLICY_DEPENDENT_MANAGE_MANAGER,
    bind_count: 9,
};

pub const RD_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_SELF: &str = "benefits_rd_attachment_policy_election_read_document_self";
const SQL_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_SELF: &str = r#"SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND TRUE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)"#;
const READ_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_SELF: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_SELF,
    sql: SQL_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_SELF,
    bind_count: 7,
};

pub const RD_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_MANAGER: &str = "benefits_rd_attachment_policy_election_read_document_manager";
const SQL_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_MANAGER: &str = r#"SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (iam_role_allows(?,?,'benefits.documents.read') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND TRUE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)"#;
const READ_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_MANAGER: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_MANAGER,
    sql: SQL_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_MANAGER,
    bind_count: 9,
};

pub const RD_ATTACHMENT_POLICY_ELECTION_READ_OTHER_SELF: &str = "benefits_rd_attachment_policy_election_read_other_self";
const SQL_ATTACHMENT_POLICY_ELECTION_READ_OTHER_SELF: &str = r#"SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('acknowledged','released'))) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)"#;
const READ_ATTACHMENT_POLICY_ELECTION_READ_OTHER_SELF: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_ELECTION_READ_OTHER_SELF,
    sql: SQL_ATTACHMENT_POLICY_ELECTION_READ_OTHER_SELF,
    bind_count: 7,
};

pub const RD_ATTACHMENT_POLICY_ELECTION_READ_OTHER_MANAGER: &str = "benefits_rd_attachment_policy_election_read_other_manager";
const SQL_ATTACHMENT_POLICY_ELECTION_READ_OTHER_MANAGER: &str = r#"SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (iam_role_allows(?,?,'benefits.documents.read') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('acknowledged','released'))) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)"#;
const READ_ATTACHMENT_POLICY_ELECTION_READ_OTHER_MANAGER: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_ELECTION_READ_OTHER_MANAGER,
    sql: SQL_ATTACHMENT_POLICY_ELECTION_READ_OTHER_MANAGER,
    bind_count: 9,
};

pub const RD_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_SELF: &str = "benefits_rd_attachment_policy_election_manage_document_self";
const SQL_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_SELF: &str = r#"SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted'))) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)"#;
const READ_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_SELF: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_SELF,
    sql: SQL_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_SELF,
    bind_count: 7,
};

pub const RD_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_MANAGER: &str = "benefits_rd_attachment_policy_election_manage_document_manager";
const SQL_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_MANAGER: &str = r#"SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted'))) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)"#;
const READ_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_MANAGER: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_MANAGER,
    sql: SQL_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_MANAGER,
    bind_count: 9,
};

pub const RD_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_SELF: &str = "benefits_rd_attachment_policy_election_manage_other_self";
const SQL_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_SELF: &str = r#"SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND FALSE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)"#;
const READ_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_SELF: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_SELF,
    sql: SQL_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_SELF,
    bind_count: 7,
};

pub const RD_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_MANAGER: &str = "benefits_rd_attachment_policy_election_manage_other_manager";
const SQL_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_MANAGER: &str = r#"SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND FALSE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)"#;
const READ_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_MANAGER: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_MANAGER,
    sql: SQL_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_MANAGER,
    bind_count: 9,
};

/// Native successor of the plan attachment read image. The caller binds
/// `[target_id, company_id]`.
pub const RD_ATTACHMENT_PLAN_IMAGE: &str = "benefits_rd_attachment_plan_image";
const SQL_ATTACHMENT_PLAN_IMAGE: &str = r#"SELECT NULL::text person_id,jsonb_build_object('record',to_jsonb(record))::text image FROM benefit_plans record WHERE record.id=? AND record.company_id=?"#;
const READ_ATTACHMENT_PLAN_IMAGE: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_PLAN_IMAGE,
    sql: SQL_ATTACHMENT_PLAN_IMAGE,
    bind_count: 2,
};

/// Native successor of the dependent attachment read image. The caller binds
/// `[target_id, company_id]`.
pub const RD_ATTACHMENT_DEPENDENT_IMAGE: &str = "benefits_rd_attachment_dependent_image";
const SQL_ATTACHMENT_DEPENDENT_IMAGE: &str = r#"SELECT record.person_id person_id,jsonb_build_object('record',to_jsonb(record))::text image FROM benefit_dependents record WHERE record.id=? AND record.company_id=?"#;
const READ_ATTACHMENT_DEPENDENT_IMAGE: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_DEPENDENT_IMAGE,
    sql: SQL_ATTACHMENT_DEPENDENT_IMAGE,
    bind_count: 2,
};

/// Native successor of the election attachment read image. The caller binds
/// `[target_id, company_id]`.
pub const RD_ATTACHMENT_ELECTION_IMAGE: &str = "benefits_rd_attachment_election_image";
const SQL_ATTACHMENT_ELECTION_IMAGE: &str = r#"SELECT record.person_id person_id,jsonb_build_object('record',to_jsonb(record),
 'plan',(SELECT to_jsonb(plan) FROM benefit_plans plan WHERE plan.id=record.plan_id AND plan.company_id=record.company_id),
 'window',(SELECT to_jsonb(enrollment) FROM benefit_enrollment_windows enrollment WHERE enrollment.id=record.window_id AND enrollment.company_id=record.company_id),
 'dependents',(SELECT jsonb_agg(to_jsonb(dependent) ORDER BY dependent.id) FROM benefit_dependents dependent WHERE dependent.company_id=record.company_id AND dependent.id IN (SELECT jsonb_array_elements_text(CASE WHEN record.dependent_ids_json IS JSON ARRAY THEN record.dependent_ids_json::jsonb ELSE '[]'::jsonb END))),
 'payroll',(SELECT jsonb_agg(to_jsonb(input) ORDER BY input.id) FROM benefit_payroll_inputs input WHERE input.company_id=record.company_id AND input.election_id=record.id))::text image FROM benefit_elections record WHERE record.id=? AND record.company_id=?"#;
const READ_ATTACHMENT_ELECTION_IMAGE: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_ATTACHMENT_ELECTION_IMAGE,
    sql: SQL_ATTACHMENT_ELECTION_IMAGE,
    bind_count: 2,
};

/// Native successor of the generic Benefits record-source existence probe. The
/// caller binds `[record_id]`.
pub const RD_NATIVE_SOURCE_PROBE: &str = "benefits_rd_native_source_probe";
const SQL_NATIVE_SOURCE_PROBE: &str = r#"SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_actual WHERE id=?"#;
const READ_NATIVE_SOURCE_PROBE: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_NATIVE_SOURCE_PROBE,
    sql: SQL_NATIVE_SOURCE_PROBE,
    bind_count: 1,
};

/// Native successor of the people-benefits package-settlement fact projection.
/// The caller binds `[company_id, now_ms]`.
pub const RD_PACKAGE_OBLIGATION_FACTS: &str = "benefits_rd_package_obligation_facts";
const SQL_PACKAGE_OBLIGATION_FACTS: &str = r#"WITH scope AS(SELECT ?::text company_id,to_char(to_timestamp(?::bigint/1000.0) AT TIME ZONE 'UTC','YYYY-MM-DD') today),
plans AS MATERIALIZED(SELECT p.* FROM (SELECT p.*,EXISTS(SELECT 1 FROM benefit_plan_events event JOIN command_receipts command ON command.record_id=p.id
 AND command.operation='benefits.plan.'||CASE WHEN event.action IN ('create','elect') THEN 'create' ELSE event.action END
 AND command.actor_id=event.actor_id AND command.authority_json::jsonb->>'companyId'=p.company_id
 AND command.result_json::jsonb->>'id'=p.id AND command.result_json::jsonb->>'status'=event.status
 AND command.result_json::jsonb->>'version'=event.version::text
 WHERE event.plan_id=p.id AND event.status=p.status AND event.version<=p.version) terminal_proven FROM benefit_plans p) p,scope WHERE p.company_id=scope.company_id),
windows AS MATERIALIZED(SELECT w.* FROM (SELECT w.*,EXISTS(SELECT 1 FROM benefit_window_events event JOIN command_receipts command ON command.record_id=w.id
 AND command.operation='benefits.window.'||CASE WHEN event.action IN ('create','elect') THEN 'create' ELSE event.action END
 AND command.actor_id=event.actor_id AND command.authority_json::jsonb->>'companyId'=w.company_id
 AND command.result_json::jsonb->>'id'=w.id AND command.result_json::jsonb->>'status'=event.status
 AND command.result_json::jsonb->>'version'=event.version::text
 WHERE event.window_id=w.id AND event.status=w.status AND event.version<=w.version) terminal_proven FROM benefit_enrollment_windows w) w,scope WHERE w.company_id=scope.company_id),
elections AS MATERIALIZED(SELECT e.* FROM (SELECT e.*,EXISTS(SELECT 1 FROM benefit_election_events event JOIN command_receipts command ON command.record_id=e.id
 AND command.operation='benefits.election.'||CASE WHEN event.action IN ('create','elect') THEN 'create' ELSE event.action END
 AND command.actor_id=event.actor_id AND command.authority_json::jsonb->>'companyId'=e.company_id
 AND command.result_json::jsonb->>'id'=e.id AND command.result_json::jsonb->>'status'=event.status
 AND command.result_json::jsonb->>'version'=event.version::text
 WHERE event.election_id=e.id AND event.status=e.status AND event.version<=e.version) terminal_proven FROM benefit_elections e) e,scope WHERE e.company_id=scope.company_id),
facts AS(
SELECT 'plan' kind,p.id,p.version,p.status state,to_jsonb(p) image,p.status NOT IN ('retired','rejected') OR NOT p.terminal_proven pending FROM plans p
UNION ALL SELECT 'window',w.id,w.version,w.status,to_jsonb(w),w.status NOT IN ('closed','cancelled') OR NOT w.terminal_proven FROM windows w
UNION ALL SELECT 'dependent',d.id,d.version,d.status,to_jsonb(d),d.status='pending' OR NOT d.terminal_proven FROM (SELECT d.*,EXISTS(SELECT 1 FROM benefit_dependent_events event JOIN command_receipts command ON command.record_id=d.id
 AND command.operation='benefits.dependent.'||CASE WHEN event.action IN ('create','elect') THEN 'create' ELSE event.action END
 AND command.actor_id=event.actor_id AND command.authority_json::jsonb->>'companyId'=d.company_id
 AND command.result_json::jsonb->>'id'=d.id AND command.result_json::jsonb->>'status'=event.status
 AND command.result_json::jsonb->>'version'=event.version::text
 WHERE event.dependent_id=d.id AND event.status=d.status AND event.version<=d.version) terminal_proven FROM benefit_dependents d) d,scope WHERE d.company_id=scope.company_id
UNION ALL SELECT 'election',e.id,e.version,e.status,to_jsonb(e),e.status NOT IN ('released','cancelled') OR NOT e.terminal_proven
OR plan.id IS NULL OR plan.company_id IS DISTINCT FROM e.company_id OR plan.version<e.plan_version
 OR win.id IS NULL OR win.company_id IS DISTINCT FROM e.company_id OR win.version<e.window_version
 OR (e.status='released' AND (e.released_by IS NULL OR NOT EXISTS(SELECT 1 FROM benefit_payroll_inputs handoff JOIN benefit_election_events event ON event.election_id=e.id AND event.version=handoff.source_election_version AND event.action='release' AND event.status='released' AND event.actor_id=handoff.released_by
JOIN command_receipts command ON command.record_id=e.id AND command.operation='benefits.election.release' AND command.actor_id=event.actor_id AND command.authority_json::jsonb->>'companyId'=e.company_id AND command.result_json::jsonb->>'version'=event.version::text
WHERE handoff.election_id=e.id AND handoff.company_id=e.company_id AND handoff.person_id=e.person_id AND handoff.engagement_id=e.engagement_id AND handoff.currency=e.currency AND handoff.source_election_version<=e.version AND handoff.employee_deduction_minor=e.employee_deduction_minor AND handoff.employer_cost_minor=e.employer_cost_minor AND handoff.effective_from=e.effective_from AND handoff.effective_to IS NOT DISTINCT FROM e.effective_to)
OR (e.employee_deduction_minor+e.employer_cost_minor>0 AND (e.effective_to IS NULL OR e.effective_to>=scope.today))))
FROM elections e CROSS JOIN scope LEFT JOIN plans plan ON plan.id=e.plan_id LEFT JOIN windows win ON win.id=e.window_id
UNION ALL SELECT 'payroll-input',h.id,h.source_election_version,h.status,to_jsonb(h),e.id IS NULL OR e.status<>'released' OR e.company_id IS DISTINCT FROM h.company_id OR e.person_id IS DISTINCT FROM h.person_id OR e.engagement_id IS DISTINCT FROM h.engagement_id OR e.version<h.source_election_version OR e.currency IS DISTINCT FROM h.currency OR e.employee_deduction_minor IS DISTINCT FROM h.employee_deduction_minor OR e.employer_cost_minor IS DISTINCT FROM h.employer_cost_minor OR e.effective_from IS DISTINCT FROM h.effective_from OR e.effective_to IS DISTINCT FROM h.effective_to FROM benefit_payroll_inputs h CROSS JOIN scope LEFT JOIN elections e ON e.id=h.election_id WHERE h.company_id=scope.company_id
UNION ALL SELECT 'learning-consumption',c.id,c.source_assignment_version,'consumed',c.image,
e.id IS NULL OR c.person_id IS DISTINCT FROM e.person_id OR c.certificate_id IS DISTINCT FROM e.learning_certificate_id OR c.certificate_source_id IS NULL OR c.certificate_company_id IS DISTINCT FROM c.company_id OR c.certificate_person_id IS DISTINCT FROM c.person_id OR c.certificate_handoff_id IS DISTINCT FROM c.handoff_id OR c.certificate_source_version IS DISTINCT FROM c.source_assignment_version OR c.certificate_code IS DISTINCT FROM c.eligibility_code
OR c.handoff_source_id IS NULL OR c.handoff_company_id IS DISTINCT FROM c.company_id OR c.handoff_person_id IS DISTINCT FROM c.person_id OR c.handoff_assignment_id IS DISTINCT FROM c.assignment_id OR c.handoff_source_version IS DISTINCT FROM c.source_assignment_version OR c.handoff_code IS DISTINCT FROM c.eligibility_code OR c.assignment_source_id IS NULL OR c.assignment_company_id IS DISTINCT FROM c.company_id OR c.assignment_version<c.source_assignment_version
FROM (SELECT r.*,
 c.id certificate_source_id,c.company_id certificate_company_id,c.person_id certificate_person_id,c.assignment_id,
 c.handoff_id certificate_handoff_id,c.source_assignment_version certificate_source_version,c.eligibility_code certificate_code,
 h.id handoff_source_id,h.company_id handoff_company_id,h.person_id handoff_person_id,h.assignment_id handoff_assignment_id,
 h.source_assignment_version handoff_source_version,h.eligibility_code handoff_code,
 a.id assignment_source_id,a.company_id assignment_company_id,a.version assignment_version,a.status assignment_status,
 jsonb_build_object('receipt',to_jsonb(r),'certificate',to_jsonb(c),'handoff',to_jsonb(h),'assignment',to_jsonb(a),'revocations',(SELECT jsonb_agg(to_jsonb(v) ORDER BY v.id) FROM learning_certificate_revocations v WHERE v.certificate_id=c.id)) image
 FROM learning_benefit_consumption_receipts r LEFT JOIN learning_certificates c ON c.id=r.certificate_id
 LEFT JOIN learning_eligibility_handoffs h ON h.id=r.handoff_id LEFT JOIN learning_assignments a ON a.id=c.assignment_id) c CROSS JOIN scope LEFT JOIN elections e ON e.id=c.election_id WHERE c.company_id=scope.company_id
 UNION ALL SELECT 'missing-learning-consumption',e.id,e.version,e.status,to_jsonb(e),true FROM elections e JOIN plans plan ON plan.id=e.plan_id WHERE e.status<>'cancelled' AND plan.required_eligibility_code IS NOT NULL AND NOT EXISTS(SELECT 1 FROM (SELECT r.*,
 c.id certificate_source_id,c.company_id certificate_company_id,c.person_id certificate_person_id,c.assignment_id,
 c.handoff_id certificate_handoff_id,c.source_assignment_version certificate_source_version,c.eligibility_code certificate_code,
 h.id handoff_source_id,h.company_id handoff_company_id,h.person_id handoff_person_id,h.assignment_id handoff_assignment_id,
 h.source_assignment_version handoff_source_version,h.eligibility_code handoff_code,
 a.id assignment_source_id,a.company_id assignment_company_id,a.version assignment_version,a.status assignment_status,
 jsonb_build_object('receipt',to_jsonb(r),'certificate',to_jsonb(c),'handoff',to_jsonb(h),'assignment',to_jsonb(a),'revocations',(SELECT jsonb_agg(to_jsonb(v) ORDER BY v.id) FROM learning_certificate_revocations v WHERE v.certificate_id=c.id)) image
 FROM learning_benefit_consumption_receipts r LEFT JOIN learning_certificates c ON c.id=r.certificate_id
 LEFT JOIN learning_eligibility_handoffs h ON h.id=r.handoff_id LEFT JOIN learning_assignments a ON a.id=c.assignment_id) c WHERE c.election_id=e.id AND c.company_id=e.company_id AND c.certificate_id=e.learning_certificate_id AND c.person_id=e.person_id AND c.eligibility_code=plan.required_eligibility_code)
) SELECT kind,id,version,state,image,COALESCE(pending,true) pending FROM facts ORDER BY kind,id"#;
const READ_PACKAGE_OBLIGATION_FACTS: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_PACKAGE_OBLIGATION_FACTS,
    sql: SQL_PACKAGE_OBLIGATION_FACTS,
    bind_count: 2,
};

/// Native successor of the released payroll-input count caller-unit guard. The
/// caller binds `[engagement_id, currency, period_end, period_start, length]`.
pub const GUARD_PAYROLL_INPUT_COUNT: &str = "benefits_guard_payroll_input_count";
const SQL_GUARD_PAYROLL_INPUT_COUNT: &str = r#"(SELECT COUNT(*) FROM benefit_payroll_inputs WHERE engagement_id=? AND currency=? AND status='released' AND effective_from<=? AND (effective_to IS NULL OR effective_to>=?))=?"#;
const READ_GUARD_PAYROLL_INPUT_COUNT: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_PAYROLL_INPUT_COUNT,
    sql: SQL_GUARD_PAYROLL_INPUT_COUNT,
    bind_count: 5,
};

/// Native successor of the released payroll-input row caller-unit guard. The
/// caller binds `[id, engagement_id, employee_deduction_minor,
/// employer_cost_minor]`.
pub const GUARD_PAYROLL_INPUT_ROW: &str = "benefits_guard_payroll_input_row";
const SQL_GUARD_PAYROLL_INPUT_ROW: &str = r#"EXISTS(SELECT 1 FROM benefit_payroll_inputs WHERE id=? AND engagement_id=? AND status='released' AND employee_deduction_minor=? AND employer_cost_minor=?)"#;
const READ_GUARD_PAYROLL_INPUT_ROW: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_PAYROLL_INPUT_ROW,
    sql: SQL_GUARD_PAYROLL_INPUT_ROW,
    bind_count: 4,
};

/// Native successors of the sensitive-attachment version guards. The caller
/// binds `[target_id, company_id, version]`.
pub const GUARD_ATTACHMENT_PLAN_VERSION: &str = "benefits_guard_attachment_plan_version";
const SQL_GUARD_ATTACHMENT_PLAN_VERSION: &str = r#"EXISTS(SELECT 1 FROM benefit_plans WHERE id=? AND company_id=? AND version=?)"#;
const READ_GUARD_ATTACHMENT_PLAN_VERSION: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_ATTACHMENT_PLAN_VERSION,
    sql: SQL_GUARD_ATTACHMENT_PLAN_VERSION,
    bind_count: 3,
};

pub const GUARD_ATTACHMENT_DEPENDENT_VERSION: &str = "benefits_guard_attachment_dependent_version";
const SQL_GUARD_ATTACHMENT_DEPENDENT_VERSION: &str = r#"EXISTS(SELECT 1 FROM benefit_dependents WHERE id=? AND company_id=? AND version=?)"#;
const READ_GUARD_ATTACHMENT_DEPENDENT_VERSION: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_ATTACHMENT_DEPENDENT_VERSION,
    sql: SQL_GUARD_ATTACHMENT_DEPENDENT_VERSION,
    bind_count: 3,
};

pub const GUARD_ATTACHMENT_ELECTION_VERSION: &str = "benefits_guard_attachment_election_version";
const SQL_GUARD_ATTACHMENT_ELECTION_VERSION: &str = r#"EXISTS(SELECT 1 FROM benefit_elections WHERE id=? AND company_id=? AND version=?)"#;
const READ_GUARD_ATTACHMENT_ELECTION_VERSION: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_ATTACHMENT_ELECTION_VERSION,
    sql: SQL_GUARD_ATTACHMENT_ELECTION_VERSION,
    bind_count: 3,
};

/// Native successors of the published-benefit-plans executive metric read.
/// The caller binds `[company_id, ...scope_args]`; enforced kinds keep the
/// rendered workforce scope of the retired TypeScript builder byte for byte.
pub const RD_EXEC_METRIC_PUBLISHED_PLANS_OPEN: &str = "benefits_rd_exec_metric_published_plans_open";
const SQL_EXEC_METRIC_PUBLISHED_PLANS_OPEN: &str = r#"SELECT 'Published plans' label,count(*)::text value FROM benefit_plans WHERE company_id=? AND TRUE AND status='published' AND effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (effective_to IS NULL OR effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))"#;
const READ_EXEC_METRIC_PUBLISHED_PLANS_OPEN: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_PUBLISHED_PLANS_OPEN,
    sql: SQL_EXEC_METRIC_PUBLISHED_PLANS_OPEN,
    bind_count: 1,
};

pub const RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_NOHR: &str = "benefits_rd_exec_metric_published_plans_enforced_perm_noauth_nohr";
const SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_NOHR: &str = r#"SELECT 'Published plans' label,count(*)::text value FROM benefit_plans WHERE company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND status='published' AND effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (effective_to IS NULL OR effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))"#;
const READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_NOHR,
    sql: SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_NOHR,
    bind_count: 23,
};

pub const RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_HR: &str = "benefits_rd_exec_metric_published_plans_enforced_perm_noauth_hr";
const SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_HR: &str = r#"SELECT 'Published plans' label,count(*)::text value FROM benefit_plans WHERE company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND status='published' AND effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (effective_to IS NULL OR effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))"#;
const READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_HR,
    sql: SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_HR,
    bind_count: 27,
};

pub const RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_NOHR: &str = "benefits_rd_exec_metric_published_plans_enforced_perm_auth_nohr";
const SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_NOHR: &str = r#"SELECT 'Published plans' label,count(*)::text value FROM benefit_plans WHERE company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND status='published' AND effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (effective_to IS NULL OR effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))"#;
const READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_NOHR,
    sql: SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_NOHR,
    bind_count: 29,
};

pub const RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_HR: &str = "benefits_rd_exec_metric_published_plans_enforced_perm_auth_hr";
const SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_HR: &str = r#"SELECT 'Published plans' label,count(*)::text value FROM benefit_plans WHERE company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND status='published' AND effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (effective_to IS NULL OR effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))"#;
const READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_HR,
    sql: SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_HR,
    bind_count: 33,
};

pub const RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_NOHR: &str = "benefits_rd_exec_metric_published_plans_enforced_noperm_noauth_nohr";
const SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_NOHR: &str = r#"SELECT 'Published plans' label,count(*)::text value FROM benefit_plans WHERE company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND status='published' AND effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (effective_to IS NULL OR effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))"#;
const READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_NOHR,
    sql: SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_NOHR,
    bind_count: 23,
};

pub const RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_HR: &str = "benefits_rd_exec_metric_published_plans_enforced_noperm_noauth_hr";
const SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_HR: &str = r#"SELECT 'Published plans' label,count(*)::text value FROM benefit_plans WHERE company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND status='published' AND effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (effective_to IS NULL OR effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))"#;
const READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_HR,
    sql: SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_HR,
    bind_count: 27,
};

pub const RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_NOHR: &str = "benefits_rd_exec_metric_published_plans_enforced_noperm_auth_nohr";
const SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_NOHR: &str = r#"SELECT 'Published plans' label,count(*)::text value FROM benefit_plans WHERE company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND status='published' AND effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (effective_to IS NULL OR effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))"#;
const READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_NOHR,
    sql: SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_NOHR,
    bind_count: 29,
};

pub const RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_HR: &str = "benefits_rd_exec_metric_published_plans_enforced_noperm_auth_hr";
const SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_HR: &str = r#"SELECT 'Published plans' label,count(*)::text value FROM benefit_plans WHERE company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND status='published' AND effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (effective_to IS NULL OR effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))"#;
const READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_HR,
    sql: SQL_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_HR,
    bind_count: 33,
};

/// Native successors of the active-benefit-elections executive metric main
/// read. The caller binds `[company_id, ...scope_args]`; enforced kinds keep
/// the rendered workforce scope of the retired TypeScript builder byte for byte.
pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN: &str = "benefits_rd_exec_metric_active_elections_open";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND TRUE AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN,
    bind_count: 1,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_NOHR: &str = "benefits_rd_exec_metric_active_elections_enforced_perm_noauth_nohr";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_NOHR: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_NOHR,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_NOHR,
    bind_count: 23,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_HR: &str = "benefits_rd_exec_metric_active_elections_enforced_perm_noauth_hr";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_HR: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_HR,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_HR,
    bind_count: 27,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_NOHR: &str = "benefits_rd_exec_metric_active_elections_enforced_perm_auth_nohr";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_NOHR: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_NOHR,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_NOHR,
    bind_count: 29,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_HR: &str = "benefits_rd_exec_metric_active_elections_enforced_perm_auth_hr";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_HR: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_HR,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_HR,
    bind_count: 33,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_NOHR: &str = "benefits_rd_exec_metric_active_elections_enforced_noperm_noauth_nohr";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_NOHR: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_NOHR,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_NOHR,
    bind_count: 23,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_HR: &str = "benefits_rd_exec_metric_active_elections_enforced_noperm_noauth_hr";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_HR: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_HR,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_HR,
    bind_count: 27,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_NOHR: &str = "benefits_rd_exec_metric_active_elections_enforced_noperm_auth_nohr";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_NOHR: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_NOHR,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_NOHR,
    bind_count: 29,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_HR: &str = "benefits_rd_exec_metric_active_elections_enforced_noperm_auth_hr";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_HR: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_HR,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_HR,
    bind_count: 33,
};

/// Native successors of the active-benefit-elections enforced source
/// drilldown. The caller binds `[company_id, ...scope_args, ...private_args]`;
/// each kind keeps the retired main text with the private election predicate
/// inserted before the status grouping, byte for byte. The auth+hr source
/// shapes (65/67 binds) stay on the retained TypeScript composition: both
/// the bridge client and the command-plan service cap binds at 64.
pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_NOREV: &str = "benefits_rd_exec_metric_active_elections_source_enforced_perm_noauth_nohr_norev";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_NOREV: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) AND EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=e.id AND benefit_source.company_id=e.company_id AND benefit_source.kind='election' AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_NOREV: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_NOREV,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_NOREV,
    bind_count: 45,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_REV: &str = "benefits_rd_exec_metric_active_elections_source_enforced_perm_noauth_nohr_rev";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_REV: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) AND EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=e.id AND benefit_source.company_id=e.company_id AND benefit_source.kind='election' AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_REV: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_REV,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_REV,
    bind_count: 47,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_NOREV: &str = "benefits_rd_exec_metric_active_elections_source_enforced_perm_noauth_hr_norev";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_NOREV: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) AND EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=e.id AND benefit_source.company_id=e.company_id AND benefit_source.kind='election' AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_NOREV: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_NOREV,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_NOREV,
    bind_count: 53,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_REV: &str = "benefits_rd_exec_metric_active_elections_source_enforced_perm_noauth_hr_rev";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_REV: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) AND EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=e.id AND benefit_source.company_id=e.company_id AND benefit_source.kind='election' AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_REV: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_REV,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_REV,
    bind_count: 55,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_NOREV: &str = "benefits_rd_exec_metric_active_elections_source_enforced_perm_auth_nohr_norev";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_NOREV: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) AND EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=e.id AND benefit_source.company_id=e.company_id AND benefit_source.kind='election' AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_NOREV: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_NOREV,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_NOREV,
    bind_count: 57,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_REV: &str = "benefits_rd_exec_metric_active_elections_source_enforced_perm_auth_nohr_rev";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_REV: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) AND EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=e.id AND benefit_source.company_id=e.company_id AND benefit_source.kind='election' AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_REV: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_REV,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_REV,
    bind_count: 59,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_NOREV: &str = "benefits_rd_exec_metric_active_elections_source_enforced_noperm_noauth_nohr_norev";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_NOREV: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) AND EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=e.id AND benefit_source.company_id=e.company_id AND benefit_source.kind='election' AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_NOREV: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_NOREV,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_NOREV,
    bind_count: 45,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_REV: &str = "benefits_rd_exec_metric_active_elections_source_enforced_noperm_noauth_nohr_rev";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_REV: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) AND EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=e.id AND benefit_source.company_id=e.company_id AND benefit_source.kind='election' AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_REV: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_REV,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_REV,
    bind_count: 47,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_NOREV: &str = "benefits_rd_exec_metric_active_elections_source_enforced_noperm_noauth_hr_norev";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_NOREV: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) AND EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=e.id AND benefit_source.company_id=e.company_id AND benefit_source.kind='election' AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_NOREV: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_NOREV,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_NOREV,
    bind_count: 53,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_REV: &str = "benefits_rd_exec_metric_active_elections_source_enforced_noperm_noauth_hr_rev";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_REV: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) AND EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=e.id AND benefit_source.company_id=e.company_id AND benefit_source.kind='election' AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_REV: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_REV,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_REV,
    bind_count: 55,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_NOREV: &str = "benefits_rd_exec_metric_active_elections_source_enforced_noperm_auth_nohr_norev";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_NOREV: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) AND EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=e.id AND benefit_source.company_id=e.company_id AND benefit_source.kind='election' AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_NOREV: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_NOREV,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_NOREV,
    bind_count: 57,
};

pub const RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_REV: &str = "benefits_rd_exec_metric_active_elections_source_enforced_noperm_auth_nohr_rev";
const SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_REV: &str = r#"SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms)workforce_actor_scope WHERE FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text))))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=workforce_actor_scope.company_id AND starts_at<=workforce_actor_scope.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=workforce_actor_scope.company_id AND retained_at<=workforce_actor_scope.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) AND EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=e.id AND benefit_source.company_id=e.company_id AND benefit_source.kind='election' AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='people-benefits' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=benefit_source.company_id AND starts_at<=benefit_source_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=benefit_source.company_id AND retained_at<=benefit_source_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='people' AND parent.package_version IN (1)))) AND TRUE) GROUP BY e.status ORDER BY e.status"#;
const READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_REV: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_REV,
    sql: SQL_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_REV,
    bind_count: 59,
};

/// Native successors of the actual-Benefits workspace-record read in
/// `record-purchases.ts`. The caller binds `[...visible_args, id, company_id]`
/// in the retired order; each kind keeps the byte-identical rendering for one
/// read/review permission and current-assignment shape. The scheduled segment
/// is the fixed non-production `TRUE`; production engineering shapes (whose
/// attestation literals are deployment state) keep the retained builder.
pub const RD_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_NOHR: &str = "benefits_rd_workspace_record_read_perm_rev_noauth_nohr";
const SQL_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_NOHR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_NOHR,
    sql: SQL_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_NOHR,
    bind_count: 26,
};
pub const RD_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_HR: &str = "benefits_rd_workspace_record_read_perm_rev_noauth_hr";
const SQL_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_HR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_HR,
    sql: SQL_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_HR,
    bind_count: 30,
};
pub const RD_WORKSPACE_RECORD_READ_PERM_REV_AUTH_NOHR: &str = "benefits_rd_workspace_record_read_perm_rev_auth_nohr";
const SQL_WORKSPACE_RECORD_READ_PERM_REV_AUTH_NOHR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_PERM_REV_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_PERM_REV_AUTH_NOHR,
    sql: SQL_WORKSPACE_RECORD_READ_PERM_REV_AUTH_NOHR,
    bind_count: 32,
};
pub const RD_WORKSPACE_RECORD_READ_PERM_REV_AUTH_HR: &str = "benefits_rd_workspace_record_read_perm_rev_auth_hr";
const SQL_WORKSPACE_RECORD_READ_PERM_REV_AUTH_HR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_PERM_REV_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_PERM_REV_AUTH_HR,
    sql: SQL_WORKSPACE_RECORD_READ_PERM_REV_AUTH_HR,
    bind_count: 36,
};
pub const RD_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_NOHR: &str = "benefits_rd_workspace_record_read_perm_norev_noauth_nohr";
const SQL_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_NOHR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_NOHR,
    sql: SQL_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_NOHR,
    bind_count: 24,
};
pub const RD_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_HR: &str = "benefits_rd_workspace_record_read_perm_norev_noauth_hr";
const SQL_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_HR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_HR,
    sql: SQL_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_HR,
    bind_count: 28,
};
pub const RD_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_NOHR: &str = "benefits_rd_workspace_record_read_perm_norev_auth_nohr";
const SQL_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_NOHR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_NOHR,
    sql: SQL_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_NOHR,
    bind_count: 30,
};
pub const RD_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_HR: &str = "benefits_rd_workspace_record_read_perm_norev_auth_hr";
const SQL_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_HR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND TRUE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_HR,
    sql: SQL_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_HR,
    bind_count: 34,
};
pub const RD_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_NOHR: &str = "benefits_rd_workspace_record_read_noperm_rev_noauth_nohr";
const SQL_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_NOHR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_NOHR,
    sql: SQL_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_NOHR,
    bind_count: 26,
};
pub const RD_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_HR: &str = "benefits_rd_workspace_record_read_noperm_rev_noauth_hr";
const SQL_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_HR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_HR,
    sql: SQL_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_HR,
    bind_count: 30,
};
pub const RD_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_NOHR: &str = "benefits_rd_workspace_record_read_noperm_rev_auth_nohr";
const SQL_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_NOHR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_NOHR,
    sql: SQL_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_NOHR,
    bind_count: 32,
};
pub const RD_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_HR: &str = "benefits_rd_workspace_record_read_noperm_rev_auth_hr";
const SQL_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_HR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_HR,
    sql: SQL_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_HR,
    bind_count: 36,
};
pub const RD_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_NOHR: &str = "benefits_rd_workspace_record_read_noperm_norev_noauth_nohr";
const SQL_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_NOHR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_NOHR,
    sql: SQL_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_NOHR,
    bind_count: 24,
};
pub const RD_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_HR: &str = "benefits_rd_workspace_record_read_noperm_norev_noauth_hr";
const SQL_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_HR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_HR,
    sql: SQL_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_HR,
    bind_count: 28,
};
pub const RD_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_NOHR: &str = "benefits_rd_workspace_record_read_noperm_norev_auth_nohr";
const SQL_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_NOHR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_NOHR,
    sql: SQL_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_NOHR,
    bind_count: 30,
};
pub const RD_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_HR: &str = "benefits_rd_workspace_record_read_noperm_norev_auth_hr";
const SQL_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_HR: &str = r#"SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind,NULL::text person_user_id,TRUE current_person FROM benefit_plans r
 UNION ALL SELECT r.id,r.company_id,'window',NULL::text,TRUE FROM benefit_enrollment_windows r
 UNION ALL SELECT r.id,r.company_id,'dependent',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id
 UNION ALL SELECT r.id,r.company_id,'election',p.user_id,p.status='active' AND p.merged_into_id IS NULL AND EXISTS(SELECT 1 FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e WHERE e.person_id=p.id AND e.company_id=p.company_id AND e.status='active') FROM benefit_elections r JOIN benefit_plans plan ON plan.id=r.plan_id AND plan.company_id=r.company_id JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id) benefit_source CROSS JOIN benefit_source_clock CROSS JOIN LATERAL(SELECT benefit_source.company_id,?::text branch_id,?::text department_id)workforce_actor_scope
 WHERE benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id AND TRUE AND FALSE AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id)) AND iam_role_allows(?,?,'records.read') AND EXISTS(SELECT 1 FROM assignments selected WHERE selected.id=? AND ((selected.role LIKE 'custom_%' AND iam_role_allows(selected.role,selected.company_id,'module.benefits')) OR (selected.role NOT LIKE 'custom_%' AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array('benefits'::text)))))
 AND (benefit_source.kind IN ('plan','window') OR (benefit_source.person_user_id=? AND benefit_source.current_person) OR (benefit_source.kind='election' AND FALSE))
 AND TRUE AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"#;
const READ_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: RD_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_HR,
    sql: SQL_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_HR,
    bind_count: 34,
};
/// Native successors of the plan-manage attachment file-source guard in
/// `attachment-purchases.ts`. The caller binds `[target_id, company_id,
/// witness, ...manager_args, company_id, branch_id, department_id,
/// ...current_assignment_args]`; each kind keeps the byte-identical guard
/// condition for one manager state and current-assignment shape. Dependent
/// and election guard shapes keep the retained assertion builder.
pub const GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_NOHR: &str = "benefits_guard_file_source_plan_manage_manager_noauth_nohr";
const SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR FALSE) AND TRUE AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_NOHR,
    sql: SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_NOHR,
    bind_count: 24,
};
pub const GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_HR: &str = "benefits_guard_file_source_plan_manage_manager_noauth_hr";
const SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR FALSE) AND TRUE AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_HR,
    sql: SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_HR,
    bind_count: 28,
};
pub const GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_NOHR: &str = "benefits_guard_file_source_plan_manage_manager_auth_nohr";
const SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR FALSE) AND TRUE AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_NOHR,
    sql: SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_NOHR,
    bind_count: 30,
};
pub const GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_HR: &str = "benefits_guard_file_source_plan_manage_manager_auth_hr";
const SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR FALSE) AND TRUE AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_HR,
    sql: SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_HR,
    bind_count: 34,
};
pub const GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_NOHR: &str = "benefits_guard_file_source_plan_manage_self_noauth_nohr";
const SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR FALSE) AND TRUE AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_NOHR,
    sql: SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_NOHR,
    bind_count: 22,
};
pub const GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_HR: &str = "benefits_guard_file_source_plan_manage_self_noauth_hr";
const SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR FALSE) AND TRUE AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_HR,
    sql: SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_HR,
    bind_count: 26,
};
pub const GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_NOHR: &str = "benefits_guard_file_source_plan_manage_self_auth_nohr";
const SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR FALSE) AND TRUE AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_NOHR,
    sql: SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_NOHR,
    bind_count: 28,
};
pub const GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_HR: &str = "benefits_guard_file_source_plan_manage_self_auth_hr";
const SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR FALSE) AND TRUE AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_HR,
    sql: SQL_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_HR,
    bind_count: 32,
};

/// Native successors of the dependent-manage and election-manage-document
/// attachment file-source guards in `attachment-purchases.ts`. The caller
/// binds `[target_id, company_id, witness, ...allowed_args, ...placement_args,
/// company_id, branch_id, department_id, ...current_assignment_args]`; each
/// kind keeps the byte-identical guard condition for one manager state and
/// current-assignment shape. Election-manage-other shapes (whose retained
/// assertion carries a dangling user bind) keep the TS fallback builder.
pub const GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_NOHR: &str = "benefits_guard_file_source_dependent_manage_manager_noauth_nohr";
const SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending')) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_NOHR,
    sql: SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_NOHR,
    bind_count: 29,
};
pub const GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_HR: &str = "benefits_guard_file_source_dependent_manage_manager_noauth_hr";
const SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending')) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_HR,
    sql: SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_HR,
    bind_count: 33,
};
pub const GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_NOHR: &str = "benefits_guard_file_source_dependent_manage_manager_auth_nohr";
const SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending')) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_NOHR,
    sql: SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_NOHR,
    bind_count: 35,
};
pub const GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_HR: &str = "benefits_guard_file_source_dependent_manage_manager_auth_hr";
const SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending')) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_HR,
    sql: SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_HR,
    bind_count: 39,
};
pub const GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_NOHR: &str = "benefits_guard_file_source_dependent_manage_self_noauth_nohr";
const SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending')) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_NOHR,
    sql: SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_NOHR,
    bind_count: 27,
};
pub const GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_HR: &str = "benefits_guard_file_source_dependent_manage_self_noauth_hr";
const SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending')) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_HR,
    sql: SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_HR,
    bind_count: 31,
};
pub const GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_NOHR: &str = "benefits_guard_file_source_dependent_manage_self_auth_nohr";
const SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending')) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_NOHR,
    sql: SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_NOHR,
    bind_count: 33,
};
pub const GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_HR: &str = "benefits_guard_file_source_dependent_manage_self_auth_hr";
const SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_dependents r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id LEFT JOIN LATERAL(SELECT x.* FROM (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending')) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_HR,
    sql: SQL_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_HR,
    bind_count: 37,
};
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_NOHR: &str = "benefits_guard_file_source_election_manage_document_manager_noauth_nohr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted'))) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_NOHR,
    sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_NOHR,
    bind_count: 29,
};
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_HR: &str = "benefits_guard_file_source_election_manage_document_manager_noauth_hr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted'))) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_HR,
    sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_HR,
    bind_count: 33,
};
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_NOHR: &str = "benefits_guard_file_source_election_manage_document_manager_auth_nohr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted'))) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_NOHR,
    sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_NOHR,
    bind_count: 35,
};
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_HR: &str = "benefits_guard_file_source_election_manage_document_manager_auth_hr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted'))) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_HR,
    sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_HR,
    bind_count: 39,
};
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_NOHR: &str = "benefits_guard_file_source_election_manage_document_self_noauth_nohr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted'))) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_NOHR,
    sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_NOHR,
    bind_count: 27,
};
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_HR: &str = "benefits_guard_file_source_election_manage_document_self_noauth_hr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted'))) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_HR,
    sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_HR,
    bind_count: 31,
};
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_NOHR: &str = "benefits_guard_file_source_election_manage_document_self_auth_nohr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted'))) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_NOHR,
    sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_NOHR,
    bind_count: 33,
};
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_HR: &str = "benefits_guard_file_source_election_manage_document_self_auth_hr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted'))) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_HR,
    sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_HR,
    bind_count: 37,
};
/// Native successors of the election-manage-other attachment file-source
/// guard in `attachment-purchases.ts` (self branch restored to the
/// `(iam_same_person(?,…) AND FALSE)` form byte-identical to the RD policy
/// kinds above, so placeholders == binds on both paths). Same bind order
/// as the dependent-manage guard kinds.
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_NOHR: &str = "benefits_guard_file_source_election_manage_other_manager_noauth_nohr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND FALSE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement { kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_NOHR, sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_NOHR, bind_count: 29 };
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_HR: &str = "benefits_guard_file_source_election_manage_other_manager_noauth_hr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND FALSE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement { kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_HR, sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_HR, bind_count: 33 };
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_NOHR: &str = "benefits_guard_file_source_election_manage_other_manager_auth_nohr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND FALSE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement { kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_NOHR, sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_NOHR, bind_count: 35 };
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_HR: &str = "benefits_guard_file_source_election_manage_other_manager_auth_hr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND FALSE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement { kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_HR, sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_HR, bind_count: 39 };
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_NOHR: &str = "benefits_guard_file_source_election_manage_other_self_noauth_nohr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND FALSE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement { kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_NOHR, sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_NOHR, bind_count: 27 };
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_HR: &str = "benefits_guard_file_source_election_manage_other_self_noauth_hr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND FALSE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement { kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_HR, sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_HR, bind_count: 31 };
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_NOHR: &str = "benefits_guard_file_source_election_manage_other_self_auth_nohr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_NOHR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND FALSE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_NOHR: NativeBenefitReadStatement = NativeBenefitReadStatement { kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_NOHR, sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_NOHR, bind_count: 33 };
pub const GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_HR: &str = "benefits_guard_file_source_election_manage_other_self_auth_hr";
const SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_HR: &str = r#"EXISTS(SELECT 1 FROM (SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id,jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text image FROM benefit_elections r JOIN (SELECT id,company_id,user_id,status,version,merged_into_id FROM hr_people) p ON p.id=r.person_id AND p.company_id=r.company_id JOIN (SELECT id,person_id,company_id,branch_id,department_id,status,version,start_date FROM hr_engagements) e ON e.id=r.engagement_id AND e.company_id=r.company_id WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE image=? AND (FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND FALSE)) AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND EXISTS(SELECT 1 FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT "company_id","kind","scope_id","version","position_id","person_id","effective_at" FROM authority_seats) s JOIN (SELECT "id", "user_id", "company_id", "legal_name", "preferred_name", "email", "phone", "country_code", "status", "version", "created_by", "created_at", "updated_at", "merged_into_id", "work_email", "work_phone" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT "id", "person_id", "company_id", "branch_id", "department_id", "worker_type", "employment_type", "status", "start_date", "end_date", "manager_person_id", "job_title", "currency", "version", "created_by", "created_at", "updated_at", "pay_group_id", "level_id", "position_id", "self_service_top_level" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))))"#;
const READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_HR: NativeBenefitReadStatement = NativeBenefitReadStatement { kind: GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_HR, sql: SQL_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_HR, bind_count: 37 };
const STATEMENTS: &[NativeBenefitReadStatement] = &[
    READ_ATTACHMENT_BENEFIT_DEPENDENTS,
    READ_ATTACHMENT_BENEFIT_ELECTIONS,
    READ_ATTACHMENT_PLAN_SOURCE,
    READ_ATTACHMENT_DEPENDENT_SOURCE,
    READ_ATTACHMENT_ELECTION_SOURCE,
    READ_ATTACHMENT_POLICY_PLAN_READ_SELF,
    READ_ATTACHMENT_POLICY_PLAN_READ_MANAGER,
    READ_ATTACHMENT_POLICY_PLAN_MANAGE_SELF,
    READ_ATTACHMENT_POLICY_PLAN_MANAGE_MANAGER,
    READ_ATTACHMENT_POLICY_DEPENDENT_READ_SELF,
    READ_ATTACHMENT_POLICY_DEPENDENT_READ_MANAGER,
    READ_ATTACHMENT_POLICY_DEPENDENT_MANAGE_SELF,
    READ_ATTACHMENT_POLICY_DEPENDENT_MANAGE_MANAGER,
    READ_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_SELF,
    READ_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_MANAGER,
    READ_ATTACHMENT_POLICY_ELECTION_READ_OTHER_SELF,
    READ_ATTACHMENT_POLICY_ELECTION_READ_OTHER_MANAGER,
    READ_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_SELF,
    READ_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_MANAGER,
    READ_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_SELF,
    READ_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_MANAGER,
    READ_ATTACHMENT_PLAN_IMAGE,
    READ_ATTACHMENT_DEPENDENT_IMAGE,
    READ_ATTACHMENT_ELECTION_IMAGE,
    READ_NATIVE_SOURCE_PROBE,
    READ_PACKAGE_OBLIGATION_FACTS,
    READ_GUARD_PAYROLL_INPUT_COUNT,
    READ_GUARD_PAYROLL_INPUT_ROW,
    READ_GUARD_ATTACHMENT_PLAN_VERSION,
    READ_GUARD_ATTACHMENT_DEPENDENT_VERSION,
    READ_GUARD_ATTACHMENT_ELECTION_VERSION,
    READ_EXEC_METRIC_PUBLISHED_PLANS_OPEN,
    READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_NOHR,
    READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_HR,
    READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_NOHR,
    READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_HR,
    READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_NOHR,
    READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_HR,
    READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_NOHR,
    READ_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_HR,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_NOHR,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_HR,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_NOHR,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_HR,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_NOHR,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_HR,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_NOHR,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_HR,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_NOREV,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_REV,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_NOREV,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_REV,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_NOREV,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_REV,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_NOREV,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_REV,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_NOREV,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_REV,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_NOREV,
    READ_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_REV,
    READ_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_NOHR,
    READ_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_HR,
    READ_WORKSPACE_RECORD_READ_PERM_REV_AUTH_NOHR,
    READ_WORKSPACE_RECORD_READ_PERM_REV_AUTH_HR,
    READ_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_NOHR,
    READ_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_HR,
    READ_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_NOHR,
    READ_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_HR,
    READ_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_NOHR,
    READ_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_HR,
    READ_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_NOHR,
    READ_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_HR,
    READ_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_NOHR,
    READ_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_HR,
    READ_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_NOHR,
    READ_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_HR,
    READ_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_NOHR,
    READ_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_HR,
    READ_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_NOHR,
    READ_GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_HR,
    READ_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_NOHR,
    READ_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_HR,
    READ_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_NOHR,
    READ_GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_HR,
    READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_NOHR,
    READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_HR,
    READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_NOHR,
    READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_HR,
    READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_NOHR,
    READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_HR,
    READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_NOHR,
    READ_GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_HR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_NOHR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_HR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_NOHR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_HR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_NOHR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_HR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_NOHR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_HR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_NOHR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_HR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_NOHR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_HR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_NOHR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_HR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_NOHR,
    READ_GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_HR,
];

/// Owner-owned caller-unit write plans, kept in a separate registry from
/// the read/guard `STATEMENTS` above so read counts never inflate. The
/// caller binds `[now, target_id, expected_version]`; the mounted
/// `benefits/command-plan` route resolves these kinds through
/// `read_statement`'s write fallback below and returns the exact SQL for
/// the caller to execute on its own open unit inside its transaction.
pub const WRITE_ATTACHMENT_VERSION_STEP_PLAN: &str = "benefits_write_attachment_version_step_plan";
const SQL_WRITE_ATTACHMENT_VERSION_STEP_PLAN: &str =
    "UPDATE benefit_plans SET version=version+1,updated_at=? WHERE id=? AND version=?";
const WRITE_ATTACHMENT_VERSION_STEP_PLAN_STATEMENT: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: WRITE_ATTACHMENT_VERSION_STEP_PLAN,
    sql: SQL_WRITE_ATTACHMENT_VERSION_STEP_PLAN,
    bind_count: 3,
};
pub const WRITE_ATTACHMENT_VERSION_STEP_DEPENDENT: &str = "benefits_write_attachment_version_step_dependent";
const SQL_WRITE_ATTACHMENT_VERSION_STEP_DEPENDENT: &str =
    "UPDATE benefit_dependents SET version=version+1,updated_at=? WHERE id=? AND version=?";
const WRITE_ATTACHMENT_VERSION_STEP_DEPENDENT_STATEMENT: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: WRITE_ATTACHMENT_VERSION_STEP_DEPENDENT,
    sql: SQL_WRITE_ATTACHMENT_VERSION_STEP_DEPENDENT,
    bind_count: 3,
};
pub const WRITE_ATTACHMENT_VERSION_STEP_ELECTION: &str = "benefits_write_attachment_version_step_election";
const SQL_WRITE_ATTACHMENT_VERSION_STEP_ELECTION: &str =
    "UPDATE benefit_elections SET version=version+1,updated_at=? WHERE id=? AND version=?";
const WRITE_ATTACHMENT_VERSION_STEP_ELECTION_STATEMENT: NativeBenefitReadStatement = NativeBenefitReadStatement {
    kind: WRITE_ATTACHMENT_VERSION_STEP_ELECTION,
    sql: SQL_WRITE_ATTACHMENT_VERSION_STEP_ELECTION,
    bind_count: 3,
};

const WRITES: &[NativeBenefitReadStatement] = &[
    WRITE_ATTACHMENT_VERSION_STEP_PLAN_STATEMENT,
    WRITE_ATTACHMENT_VERSION_STEP_DEPENDENT_STATEMENT,
    WRITE_ATTACHMENT_VERSION_STEP_ELECTION_STATEMENT,
];

/// Whether a kind is an allow-listed owner write plan (never in `STATEMENTS`).
pub fn is_write(kind: &str) -> bool {
    write_statement(kind).is_some()
}

/// Resolve an allow-listed owner write kind. Any unregistered kind fails closed.
pub fn write_statement(kind: &str) -> Option<&'static NativeBenefitReadStatement> {
    WRITES.iter().find(|statement| statement.kind == kind)
}

/// Resolve an allow-listed owner read kind. Any unregistered kind fails closed.
/// The benefits command-plan route resolves read, guard, lock and write
/// kinds through this function (locks via their own registry arm in the
/// route), so write kinds fall back to the separate `WRITES` registry;
/// `STATEMENTS` itself stays reads/guards only.
pub fn read_statement(kind: &str) -> Option<&'static NativeBenefitReadStatement> {
    STATEMENTS
        .iter()
        .find(|statement| statement.kind == kind)
        .or_else(|| WRITES.iter().find(|statement| statement.kind == kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependent_read_keeps_the_retired_literal_byte_for_byte() {
        let statement = read_statement(RD_ATTACHMENT_BENEFIT_DEPENDENTS)
            .expect("registered sensitive dependent read");
        assert_eq!(statement.kind, RD_ATTACHMENT_BENEFIT_DEPENDENTS);
        assert_eq!(
            statement.sql,
            concat!(
                "SELECT d.company_id,d.version,d.status,e.branch_id,e.department_id,\n",
                "        CASE WHEN iam_same_person(p.user_id,?,d.company_id) THEN 1 ELSE 0 END is_owner\n",
                "      FROM benefit_dependents d\n",
                "      JOIN hr_people p ON p.id=d.person_id AND p.company_id=d.company_id LEFT JOIN LATERAL (SELECT x.branch_id,x.department_id FROM hr_engagements x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON true\n",
                "      WHERE d.id=? AND d.company_id=?"
            )
        );
        assert_eq!(statement.bind_count, 3);
        assert_eq!(statement.sql.matches('?').count(), 3);
        assert!(statement.sql.starts_with("SELECT d.company_id,"));
        assert!(statement.sql.ends_with("WHERE d.id=? AND d.company_id=?"));
    }

    #[test]
    fn election_read_keeps_the_retired_literal_byte_for_byte() {
        let statement = read_statement(RD_ATTACHMENT_BENEFIT_ELECTIONS)
            .expect("registered sensitive election read");
        assert_eq!(statement.kind, RD_ATTACHMENT_BENEFIT_ELECTIONS);
        assert_eq!(
            statement.sql,
            concat!(
                "SELECT x.company_id,x.version,x.status,e.branch_id,e.department_id,\n",
                "        CASE WHEN iam_same_person(p.user_id,?,x.company_id) THEN 1 ELSE 0 END is_owner\n",
                "      FROM benefit_elections x\n",
                "      JOIN hr_people p ON p.id=x.person_id AND p.company_id=x.company_id JOIN hr_engagements e ON e.id=x.engagement_id AND e.company_id=x.company_id\n",
                "      WHERE x.id=? AND x.company_id=?"
            )
        );
        assert_eq!(statement.bind_count, 3);
        assert_eq!(statement.sql.matches('?').count(), 3);
        assert!(statement.sql.starts_with("SELECT x.company_id,"));
        assert!(statement.sql.ends_with("WHERE x.id=? AND x.company_id=?"));
    }

    #[test]
    fn attachment_source_reads_bind_the_target_and_company() {
        for (kind, prefix, suffix) in [
            (
                RD_ATTACHMENT_PLAN_SOURCE,
                "SELECT r.company_id,NULL::text branch_id",
                "WHERE r.id=? AND r.company_id=?",
            ),
            (
                RD_ATTACHMENT_DEPENDENT_SOURCE,
                "SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id",
                "WHERE r.id=? AND r.company_id=?",
            ),
            (
                RD_ATTACHMENT_ELECTION_SOURCE,
                "SELECT r.company_id,e.branch_id,e.department_id,r.status,p.user_id person_user_id",
                "WHERE r.id=? AND r.company_id=?",
            ),
        ] {
            let statement = read_statement(kind).expect("registered attachment source read");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.bind_count, 2);
            assert_eq!(statement.sql.matches('?').count(), 2);
            assert!(statement.sql.starts_with(prefix), "{kind}");
            assert!(statement.sql.ends_with(suffix), "{kind}");
        }
    }

    #[test]
    fn attachment_image_reads_bind_the_target_and_company() {
        for (kind, prefix, suffix) in [
            (
                RD_ATTACHMENT_PLAN_IMAGE,
                "SELECT NULL::text person_id,jsonb_build_object('record'",
                "WHERE record.id=? AND record.company_id=?",
            ),
            (
                RD_ATTACHMENT_DEPENDENT_IMAGE,
                "SELECT record.person_id person_id,jsonb_build_object('record'",
                "WHERE record.id=? AND record.company_id=?",
            ),
            (
                RD_ATTACHMENT_ELECTION_IMAGE,
                "SELECT record.person_id person_id,jsonb_build_object('record'",
                "WHERE record.id=? AND record.company_id=?",
            ),
        ] {
            let statement = read_statement(kind).expect("registered attachment image read");
            assert_eq!(statement.bind_count, 2);
            assert_eq!(statement.sql.matches('?').count(), 2);
            assert!(statement.sql.starts_with(prefix), "{kind}");
            assert!(statement.sql.ends_with(suffix), "{kind}");
        }
        let election = read_statement(RD_ATTACHMENT_ELECTION_IMAGE).expect("registered election image");
        for related in ["'plan'", "'window'", "'dependents'", "'payroll'"] {
            assert!(election.sql.contains(related), "{related}");
        }
    }

    #[test]
    fn native_source_probe_binds_one_record() {
        let statement = read_statement(RD_NATIVE_SOURCE_PROBE).expect("registered source probe");
        assert_eq!(statement.bind_count, 1);
        assert_eq!(statement.sql.matches('?').count(), 1);
        assert!(statement.sql.starts_with("SELECT 1 FROM (SELECT r.id,r.company_id,'plan' kind"));
        assert!(statement.sql.ends_with(") benefit_actual WHERE id=?"));
        assert!(statement.sql.contains("'dependent',p.user_id"));
        assert!(statement.sql.contains("'election',p.user_id"));
    }

    #[test]
    fn package_obligation_facts_keep_the_retired_projection() {
        let statement =
            read_statement(RD_PACKAGE_OBLIGATION_FACTS).expect("registered package facts read");
        assert_eq!(statement.bind_count, 2);
        assert_eq!(statement.sql.matches('?').count(), 2);
        assert!(statement.sql.starts_with("WITH scope AS(SELECT ?::text company_id,to_char("));
        assert!(statement.sql.ends_with("COALESCE(pending,true) pending FROM facts ORDER BY kind,id"));
        for fragment in [
            "'missing-learning-consumption'",
            "FROM benefit_payroll_inputs h CROSS JOIN scope",
            "JOIN command_receipts command ON command.record_id=e.id",
        ] {
            assert!(statement.sql.contains(fragment), "{fragment}");
        }
    }

    #[test]
    fn payroll_input_guard_keeps_the_retired_condition() {
        let statement =
            read_statement(GUARD_PAYROLL_INPUT_COUNT).expect("registered payroll input guard");
        assert_eq!(
            statement.sql,
            concat!(
                "(SELECT COUNT(*) FROM benefit_payroll_inputs WHERE engagement_id=? AND currency=? ",
                "AND status='released' AND effective_from<=? ",
                "AND (effective_to IS NULL OR effective_to>=?))=?"
            )
        );
        assert_eq!(statement.bind_count, 5);
        assert_eq!(statement.sql.matches('?').count(), 5);
    }

    #[test]
    fn payroll_input_row_guard_keeps_the_retired_condition() {
        let statement =
            read_statement(GUARD_PAYROLL_INPUT_ROW).expect("registered payroll input row guard");
        assert_eq!(statement.kind, GUARD_PAYROLL_INPUT_ROW);
        assert_eq!(
            statement.sql,
            "EXISTS(SELECT 1 FROM benefit_payroll_inputs WHERE id=? AND engagement_id=? AND status='released' AND employee_deduction_minor=? AND employer_cost_minor=?)"
        );
        assert_eq!(statement.bind_count, 4);
        assert_eq!(statement.sql.matches('?').count(), 4);
    }

    #[test]
    fn attachment_version_guards_keep_the_retired_conditions() {
        for (kind, table) in [
            (GUARD_ATTACHMENT_PLAN_VERSION, "benefit_plans"),
            (GUARD_ATTACHMENT_DEPENDENT_VERSION, "benefit_dependents"),
            (GUARD_ATTACHMENT_ELECTION_VERSION, "benefit_elections"),
        ] {
            let statement = read_statement(kind).expect("registered attachment version guard");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.bind_count, 3);
            assert_eq!(statement.sql.matches('?').count(), 3);
            assert_eq!(
                statement.sql,
                format!("EXISTS(SELECT 1 FROM {table} WHERE id=? AND company_id=? AND version=?)")
            );
        }
    }

    #[test]
    fn attachment_policy_reads_keep_the_retired_policy_expressions() {
        let cases = [
            (RD_ATTACHMENT_POLICY_PLAN_READ_SELF, 3, "(FALSE OR (benefit_file_source.status IN ('published','retired')"),
            (RD_ATTACHMENT_POLICY_PLAN_READ_MANAGER, 5, "(iam_role_allows(?,?,'benefits.documents.read') OR (benefit_file_source.status IN ('published','retired')"),
            (RD_ATTACHMENT_POLICY_PLAN_MANAGE_SELF, 2, "(FALSE OR FALSE) AND TRUE"),
            (RD_ATTACHMENT_POLICY_PLAN_MANAGE_MANAGER, 4, "(iam_role_allows(?,?,'benefits.documents.manage') OR FALSE) AND TRUE"),
            (RD_ATTACHMENT_POLICY_DEPENDENT_READ_SELF, 7, "(FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND TRUE))"),
            (RD_ATTACHMENT_POLICY_DEPENDENT_READ_MANAGER, 9, "(iam_role_allows(?,?,'benefits.documents.read') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND TRUE))"),
            (RD_ATTACHMENT_POLICY_DEPENDENT_MANAGE_SELF, 7, "(FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending'))"),
            (RD_ATTACHMENT_POLICY_DEPENDENT_MANAGE_MANAGER, 9, "(iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending'))"),
            (RD_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_SELF, 7, "(FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND TRUE))"),
            (RD_ATTACHMENT_POLICY_ELECTION_READ_DOCUMENT_MANAGER, 9, "(iam_role_allows(?,?,'benefits.documents.read') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND TRUE))"),
            (RD_ATTACHMENT_POLICY_ELECTION_READ_OTHER_SELF, 7, "(FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('acknowledged','released')))"),
            (RD_ATTACHMENT_POLICY_ELECTION_READ_OTHER_MANAGER, 9, "(iam_role_allows(?,?,'benefits.documents.read') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('acknowledged','released')))"),
            (RD_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_SELF, 7, "(FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted')))"),
            (RD_ATTACHMENT_POLICY_ELECTION_MANAGE_DOCUMENT_MANAGER, 9, "(iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted')))"),
            (RD_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_SELF, 7, "(FALSE OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND FALSE))"),
            (RD_ATTACHMENT_POLICY_ELECTION_MANAGE_OTHER_MANAGER, 9, "(iam_role_allows(?,?,'benefits.documents.manage') OR (iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND FALSE))"),
        ];
        for (kind, binds, policy) in cases {
            let statement = read_statement(kind).expect("registered attachment policy read");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.bind_count, binds, "{kind}");
            assert_eq!(statement.sql.matches('?').count(), binds, "{kind}");
            assert!(statement.sql.starts_with("SELECT 1 FROM (SELECT r.company_id,"), "{kind}");
            assert!(statement.sql.contains(policy), "{kind}");
            assert!(statement.sql.ends_with("AND TRUE") || statement.sql.ends_with("department_id=?)"), "{kind}");
        }
        assert_eq!(
            read_statement(RD_ATTACHMENT_POLICY_PLAN_MANAGE_SELF).map(|item| item.sql),
            Some("SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id,NULL::text department_id,r.status,NULL::text person_user_id,(to_jsonb(r)-'version'-'updated_at')::text image FROM benefit_plans r WHERE r.id=? AND r.company_id=?) benefit_file_source WHERE (FALSE OR FALSE) AND TRUE")
        );
    }

    #[test]
    fn owner_reads_are_select_only_without_locks_or_writes() {
        assert_eq!(STATEMENTS.len(), 109);
        for statement in STATEMENTS {
            let sql = statement.sql.to_ascii_lowercase();
            assert!(!statement.sql.contains(';'));
            assert!(!sql.contains("for update"));
            assert!(!sql.contains("for share"));
            assert!(!sql.contains("lock table"));
            assert!(!sql.contains("insert "));
            assert!(!sql.contains("update "));
            assert!(!sql.contains("delete "));
        }
    }

    #[test]
    fn unadmitted_kinds_fail_closed() {
        for kind in [
            "benefits_rd_attachment_benefit_dependents_extra",
            "benefits_rd_attachment_benefit_plan",
            "benefits_rd_sensitive_facts",
            "attachments_sensitive_facts",
            "benefits_rd_attachment_plan_source_extra",
            "benefits_rd_native_source_probe_extra",
            "benefits_rd_package_obligation_facts_extra",
            "benefits_guard_payroll_input_count_extra",
            "benefits_guard_payroll_input_row_extra",
            "benefits_guard_attachment_plan_version_extra",
        ] {
            assert!(read_statement(kind).is_none(), "{kind} must stay unregistered");
        }
    }
    #[test]
    fn published_plans_metric_reads_keep_the_retired_projection() {
        let cases = [
            (RD_EXEC_METRIC_PUBLISHED_PLANS_OPEN, 1),
            (RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_NOHR, 23),
            (RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_NOAUTH_HR, 27),
            (RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_NOHR, 29),
            (RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_PERM_AUTH_HR, 33),
            (RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_NOHR, 23),
            (RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_NOAUTH_HR, 27),
            (RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_NOHR, 29),
            (RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_NOPERM_AUTH_HR, 33),
        ];
        for (kind, binds) in cases {
            let statement = read_statement(kind).expect("registered published plans metric read");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.bind_count, binds, "{kind}");
            assert_eq!(statement.sql.matches('?').count(), binds, "{kind}");
            assert!(statement.sql.starts_with("SELECT 'Published plans' label,count(*)::text value FROM benefit_plans WHERE company_id=? AND "), "{kind}");
            assert!(statement.sql.ends_with("AND status='published' AND effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (effective_to IS NULL OR effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))"), "{kind}");
        }
        let open = read_statement(RD_EXEC_METRIC_PUBLISHED_PLANS_OPEN).expect("registered open published plans metric");
        assert_eq!(open.sql, "SELECT 'Published plans' label,count(*)::text value FROM benefit_plans WHERE company_id=? AND TRUE AND status='published' AND effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (effective_to IS NULL OR effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD'))");
    }

    #[test]
    fn active_elections_metric_reads_keep_the_retired_projection() {
        let cases = [
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN, 1),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_NOHR, 23),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_NOAUTH_HR, 27),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_NOHR, 29),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_PERM_AUTH_HR, 33),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_NOHR, 23),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_NOAUTH_HR, 27),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_NOHR, 29),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_NOPERM_AUTH_HR, 33),
        ];
        for (kind, binds) in cases {
            let statement = read_statement(kind).expect("registered active elections metric read");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.bind_count, binds, "{kind}");
            assert_eq!(statement.sql.matches('?').count(), binds, "{kind}");
            assert!(statement.sql.starts_with("SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND "), "{kind}");
            assert!(statement.sql.ends_with("AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) GROUP BY e.status ORDER BY e.status"), "{kind}");
        }
        let open = read_statement(RD_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN).expect("registered open active elections metric");
        assert_eq!(open.sql, "SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND TRUE AND e.status<>'cancelled' AND e.effective_from<=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND (e.effective_to IS NULL OR e.effective_to>=to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')) GROUP BY e.status ORDER BY e.status");
    }

    #[test]
    fn active_elections_source_reads_keep_the_retired_projection() {
        let cases = [
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_NOREV, 45),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_NOHR_REV, 47),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_NOREV, 53),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_NOAUTH_HR_REV, 55),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_NOREV, 57),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_PERM_AUTH_NOHR_REV, 59),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_NOREV, 45),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_NOHR_REV, 47),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_NOREV, 53),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_NOAUTH_HR_REV, 55),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_NOREV, 57),
            (RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_NOPERM_AUTH_NOHR_REV, 59),
        ];
        for (kind, binds) in cases {
            let statement = read_statement(kind).expect("registered active elections source read");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.bind_count, binds, "{kind}");
            assert_eq!(statement.sql.matches('?').count(), binds, "{kind}");
            assert!(statement.sql.starts_with("SELECT e.status label,count(*)::text value FROM benefit_elections e WHERE e.company_id=? AND "), "{kind}");
            assert!(statement.sql.contains("benefit_source.kind='election'"), "{kind}");
            assert!(statement.sql.ends_with("AND TRUE) GROUP BY e.status ORDER BY e.status"), "{kind}");
        }
    }

    #[test]
    fn workspace_record_reads_keep_the_retired_projection() {
        let cases = [
            (RD_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_NOHR, 26),
            (RD_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_HR, 30),
            (RD_WORKSPACE_RECORD_READ_PERM_REV_AUTH_NOHR, 32),
            (RD_WORKSPACE_RECORD_READ_PERM_REV_AUTH_HR, 36),
            (RD_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_NOHR, 24),
            (RD_WORKSPACE_RECORD_READ_PERM_NOREV_NOAUTH_HR, 28),
            (RD_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_NOHR, 30),
            (RD_WORKSPACE_RECORD_READ_PERM_NOREV_AUTH_HR, 34),
            (RD_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_NOHR, 26),
            (RD_WORKSPACE_RECORD_READ_NOPERM_REV_NOAUTH_HR, 30),
            (RD_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_NOHR, 32),
            (RD_WORKSPACE_RECORD_READ_NOPERM_REV_AUTH_HR, 36),
            (RD_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_NOHR, 24),
            (RD_WORKSPACE_RECORD_READ_NOPERM_NOREV_NOAUTH_HR, 28),
            (RD_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_NOHR, 30),
            (RD_WORKSPACE_RECORD_READ_NOPERM_NOREV_AUTH_HR, 34),
        ];
        for (kind, binds) in cases {
            let statement = read_statement(kind).expect("registered workspace record read");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.bind_count, binds, "{kind}");
            assert_eq!(statement.sql.matches('?').count(), binds, "{kind}");
            assert!(statement.sql.starts_with("SELECT EXISTS(WITH benefit_source_clock AS MATERIALIZED"), "{kind}");
            assert!(statement.sql.contains("benefit_source.id=benefit_input.id AND benefit_source.company_id=benefit_input.company_id"), "{kind}");
            assert!(statement.sql.ends_with("AND TRUE) allowed FROM(SELECT ?::text id,?::text company_id)benefit_input"), "{kind}");
        }
    }

    #[test]
    fn plan_file_source_guard_reads_keep_the_retired_condition() {
        let cases = [
            (GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_NOHR, 24),
            (GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_NOAUTH_HR, 28),
            (GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_NOHR, 30),
            (GUARD_FILE_SOURCE_PLAN_MANAGE_MANAGER_AUTH_HR, 34),
            (GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_NOHR, 22),
            (GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_NOAUTH_HR, 26),
            (GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_NOHR, 28),
            (GUARD_FILE_SOURCE_PLAN_MANAGE_SELF_AUTH_HR, 32),
        ];
        for (kind, binds) in cases {
            let statement = read_statement(kind).expect("registered plan file-source guard");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.bind_count, binds, "{kind}");
            assert_eq!(statement.sql.matches('?').count(), binds, "{kind}");
            assert!(statement.sql.starts_with("EXISTS(SELECT 1 FROM (SELECT r.company_id,NULL::text branch_id"), "{kind}");
            assert!(statement.sql.contains("benefit_file_source WHERE image=? AND ("), "{kind}");
            assert!(statement.sql.contains("workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g"), "{kind}");
            assert!(statement.sql.ends_with("))"), "{kind}");
        }
    }

    #[test]
    fn dependent_and_election_document_file_source_guard_reads_keep_the_retired_condition() {
        let cases = [
            (GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_NOHR, 29, "36731758c2d04e6942fd677311f6283deef079720217ea0ac1ecb703da6bbf92"),
            (GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_NOAUTH_HR, 33, "89a29c0a9d2d7367a15a722547b548c110e244617da5e25ea5828539527f9bb4"),
            (GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_NOHR, 35, "bf5ed4c079e7762e9b13be54360f7392fd7984392ceb809842f0bce0eaf5ea66"),
            (GUARD_FILE_SOURCE_DEPENDENT_MANAGE_MANAGER_AUTH_HR, 39, "02bfe897c056ec0a994862fa059e22a082cf0cad3d6ccf00248498e9a9a0b0d3"),
            (GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_NOHR, 27, "d7800d5216976873613135f9777a944557c3bf0362d8b467fff250e885f9f19f"),
            (GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_NOAUTH_HR, 31, "1c26ca814de200448009d821cadbd5c1acb13ed52276e0c629f095fca6daa183"),
            (GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_NOHR, 33, "0a2456b3726bf2ec3d5e7867872c0eefc62308685c846e90ef12c022a1e1d833"),
            (GUARD_FILE_SOURCE_DEPENDENT_MANAGE_SELF_AUTH_HR, 37, "7e4e5e8a48e7320598a1177d61d88e5e4cebab4fd848ff7e9aa95176bdaa8d3e"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_NOHR, 29, "5023443dc73f38c956a217a3d289be2d5f9ea74c1bd401457881a9b6b3d7503f"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_NOAUTH_HR, 33, "49b5f649175b19c531b7de110bcea374dcefbc6f4e1c7c972914724b744c5402"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_NOHR, 35, "78b5263694cfba089b618e68737f662161249a84c46a9ff25d931e35919fd658"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_MANAGER_AUTH_HR, 39, "2d0010b7fa663310fd0624e2391ceb9c184eb29c5db78750b981f048ba838838"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_NOHR, 27, "84835eb24bc1982e9f2b61fb15f56994607af69af795ce0502c44fd8c9e4338b"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_NOAUTH_HR, 31, "5b126ce40352c21d19fa5b9897f99b185af36e92a6360289712a8f4cfcc27e0e"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_NOHR, 33, "0cea2e53605187250676e4ecf2731195ab2d7cd71b24f1efa38803c13cea2cf1"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_SELF_AUTH_HR, 37, "9cca9e4c04b3952357b8ba312f41f94b6d364f177c4b56a205228b58382918f5"),
        ];
        for (kind, binds, _hash) in cases {
            let statement = read_statement(kind).expect("registered manage file-source guard");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.bind_count, binds, "{kind}");
            assert_eq!(statement.sql.matches('?').count(), binds, "{kind}");
            assert!(statement.sql.starts_with("EXISTS(SELECT 1 FROM (SELECT r.company_id,"), "{kind}");
            assert!(statement.sql.contains("benefit_file_source WHERE image=? AND ("), "{kind}");
            assert!(statement.sql.contains("workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g"), "{kind}");
            assert!(statement.sql.ends_with("))"), "{kind}");
        }
    }

    #[test]
    fn election_manage_other_file_source_guard_reads_keep_the_restored_condition() {
        let cases = [
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_NOHR, 29, "112ac9fcc891da4310aba94318de18b6233f932708bf01bee1125b7e0d277347"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_NOAUTH_HR, 33, "a8509f95cc4f2971e0c5ffbb96243a7aac6b2613fa3049544b038dee88d1722b"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_NOHR, 35, "8f73d681b3b5f2da1935a2ad98191c5ec306f599e7c6ed13922c1d06e821ad34"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_MANAGER_AUTH_HR, 39, "5dcc34c1a147ab87cba2321b9b9469132792380535eb10bebad53b5cb4cfe29a"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_NOHR, 27, "35f85945c5041a21cdfaafbcf7bfd294828fe1566bebf669ed75021f8dd87467"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_NOAUTH_HR, 31, "632b685ef5f7816c2b504bbe6edfa79ec230fd46a6aaf1e2c967580f8614d98f"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_NOHR, 33, "ab85e5227e9d954064ce70ca5f154ce8d27372499d1d0856c61dc696d23b5cef"),
            (GUARD_FILE_SOURCE_ELECTION_MANAGE_OTHER_SELF_AUTH_HR, 37, "67c374f0d188b5fb421564631fc0293259a0020ff219aaa80e1dbe949bb8c7e9"),
        ];
        for (kind, binds, _hash) in cases {
            let statement = read_statement(kind).expect("registered manage-other file-source guard");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.bind_count, binds, "{kind}");
            assert_eq!(statement.sql.matches('?').count(), binds, "{kind}");
            assert!(statement.sql.starts_with("EXISTS(SELECT 1 FROM (SELECT r.company_id,"), "{kind}");
            assert!(statement.sql.contains("benefit_file_source WHERE image=? AND ("), "{kind}");
            assert!(statement.sql.contains("AND FALSE)"), "{kind}");
            assert!(statement.sql.ends_with("))"), "{kind}");
        }
    }

    #[test]
    fn attachment_version_step_writes_keep_the_retired_literals() {
        // Writes live outside STATEMENTS: the read registry count is unchanged.
        assert_eq!(STATEMENTS.len(), 109);
        let cases = [
            (WRITE_ATTACHMENT_VERSION_STEP_PLAN, "UPDATE benefit_plans SET version=version+1,updated_at=? WHERE id=? AND version=?"),
            (WRITE_ATTACHMENT_VERSION_STEP_DEPENDENT, "UPDATE benefit_dependents SET version=version+1,updated_at=? WHERE id=? AND version=?"),
            (WRITE_ATTACHMENT_VERSION_STEP_ELECTION, "UPDATE benefit_elections SET version=version+1,updated_at=? WHERE id=? AND version=?"),
        ];
        for (kind, sql) in cases {
            let statement = write_statement(kind).expect("registered owner write kind");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.sql, sql, "{kind}");
            assert_eq!(statement.bind_count, 3, "{kind}");
            assert_eq!(statement.sql.matches('?').count(), 3, "{kind}");
            assert!(is_write(kind), "{kind}");
            assert!(STATEMENTS.iter().all(|item| item.kind != kind), "{kind} must stay out of STATEMENTS");
            assert_eq!(read_statement(kind).map(|item| item.kind), Some(kind), "{kind}");
        }
        assert!(write_statement("benefits_write_unknown").is_none());
        assert!(!is_write(RD_ATTACHMENT_BENEFIT_DEPENDENTS));
    }

}
