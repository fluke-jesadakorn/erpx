//! Pure Files policy for the legal-item attachment target.
//!
//! Rust port of the `legal_item` branch in the TypeScript dispatcher
//! `application/attachments/policy.ts`: the branch delegates the
//! whole access decision to the Legal owner (`legalAccess(actor, id,
//! permission)` — permission, selected-work visibility, enabled and
//! editor gates) and only projects the returned row onto the Files
//! scope. This layer therefore contains no permission or scope
//! denial of its own: owner denials arrive unchanged through the
//! application port (see `crate::application::legal_item_policy`)
//! and keep their exact codes/messages. The only pure decisions here
//! are the permission selection (`legal.read` / `legal.edit`) and the
//! scope projection (branch/department echo with TypeScript
//! truthiness, exact version). No owner SQL lives in this module.
//!
//! The actor facts are the caller's current selected work context,
//! supplied by composition from the retained assignment after the
//! current-actor freshness recheck. They are never request claims.

/// Attachment operation, mirroring the TypeScript `AttachmentOperation`
/// union. Every non-`read` operation follows the TypeScript write branch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    Read,
    Write,
    Bind,
    Publish,
    Withdraw,
    Revoke,
    RevokeHistory,
}

impl Operation {
    pub fn is_read(self) -> bool {
        matches!(self, Self::Read)
    }

    /// Wire spelling used by the TypeScript policy surface.
    pub fn from_wire(value: &str) -> Option<Self> {
        match value {
            "read" => Some(Self::Read),
            "write" => Some(Self::Write),
            "bind" => Some(Self::Bind),
            "publish" => Some(Self::Publish),
            "withdraw" => Some(Self::Withdraw),
            "revoke" => Some(Self::Revoke),
            "revoke-history" => Some(Self::RevokeHistory),
            _ => None,
        }
    }
}

/// The single target type this branch routes. Any other target type
/// is not handled here and the caller falls through to the next
/// branch (TypeScript returns `null` from the internal policies and
/// never enters this branch).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LegalItemTargetKind {
    LegalItem,
}

impl LegalItemTargetKind {
    /// Registered Files target type spelling.
    pub fn target_type(self) -> &'static str {
        "legal_item"
    }
}

/// Pure target routing for the legal branch. Purpose-independent:
/// both registered purposes (`legal_document`,
/// `legal_portal_submission`) reach this branch the same way; the
/// caller has already validated the registered Files policy entry.
pub fn target_kind(target_type: &str) -> Option<LegalItemTargetKind> {
    match target_type {
        "legal_item" => Some(LegalItemTargetKind::LegalItem),
        _ => None,
    }
}

/// Current selected-work actor facts the owner access read binds.
/// `branch_id` / `department_id` are the selected work scope passed
/// verbatim into the visibility predicates; `role` selects the
/// `legal_requester` own-request visibility variant; `permissions`
/// is the current effective list composition hands the owner port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalItemActor {
    pub user_id: String,
    pub company_id: String,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    pub role: String,
    pub permissions: Vec<String>,
}

impl LegalItemActor {
    /// Current effective permission check (TypeScript `hasPermission`).
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.iter().any(|value| value == permission)
    }
}

/// The permission handed to the owner access read (TypeScript
/// `operation === "read" ? "legal.read" : "legal.edit"`).
pub fn legal_item_required_permission(read: bool) -> &'static str {
    if read { "legal.read" } else { "legal.edit" }
}

/// Owner target row projected to the facts the branch reads
/// (TypeScript `legalAccess` result row, `Omit<LegalItem, "data">`):
/// the visibility-proven Company/Branch/Department and version. The
/// port returns this row only after the full owner access decision
/// held; every owner denial is an `Err` from the port instead, so
/// there is no missing-row case in this layer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalItemFacts {
    pub company_id: String,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    pub version: i64,
}

/// Files target scope returned on allow (TypeScript
/// `AttachmentTargetScope`). Branch/Department echo the row exactly,
/// with TypeScript truthiness: an empty string projects to `None`,
/// as `row.branch_id ? String(row.branch_id) : null` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalItemScope {
    pub company_id: String,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    pub version: i64,
    pub editable: bool,
}

fn scope_selector(value: &Option<String>) -> Option<String> {
    value.clone().filter(|selector| !selector.is_empty())
}

