import { describe, expect, it } from 'vitest';
import { readFile } from 'node:fs/promises';

const src = (name: string) =>
  readFile(new URL(`../../../modules/agent/server/src/${name}`, import.meta.url), 'utf8');

/** Verbatim pre-dedupe statements (r14 -> r15 BEFORE: 62 SELECTs). */
const conversationTurnsSql =
  "SELECT t.id,t.question,t.paths_json,t.sources_json,t.answer_json,t.english_answer_json,t.state,t.created_at,e.governance_snapshot_json FROM ai_workspace_turns t LEFT JOIN ai_invocation_evidence e ON e.turn_id=t.id WHERE t.company_id=? AND t.user_id=? AND t.assignment_id=? AND t.scope_key=? AND t.conversation_key=? AND t.private_session_id=? AND t.state='ready' ORDER BY t.created_at DESC LIMIT 20";
const guidedPreviousSql =
  "SELECT t.user_id,t.company_id,t.assignment_id,t.scope_key,t.question,t.paths_json,t.state,t.sources_json,t.answer_json,t.private_session_id,e.governance_snapshot_json FROM ai_workspace_turns t LEFT JOIN ai_invocation_evidence e ON e.turn_id=t.id WHERE t.id=?";

describe('Agent read-tail r15 turn-evidence projection family dedupe', () => {
  it('authors the workspace-turn/invocation-evidence projection once', async () => {
    const registry = await src('adapters/native_read_sql.rs');
    expect(registry).toContain(conversationTurnsSql);
    expect(registry).toContain(guidedPreviousSql);
    expect(registry.match(/FROM ai_workspace_turns t LEFT JOIN ai_invocation_evidence e ON e\.turn_id=t\.id/g)?.length).toBeGreaterThanOrEqual(2);
  });

  it('routes both residual reads through the shared projection with their own columns, predicates and binds', async () => {
    const assistant = await src('adapters/workspace-assistant.ts');
    const intake = await src('adapters/operations-guided-intake-facts.ts');
    expect(assistant).toContain('AGENT_RD_WORKSPACE_CONVERSATION_TURNS');
    expect(intake).toContain('AGENT_RD_GUIDED_INTAKE_PREVIOUS');
    expect(assistant).not.toContain('agentTurnEvidenceSql');
    expect(intake).not.toContain('agentTurnEvidenceSql');
    expect(assistant).not.toMatch(/SELECT /);
    expect(intake).not.toContain('FROM ai_workspace_turns t LEFT JOIN ai_invocation_evidence e');
    expect(intake.match(/SELECT /g)).toHaveLength(1);
  });

  it('renders the exact pre-dedupe statement text for both callers', async () => {
    const registry = await src('adapters/native_read_sql.rs');
    expect(registry).toContain(conversationTurnsSql);
    expect(registry).toContain(guidedPreviousSql);
  });

  it('leaves the translation guard and the lock statements untouched', async () => {
    const assistant = await src('adapters/workspace-assistant.ts');
    expect(assistant).toContain('guardTranslationQuota(id:string,companyId:string,value:number,month:string)');
    expect(assistant).toContain('AGENT_GUARD_WORKSPACE_TRANSLATION_QUOTA');
    expect(assistant).toContain('AGENT_RD_WORKSPACE_TURN_STATE');
    expect(assistant).toContain('AGENT_RD_WORKSPACE_TURN');
    const governance = await src('adapters/agent-governance.ts');
    const nativeLocks = await src('adapters/native_lock_sql.rs');
    expect(governance).toContain('AGENT_LOCK_PRIVATE_SESSION');
    expect(governance).toContain('AGENT_LOCK_APPROVED_ASSIGNMENT');
    expect(governance).toContain('AGENT_LOCK_ASSIGNED_POOL');
    expect(nativeLocks).toContain('SELECT session_id FROM ai_private_session_controls WHERE session_id=? FOR SHARE');
  });
});
