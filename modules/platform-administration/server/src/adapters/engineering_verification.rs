//! Rust port of the retained TypeScript `engineering-verification.ts`
//! predicate/context generators (`engineeringVerificationContext`,
//! `engineeringVerificationPredicate`).
//!
//! The context is read from the process environment at call time and
//! the sealed on-disk attestation is observed through the existing
//! bounded capture (`capture_attested_native_roster_snapshot`): the
//! run directory, release manifest digest, artifact binding and, when
//! a native lease is declared, the private roster seal are all
//! rechecked exactly as the TS `readAttestation` gateway branch does.
//! An absent or invalid context renders the predicate `FALSE`.
//!
//! Known gap: the TS native-service *child* profile (PORT 3213,
//! `native-service-child.json` descriptor + nonce + entry-manifest
//! recheck) is not ported; the Rust capture is gateway-only, so a
//! child-profile environment resolves to no context (`FALSE`) here
//! instead of the TS child-verified context. No Rust child attestation
//! consumer exists yet.
//!
//! This module only renders strings and observes the attestation; the
//! database-identity fence it renders is evaluated by PostgreSQL in
//! the caller's transaction, and nothing here grants authority.

use crate::adapters::legal_release::EngineeringReadConfiguration;
use crate::adapters::native_roster_snapshot::capture_attested_native_roster_snapshot;
use crate::adapters::release_predicate::{current_artifact_version, release_table_exists_sql};
use erpx_platform_runtime_server::public::native_engineering_roster::NativeEngineeringRoster;
use std::path::PathBuf;

/// Same bounded attestation budget the composition engineering
/// readers use (16 MiB per file).
const MAX_ATTESTATION_BYTES: usize = 16 * 1024 * 1024;

/// `EngineeringAttestation` from the TS domain: the sealed identity
/// fields plus the privately observed native roster when a lease is
/// declared. Constructible only from a validated capture or by
/// trusted test/composition code holding the same fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineeringVerificationContext {
    run: String,
    source_fingerprint: String,
    software_version: String,
    file_manifest_sha256: String,
    native_roster: Option<NativeEngineeringRoster>,
}

impl EngineeringVerificationContext {
    pub fn new(
        run: String,
        source_fingerprint: String,
        software_version: String,
        file_manifest_sha256: String,
        native_roster: Option<NativeEngineeringRoster>,
    ) -> Self {
        Self {
            run,
            source_fingerprint,
            software_version,
            file_manifest_sha256,
            native_roster,
        }
    }

    pub fn run(&self) -> &str {
        &self.run
    }
    pub fn source_fingerprint(&self) -> &str {
        &self.source_fingerprint
    }
    pub fn software_version(&self) -> &str {
        &self.software_version
    }
    pub fn file_manifest_sha256(&self) -> &str {
        &self.file_manifest_sha256
    }
    pub fn native_roster(&self) -> Option<&NativeEngineeringRoster> {
        self.native_roster.as_ref()
    }
}

/// `engineeringVerificationContext()` with the process environment
/// read at call time and the compiled artifact version.
pub fn engineering_verification_context() -> Option<EngineeringVerificationContext> {
    engineering_verification_context_with_artifact(
        &|name| std::env::var(name).ok(),
        current_artifact_version(),
    )
}

/// Environment-injected core of `engineeringVerificationContext()`
/// (gateway branch). `env` is consulted for the TS env names at call
/// time; the native-service child profile resolves to `None` (see
/// module docs).
pub fn engineering_verification_context_from_env(
    env: &dyn Fn(&str) -> Option<String>,
) -> Option<EngineeringVerificationContext> {
    engineering_verification_context_with_artifact(env, current_artifact_version())
}