/// Legal branch scope projection. Infallible by construction: the
/// owner port has already proven permission, visibility and (for
/// writes) enabled/editor gates before returning a row; its denials
/// propagate unchanged through the port and never reach here.
pub fn legal_item_scope(operation: Operation, row: &LegalItemFacts) -> LegalItemScope {
    LegalItemScope {
        company_id: row.company_id.clone(),
        branch_id: scope_selector(&row.branch_id),
        department_id: scope_selector(&row.department_id),
        version: row.version,
        editable: !operation.is_read(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn facts(branch: Option<&str>, department: Option<&str>, version: i64) -> LegalItemFacts {
        LegalItemFacts {
            company_id: "company".into(),
            branch_id: branch.map(str::to_owned),
            department_id: department.map(str::to_owned),
            version,
        }
    }

    #[test]
    fn operation_wire_spellings_match_typescript() {
        assert_eq!(Operation::from_wire("read"), Some(Operation::Read));
        assert_eq!(Operation::from_wire("bind"), Some(Operation::Bind));
        assert_eq!(
            Operation::from_wire("revoke-history"),
            Some(Operation::RevokeHistory)
        );
        assert_eq!(Operation::from_wire("delete"), None);
        assert!(Operation::Read.is_read());
        assert!(!Operation::Bind.is_read());
    }

    #[test]
    fn only_legal_item_routes_here() {
        assert_eq!(
            target_kind("legal_item"),
            Some(LegalItemTargetKind::LegalItem)
        );
        assert_eq!(LegalItemTargetKind::LegalItem.target_type(), "legal_item");
        assert_eq!(target_kind("legal_document"), None);
        assert_eq!(target_kind("product"), None);
    }

    #[test]
    fn required_permission_selects_by_operation() {
        assert_eq!(legal_item_required_permission(true), "legal.read");
        assert_eq!(legal_item_required_permission(false), "legal.edit");
    }

    #[test]
    fn read_scope_echoes_row_and_is_not_editable() {
        let scope = legal_item_scope(Operation::Read, &facts(Some("branch-1"), Some("dept-1"), 4));
        assert_eq!(scope.company_id, "company");
        assert_eq!(scope.branch_id, Some("branch-1".into()));
        assert_eq!(scope.department_id, Some("dept-1".into()));
        assert_eq!(scope.version, 4);
        assert!(!scope.editable);
    }

    #[test]
    fn write_scope_is_editable_and_echoes_selectors() {
        let scope = legal_item_scope(Operation::Bind, &facts(None, Some("dept-1"), 6));
        assert!(scope.editable);
        assert_eq!(scope.branch_id, None);
        assert_eq!(scope.department_id, Some("dept-1".into()));
        let published = legal_item_scope(Operation::Publish, &facts(Some("b"), None, 6));
        assert!(published.editable);
    }

    #[test]
    fn empty_selectors_project_to_none_like_typescript_truthiness() {
        let scope = legal_item_scope(Operation::Read, &facts(Some(""), Some(""), 1));
        assert_eq!(scope.branch_id, None);
        assert_eq!(scope.department_id, None);
    }

    #[test]
    fn version_is_carried_exactly() {
        // Every landed internal scope carries the exact bigint; the
        // JavaScript `Number(row.version)` rounding above 2^53-1 is
        // deliberately not reproduced (see the oracle test).
        let scope = legal_item_scope(Operation::Read, &facts(None, None, i64::MAX));
        assert_eq!(scope.version, i64::MAX);
    }

    #[test]
    fn legal_branch_matches_typescript_dispatcher() {
        // Oracle over the full TS dispatcher: the stub `legalAccess`
        // records the permission it was handed and either returns the
        // row or throws the exact owner denial, so each case proves
        // both the permission selection and the unchanged
        // propagation of owner codes/messages. Versions stay within
        // the JS safe-integer range: the Rust scope carries the exact
        // bigint, so >2^53-1 Number-rounding cases are covered by
        // `version_is_carried_exactly` instead.
        let cases = json!([
            {"purpose":"legal_document","kind":"record","operation":"read","row":{"company_id":"c","branch_id":"b1","department_id":"d1","version":4},"error":null},
            {"purpose":"legal_portal_submission","kind":"action","operation":"bind","row":{"company_id":"c","branch_id":null,"department_id":"d1","version":6},"error":null},
            {"purpose":"legal_document","kind":"record","operation":"read","row":{"company_id":"c","branch_id":"","department_id":"","version":1},"error":null},
            {"purpose":"legal_document","kind":"record","operation":"read","row":null,"error":{"status":404,"code":"LEGAL_NOT_FOUND","message":"Legal record is unavailable in your current scope."}},
            {"purpose":"legal_document","kind":"record","operation":"bind","row":null,"error":{"status":409,"code":"LEGAL_DISABLED","message":"Legal is read-only until enabled for this Company."}},
            {"purpose":"legal_portal_submission","kind":"action","operation":"write","row":null,"error":{"status":403,"code":"LEGAL_EDITOR_REQUIRED","message":"An editor membership is required."}},
            {"purpose":"legal_document","kind":"record","operation":"read","row":null,"error":{"status":403,"code":"PERMISSION_REQUIRED","message":"Your selected role does not grant this permission."}}
        ]);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let application = root.join("modules/files/server/src/application/attachments/policy.ts");
        let script = r#"if(Bun.version!=='1.4.3')throw Error('PINNED_BUN_REQUIRED');const {createAttachmentPolicy}=await import(process.argv[1]);const cases=JSON.parse(process.argv[2]);const out=[];for(const c of cases){const api=createAttachmentPolicy({clock:{now:()=>1},error:(status,code,message)=>Object.assign(new Error(message),{status,code})});let seen=null;const db={readCurrentAssignment:async()=>({permissions:'[]',modules_json:'[]',role_permissions:'[]'}),authorizePortalCollaborationAttachmentTarget:async()=>null,authorizeSensitiveAttachmentTarget:async()=>null,authorizeFinanceOperationsAttachmentTarget:async()=>null,authorizeRemainingOperationalAttachmentTarget:async()=>null,legalAccess:async(_a,_id,permission)=>{seen=permission;if(c.error)throw Object.assign(new Error(c.error.message),c.error);return c.row}};const actor={userId:'u',companyId:'c',assignmentId:'a',role:'legal_counsel',permissions:[],modules:[],branchId:'branch',departmentId:'dept'};try{const policy=api.attachmentPolicy('legal_item',c.purpose,c.kind);out.push({scope:await api.authorizeAttachmentTarget(db,actor,policy,'item-1',c.operation),permission:seen})}catch(e){out.push({error:{status:e.status,code:e.code,message:e.message},permission:seen})}}process.stdout.write(JSON.stringify(out));"#;
        let output =
            std::process::Command::new(std::env::var("ERPX_BUN_BIN").expect("pinned Bun required"))
                .current_dir(root)
                .args(["--conditions=react-server", "-e", script])
                .arg(application)
                .arg(cases.to_string())
                .output()
                .unwrap();
        assert!(
            output.status.success(),
            "TS oracle: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let mut expected: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        // Normalize both JSON numbers as IEEE-754 values; comparing JSON's
        // integer representation would obscure JavaScript Number rounding.
        for item in &mut expected {
            if let Some(scope) = item.get_mut("scope") {
                let number = scope["version"].as_f64().unwrap();
                scope["version"] = json!(number);
            }
        }
        let actual: Vec<Value> = cases.as_array().unwrap().iter().map(|case| {
            let operation = Operation::from_wire(case["operation"].as_str().unwrap()).unwrap();
            let permission = legal_item_required_permission(operation.is_read());
            let value = &case["row"];
            let error = &case["error"];
            if !error.is_null() {
                return json!({"error":{"status":error["status"].as_i64().unwrap(),"code":error["code"].as_str().unwrap(),"message":error["message"].as_str().unwrap()},"permission":permission});
            }
            let row = LegalItemFacts {
                company_id: value["company_id"].as_str().unwrap().into(),
                branch_id: value["branch_id"].as_str().map(str::to_owned),
                department_id: value["department_id"].as_str().map(str::to_owned),
                version: value["version"].as_i64().unwrap(),
            };
            let scope = legal_item_scope(operation, &row);
            json!({"scope":{"companyId":scope.company_id,"branchId":scope.branch_id,"departmentId":scope.department_id,"version":scope.version as f64,"editable":scope.editable},"permission":permission})
        }).collect();
        assert_eq!(actual, expected);
    }
}
