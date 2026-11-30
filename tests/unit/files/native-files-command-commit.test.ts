import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, it, expect } from 'vitest';

const src = (relative: string): string =>
  readFileSync(fileURLToPath(new URL(relative, import.meta.url)), 'utf8');

const writer = src('../../../modules/files/server/src/adapters/document-derivatives.ts');
const commit = src('../../../modules/files/server/src/adapters/native-files-commit.ts');
const transport = src('../../../modules/files/server/src/adapters/native-files-command.ts');
const input = src('../../../modules/files/server/src/application/files_wave1b.rs');
const registry = src('../../../modules/files/server/src/domain/files_wave1b.rs');
const route = src('../../../modules/files/server/src/adapters/files_wave1b_http.rs');
const composition = src('../../../platform/composition/src/files_wave1b.rs');

const index = (source: string, pattern: RegExp): number => {
  const at = source.search(pattern);
  if (at < 0) throw new Error(`missing ${pattern}`);
  return at;
};

describe('native Files document commit ledger', () => {
  it('removes the reachable TypeScript executeCommand writer', () => {
    expect(writer).not.toMatch(/executeCommand/);
    expect(writer).toMatch(/import \{replayCommand\} from '@erpx\/workflow-server\/public\/commands'/);
    expect(writer).toMatch(/commit:\(\.\.\.args\)=>nativeFilesCommandCommit\(db,\.\.\.args\)/);
    // Authority/source/allowed logic from People Payroll is untouched.
    expect(writer).toMatch(/authority:id=>expenseAuthoritySnapshot/);
    expect(writer).toMatch(/source:\(\.\.\.args\)=>expenseAiSource/);
    expect(writer).toMatch(/allowed:\(\.\.\.args\)=>expenseAiAllowed/);
  });

  it('keeps replay and caller guards ahead of the native ledger write', () => {
    expect(commit).not.toMatch(/import \{[^}]*executeCommand[^}]*\} from '@erpx\/workflow-server\/public\/commands'/);
    expect(commit).not.toMatch(/\bexecuteCommand\s*\(/);
    expect(commit).toMatch(/replayCommand<Result>\(db, actor, key, operation, recordId, input\)/);
    for (const field of [
      'actor: actor.userId',
      'assignment: actor.assignmentId',
      'company: actor.companyId',
      'operation,',
      'recordId,',
      'input,',
    ]) expect(commit).toContain(field);

    const guards = index(commit, /workContextGuards\(db, actor, key\)/);
    const iam = index(commit, /iamMutationGuards\(db, actor, key\)/);
    const assignment = index(commit, /workflowAssignmentGuard\(db, actor, key\)/);
    const effects = index(commit, /\.\.\.effects/);
    const receipt = index(commit, /filesNativeCommandReceipt\(/);
    const clear = index(commit, /clearWorkflowCommandAssertions\(db, key\)\.run\(\)/);
    expect(guards).toBeLessThan(iam);
    expect(iam).toBeLessThan(assignment);
    expect(assignment).toBeLessThan(effects);
    expect(effects).toBeLessThan(receipt);
    expect(receipt).toBeLessThan(clear);
  });

  it('posts the ledger-only kind with the eight receipt facts and caller envelope', () => {
    expect(commit).toContain("'files_command_receipt'");
    expect(commit).toMatch(/\[operation, recordId, requestHash, JSON\.stringify\(result\), JSON\.stringify\(authority\), String\(version\), actor\.userId, key\]/);
    expect(commit).toMatch(/\{ operation, recordId, requestHash, result: result as Record<string, unknown>, authority \}/);
    expect(transport).toContain('filesNativeCommandReceipt');
    for (const header of [
      "'x-erpx-context-company': actor.companyId",
      "'x-erpx-context-user': actor.userId",
      "'x-erpx-context-assignment': actor.assignmentId",
    ]) expect(transport).toContain(header);
    for (const field of [
      'operation: receipt.operation',
      'recordId: receipt.recordId',
      'requestHash: receipt.requestHash',
      'result: receipt.result',
      'authority: receipt.authority',
    ]) expect(transport).toContain(field);
    // No TypeScript writer fallback: configuration failure fails closed.
    expect(transport).toMatch(/ERPX_NATIVE_FILES_CONFIG/);
    expect(transport).toMatch(/NATIVE_FILES_UNAVAILABLE/);
  });

  it('admits a bounded envelope before any owner I/O', () => {
    expect(input).toMatch(/pub operation: Option<String>/);
    expect(input).toMatch(/pub record_id: Option<String>/);
    expect(input).toMatch(/pub request_hash: Option<String>/);
    expect(input).toMatch(/pub result: Option<Value>/);
    expect(input).toMatch(/pub authority: Option<Value>/);
    expect(input).toMatch(/pub fn has_envelope/);
    expect(input).toMatch(/pub fn envelope/);
    expect(input).toMatch(/value\.len\(\) <= 180/);
    expect(input).toMatch(/value\.len\(\) <= 200/);
    expect(input).toMatch(/value\.len\(\) == 64/);
    expect(input).toMatch(/64 \* 1024/);
    expect(input).toMatch(/16 \* 1024/);
    expect(index(input, /if input\.has_envelope\(\)/)).toBeLessThan(index(input, /if input\.now <= 0/));
    expect(route).toMatch(/const BODY_LIMIT: usize = 256 \* 1024/);
    expect(route).toMatch(/validate\(&input\)\?/);
  });

  it('registers the harmless ledger-only kind with eight binds', () => {
    expect(registry).toMatch(/pub const COMMAND_RECEIPT_KIND: &str = "files_command_receipt"/);
    expect(registry).toMatch(/SELECT \$1::text AS operation,\$2::text AS record_id,\$3::text AS request_hash,\$4::text AS result,\$5::text AS authority,\$6::text AS version,\$7::text AS actor,\$8::text AS key/);
    expect(index(registry, /COMMAND_RECEIPT_KIND,\n\];/)).toBeGreaterThan(0);
    expect(registry).toMatch(/COMMAND_RECEIPT_KIND => SQL_COMMAND_RECEIPT/);
    expect(registry).toMatch(/pub fn supported\(kind: &str\) -> bool \{ KINDS\.contains\(&kind\) \}/);
  });

  it('writes the caller receipt, audit and outbox in the native unit', () => {
    expect(composition).toMatch(/async fn ledger_envelope\(/);
    expect(composition).toMatch(/ledger_envelope\(connection, &caller, receipt, &key, input\.now, outcome\.rows\)/);
    expect(composition).toMatch(/INSERT INTO command_receipts/);
    expect(composition).toMatch(/INSERT INTO audit_events/);
    expect(composition).toMatch(/INSERT INTO outbox_events/);
    expect(composition).toMatch(/HeaderName::from_static\("x-erpx-context-user"\)/);
    expect(composition).toMatch(/HeaderName::from_static\("x-erpx-context-assignment"\)/);
    expect(composition).toMatch(/if input\.has_envelope\(\)/);
    expect(composition).toMatch(/if let Some\(receipt\) = &write_envelope/);
  });
});