pub(crate) fn engineering_verification_context_with_artifact(
    env: &dyn Fn(&str) -> Option<String>,
    artifact: &str,
) -> Option<EngineeringVerificationContext> {
    let run = env("ERPX_ENGINEERING_VERIFICATION_RUN")?;
    if !hexadecimal(&run, 12)
        || env("ERPX_ENVIRONMENT").as_deref() != Some("local")
        || env("ERPX_BROWSER_SIMULATION_PORT").as_deref() != Some("3104")
    {
        return None;
    }
    let gateway = env("PORT").as_deref() == Some("3104");
    let child = env("NODE_ENV").as_deref() == Some("production")
        && env("ERPX_PRODUCT_ENVIRONMENT").as_deref() == Some("development")
        && env("PORT").as_deref() == Some("3213")
        && env("ERPX_APP_ID").as_deref() == Some("service")
        && env("ERPX_APP_PORT").as_deref() == Some("3213")
        && env("HOSTNAME").as_deref() == Some("127.0.0.1");
    if !gateway && !child {
        return None;
    }
    if child && !gateway {
        // Gateway-only Rust capture; see module docs (child gap).
        return None;
    }
    let configuration = EngineeringReadConfiguration {
        run,
        environment: env("ERPX_ENVIRONMENT").unwrap_or_default(),
        port: env("PORT").unwrap_or_default(),
        browser_simulation_port: env("ERPX_BROWSER_SIMULATION_PORT").unwrap_or_default(),
        data_directory: PathBuf::from(env("ERPX_DATA_DIR").unwrap_or_default()),
    };
    let (attestation, roster) =
        capture_attested_native_roster_snapshot(&configuration, artifact, MAX_ATTESTATION_BYTES)?;
    Some(EngineeringVerificationContext {
        run: attestation.run().to_owned(),
        source_fingerprint: attestation.source_fingerprint().to_owned(),
        software_version: attestation.software_version().to_owned(),
        file_manifest_sha256: attestation.file_manifest_sha256().to_owned(),
        native_roster: roster.map(|snapshot| snapshot.roster().clone()),
    })
}

/// `engineeringVerificationPredicate(companyExpression)`; `FALSE`
/// when no engineering context is present in the process environment.
pub fn engineering_verification_predicate(company_expression: &str) -> String {
    match engineering_verification_context() {
        Some(context) => engineering_verification_predicate_with_context(company_expression, &context),
        None => "FALSE".to_owned(),
    }
}

/// Explicit-context core of `engineeringVerificationPredicate`.
pub fn engineering_verification_predicate_with_context(
    company_expression: &str,
    context: &EngineeringVerificationContext,
) -> String {
    let identity = match &context.native_roster {
        Some(roster) => native_engineering_identity_predicate(roster),
        None => {
            let run = &context.run;
            format!(
                "current_database() IN ('erpx_browser_{run}_h001_db','erpx_browser_{run}_h002_db','erpx_browser_{run}_h003_db')"
            )
        }
    };
    format!(
        "({identity} AND {})",
        release_table_exists_sql(
            "engineering_verification_contexts engineering",
            &format!(
                "engineering.company_id={company_expression} AND engineering.run_id='{}' AND engineering.source_fingerprint='{}' AND engineering.software_version='{}' AND engineering.release_manifest_sha256='{}' AND engineering.enabled AND engineering.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint",
                context.run,
                context.source_fingerprint,
                context.software_version,
                context.file_manifest_sha256,
            ),
        )
    )
}

/// `nativeEngineeringIdentityPredicate(roster)` from the TS adapter:
/// only the H00[1-3] write bindings are admitted, in roster order.
fn native_engineering_identity_predicate(roster: &NativeEngineeringRoster) -> String {
    let allowed = roster
        .entries()
        .iter()
        .filter(|entry| is_write_binding(entry.binding()))
        .map(|entry| {
            format!(
                "(d.datname='erpx_dev_rust_{}' AND d.oid={}::oid AND shobj_description(d.oid,'pg_database')='erpx-rust-test:{}')",
                entry.token(),
                entry.oid(),
                entry.token()
            )
        })
        .collect::<Vec<_>>()
        .join(" OR ");
    format!(
        "/*erpx-native-engineering-fence*/ (current_user='erpx_test_admin' AND session_user='erpx_test_admin' AND floor(extract(epoch FROM pg_postmaster_start_time())*1000)::bigint={} AND EXISTS(SELECT 1 FROM pg_database d JOIN pg_roles role ON role.rolname=current_user WHERE d.datname=current_database() AND pg_get_userbyid(d.datdba)='erpx_test_admin' AND NOT role.rolsuper AND NOT role.rolcreaterole AND NOT role.rolreplication AND NOT role.rolbypassrls AND role.rolcanlogin AND NOT has_table_privilege(current_user,'pg_catalog.pg_database','UPDATE') AND NOT has_table_privilege(current_user,'pg_catalog.pg_shdescription','UPDATE') AND NOT has_table_privilege(current_user,'pg_catalog.pg_database','DELETE') AND NOT has_table_privilege(current_user,'pg_catalog.pg_shdescription','DELETE') AND NOT has_table_privilege(current_user,'pg_catalog.pg_database','INSERT') AND NOT has_table_privilege(current_user,'pg_catalog.pg_shdescription','INSERT') AND NOT has_table_privilege(current_user,'pg_catalog.pg_database','TRUNCATE') AND NOT has_table_privilege(current_user,'pg_catalog.pg_shdescription','TRUNCATE') AND NOT EXISTS(SELECT 1 FROM aclexplode(COALESCE(d.datacl,acldefault('d',d.datdba))) acl WHERE acl.grantee=0 AND acl.privilege_type='CONNECT') AND ({allowed})))",
        roster.postmaster_started_ms()
    )
}

