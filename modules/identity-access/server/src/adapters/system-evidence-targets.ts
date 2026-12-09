import "server-only";
import type { PoolClient } from "pg";
import type { SystemEvidenceTarget } from "@erpx/platform-administration-server/public/system-evidence-contract";
import { executeNativeQuery } from "@erpx/platform-runtime-server/public/native-plan";
import { PC_SYSTEM_EVIDENCE_LOCK_IAM_MIGRATION, PC_SYSTEM_EVIDENCE_LOCK_IAM_REVIEW, PC_SYSTEM_EVIDENCE_LOCK_PEOPLE_PROVISION_OPERATION, PC_SYSTEM_EVIDENCE_UPDATE_IAM_MIGRATION, PC_SYSTEM_EVIDENCE_UPDATE_IAM_REVIEW, PC_SYSTEM_EVIDENCE_UPDATE_PEOPLE_PROVISION_OPERATION, planIdentityControlRead } from "./native-control-read-plan";
const lockKinds = { iam_review: PC_SYSTEM_EVIDENCE_LOCK_IAM_REVIEW, iam_migration: PC_SYSTEM_EVIDENCE_LOCK_IAM_MIGRATION, people_provision_operation: PC_SYSTEM_EVIDENCE_LOCK_PEOPLE_PROVISION_OPERATION } as const;
const updateKinds = { iam_review: PC_SYSTEM_EVIDENCE_UPDATE_IAM_REVIEW, iam_migration: PC_SYSTEM_EVIDENCE_UPDATE_IAM_MIGRATION, people_provision_operation: PC_SYSTEM_EVIDENCE_UPDATE_PEOPLE_PROVISION_OPERATION } as const;
export async function lockSystemEvidenceTarget(client: PoolClient, target: SystemEvidenceTarget, id: string, companyId: string) { return (await executeNativeQuery<{ rows: { version: number; status: string }[] }>(client, await planIdentityControlRead(lockKinds[target], [id, companyId]))).rows[0] ?? null; }
export async function advanceSystemEvidenceTarget(client: PoolClient, target: SystemEvidenceTarget, id: string, companyId: string, now?: number) { await executeNativeQuery(client, await planIdentityControlRead(updateKinds[target], target === "people_provision_operation" ? [id, companyId, now] : [id, companyId])); }