fn is_write_binding(binding: &str) -> bool {
    // /^H00[1-3]_DB$/
    let bytes = binding.as_bytes();
    bytes.len() == 7
        && binding.starts_with("H00")
        && matches!(bytes.get(3), Some(b'1' | b'2' | b'3'))
        && binding.ends_with("_DB")
}

fn hexadecimal(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::native_engineering_roster::validate_native_engineering_roster;
    use sha2::{Digest, Sha256};
    use std::collections::HashMap;

    fn sha(value: &str) -> String {
        hex::encode(Sha256::digest(value.as_bytes()))
    }

    const RUN: &str = "0123456789ab";
    const SOURCE: &str =
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const MANIFEST: &str =
        "0ea201a8391a8e229ccc1db7bc7b862eefec9db85012b0e4e992448e669b584c";

    fn plain_context() -> EngineeringVerificationContext {
        EngineeringVerificationContext::new(
            RUN.into(),
            SOURCE.into(),
            format!("release-{SOURCE}"),
            MANIFEST.into(),
            None,
        )
    }

    fn roster() -> NativeEngineeringRoster {
        let bindings = [
            "CONTROL_DB",
            "CONTROL_READ_DB",
            "H001_DB",
            "H001_READ_DB",
            "H002_DB",
            "H002_READ_DB",
            "H003_DB",
            "H003_READ_DB",
        ];
        let value = serde_json::json!({
            "version": 1,
            "run": RUN,
            "sourceFingerprint": SOURCE,
            "fileManifestSha256": MANIFEST,
            "postmasterStartedMs": 1700000000000_i64,
            "entries": bindings.iter().enumerate().map(|(i, binding)| serde_json::json!({
                "binding": binding,
                "token": format!("{i:032x}", i = i + 1),
                "oid": 1000 + i,
            })).collect::<Vec<_>>(),
        });
        validate_native_engineering_roster(&value, RUN, SOURCE, MANIFEST)
            .expect("roster fixture must validate")
    }

    #[test]
    fn plain_predicate_is_byte_identical_to_typescript() {
        let rendered =
            engineering_verification_predicate_with_context("c.id", &plain_context());
        assert_eq!(
            rendered,
            "(current_database() IN ('erpx_browser_0123456789ab_h001_db','erpx_browser_0123456789ab_h002_db','erpx_browser_0123456789ab_h003_db') AND EXISTS(SELECT 1 FROM engineering_verification_contexts engineering WHERE engineering.company_id=c.id AND engineering.run_id='0123456789ab' AND engineering.source_fingerprint='aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' AND engineering.software_version='release-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' AND engineering.release_manifest_sha256='0ea201a8391a8e229ccc1db7bc7b862eefec9db85012b0e4e992448e669b584c' AND engineering.enabled AND engineering.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint))"
        );
        assert_eq!(rendered.len(), 703);
        assert_eq!(
            sha(&rendered),
            "bb17dcbdd3ed3f9dca3ab5017de6cbfc4695421f3e00ee2c3e7fc8a759ed311a"
        );
        // Subject expression substitutes verbatim (oracle hash).
        let subject = engineering_verification_predicate_with_context(
            "engineering_subject.company_id",
            &plain_context(),
        );
        assert_eq!(
            sha(&subject),
            "0d2928f1d3a05f15e20f079376fee113fe40f775302ec5a5fcf1fbaaf12f46ac"
        );
    }

    #[test]
    fn roster_predicate_is_byte_identical_to_typescript() {
        let context = EngineeringVerificationContext::new(
            RUN.into(),
            SOURCE.into(),
            format!("release-{SOURCE}"),
            MANIFEST.into(),
            Some(roster()),
        );
        let rendered = engineering_verification_predicate_with_context("?", &context);
        assert_eq!(rendered.len(), 2359);
        assert_eq!(
            sha(&rendered),
            "2922e2e0df9f8c67f927139b2f5f0ef22084b456a4752ef90592af3f979c5523"
        );
        assert!(rendered.starts_with("(/*erpx-native-engineering-fence*/ (current_user='erpx_test_admin'"));
        // Only H001/H002/H003 write bindings appear, in roster order.
        let h001 = rendered.find("00000000000000000000000000000003").unwrap();
        let h002 = rendered.find("00000000000000000000000000000005").unwrap();
        let h003 = rendered.find("00000000000000000000000000000007").unwrap();
        assert!(h001 < h002 && h002 < h003);
        assert!(!rendered.contains("00000000000000000000000000000001"));
        assert!(!rendered.contains("00000000000000000000000000000002"));
    }

    fn env_map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn absent_or_malformed_env_yields_no_context() {
        let empty: HashMap<String, String> = HashMap::new();
        assert!(
            engineering_verification_context_with_artifact(&|name| empty.get(name).cloned(), "unbuilt")
                .is_none()
        );
        // Bad run shape, wrong environment, wrong simulation port and
        // neither gateway nor child profile all refuse before any FS read.
        for pairs in [
            vec![
                ("ERPX_ENGINEERING_VERIFICATION_RUN", "XYZ"),
                ("ERPX_ENVIRONMENT", "local"),
                ("ERPX_BROWSER_SIMULATION_PORT", "3104"),
                ("PORT", "3104"),
            ],
            vec![
                ("ERPX_ENGINEERING_VERIFICATION_RUN", RUN),
                ("ERPX_ENVIRONMENT", "production"),
                ("ERPX_BROWSER_SIMULATION_PORT", "3104"),
                ("PORT", "3104"),
            ],
            vec![
                ("ERPX_ENGINEERING_VERIFICATION_RUN", RUN),
                ("ERPX_ENVIRONMENT", "local"),
                ("ERPX_BROWSER_SIMULATION_PORT", "3100"),
                ("PORT", "3104"),
            ],
            vec![
                ("ERPX_ENGINEERING_VERIFICATION_RUN", RUN),
                ("ERPX_ENVIRONMENT", "local"),
                ("ERPX_BROWSER_SIMULATION_PORT", "3104"),
                ("PORT", "9999"),
            ],
        ] {
            let map = env_map(&pairs);
            assert!(
                engineering_verification_context_with_artifact(
                    &|name| map.get(name).cloned(),
                    "unbuilt"
                )
                .is_none()
            );
        }
        // Child profile (3213 service) is the documented Rust gap.
        let child = env_map(&[
            ("ERPX_ENGINEERING_VERIFICATION_RUN", RUN),
            ("ERPX_ENVIRONMENT", "local"),
            ("ERPX_BROWSER_SIMULATION_PORT", "3104"),
            ("NODE_ENV", "production"),
            ("ERPX_PRODUCT_ENVIRONMENT", "development"),
            ("PORT", "3213"),
            ("ERPX_APP_ID", "service"),
            ("ERPX_APP_PORT", "3213"),
            ("HOSTNAME", "127.0.0.1"),
        ]);
        assert!(
            engineering_verification_context_with_artifact(&|name| child.get(name).cloned(), "unbuilt")
                .is_none()
        );
        // The process-env wrapper is exactly the injected core over
        // std::env at call time, whatever the runner env holds.
        assert_eq!(
            engineering_verification_context(),
            engineering_verification_context_from_env(&|name| std::env::var(name).ok())
        );
    }

    #[cfg(unix)]
    fn write_fixture(root: &std::path::Path, with_roster: bool) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let directory = root.join(".runtime/browser").join(RUN);
        let release = directory.join("release");
        std::fs::create_dir_all(&release).unwrap();
        let manifest = format!("{{\"apps/service/entry.mjs\":\"{}\"}}", "b".repeat(64))
            .into_bytes();
        std::fs::write(release.join("release-files.json"), &manifest).unwrap();
        let digest = hex::encode(Sha256::digest(&manifest));
        assert_eq!(digest, MANIFEST);
        std::fs::write(
            release.join("release.json"),
            serde_json::json!({
                "sourceFingerprint": SOURCE,
                "softwareVersion": format!("release-{SOURCE}"),
                "fileManifestSha256": digest,
            })
            .to_string(),
        )
        .unwrap();
        let mut attestation = serde_json::json!({
            "scope": "isolated-engineering",
            "run": RUN,
            "sourceFingerprint": SOURCE,
            "softwareVersion": format!("release-{SOURCE}"),
            "fileManifestSha256": digest,
        });
        if with_roster {
            let bindings = [
                "CONTROL_DB",
                "CONTROL_READ_DB",
                "H001_DB",
                "H001_READ_DB",
                "H002_DB",
                "H002_READ_DB",
                "H003_DB",
                "H003_READ_DB",
            ];
            let roster_json = serde_json::json!({
                "version": 1,
                "run": RUN,
                "sourceFingerprint": SOURCE,
                "fileManifestSha256": digest,
                "postmasterStartedMs": 1700000000000_i64,
                "entries": bindings.iter().enumerate().map(|(i, binding)| serde_json::json!({
                    "binding": binding,
                    "token": format!("{i:032x}", i = i + 1),
                    "oid": 1000 + i,
                })).collect::<Vec<_>>(),
            });
            let roster_bytes = serde_json::to_vec(&roster_json).unwrap();
            std::fs::write(directory.join("native-engineering-leases.json"), &roster_bytes).unwrap();
            std::fs::set_permissions(
                directory.join("native-engineering-leases.json"),
                std::fs::Permissions::from_mode(0o600),
            )
            .unwrap();
            attestation["nativeLeaseSha256"] =
                serde_json::Value::String(hex::encode(Sha256::digest(&roster_bytes)));
            std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        std::fs::write(
            directory.join("engineering-attestation.json"),
            attestation.to_string(),
        )
        .unwrap();
        if with_roster {
            std::fs::set_permissions(
                directory.join("engineering-attestation.json"),
                std::fs::Permissions::from_mode(0o600),
            )
            .unwrap();
        }
        directory
    }

    #[cfg(unix)]
    #[test]
    fn env_context_captures_sealed_fixture_and_renders_predicate() {
        for with_roster in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let directory = write_fixture(root.path(), with_roster);
            let data_dir = directory.to_string_lossy().into_owned();
            let map = env_map(&[
                ("ERPX_ENGINEERING_VERIFICATION_RUN", RUN),
                ("ERPX_ENVIRONMENT", "local"),
                ("ERPX_BROWSER_SIMULATION_PORT", "3104"),
                ("PORT", "3104"),
                ("ERPX_DATA_DIR", &data_dir),
            ]);
            let context = engineering_verification_context_with_artifact(
                &|name| map.get(name).cloned(),
                &format!("release-{SOURCE}"),
            )
            .expect("sealed gateway fixture must capture");
            assert_eq!(context.run(), RUN);
            assert_eq!(context.source_fingerprint(), SOURCE);
            assert_eq!(context.file_manifest_sha256(), MANIFEST);
            if with_roster {
                assert!(context.native_roster().is_some());
                let rendered = engineering_verification_predicate_with_context("?", &context);
                assert_eq!(
                    sha(&rendered),
                    "2922e2e0df9f8c67f927139b2f5f0ef22084b456a4752ef90592af3f979c5523"
                );
            } else {
                assert!(context.native_roster().is_none());
                let rendered =
                    engineering_verification_predicate_with_context("c.id", &context);
                assert_eq!(
                    sha(&rendered),
                    "bb17dcbdd3ed3f9dca3ab5017de6cbfc4695421f3e00ee2c3e7fc8a759ed311a"
                );
            }
        }
    }
}
