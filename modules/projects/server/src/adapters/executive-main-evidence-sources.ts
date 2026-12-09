import {projectMetricSource} from "@erpx/projects-server/adapters/metric-purchases";
import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { projectDependencyBlockerCohort, projectMilestoneOverdueCohort } from "@erpx/platform-runtime-server/public/executive/project-milestone-access";
import { ProjectMilestoneEvidenceRow, ProjectDependencyEvidenceRow, ProjectActualEvidenceRow } from '@erpx/platform-runtime-server/public/executive/evidence-contract';
import { nativeProjectReadAll, nativeProjectReadFirst, PROJECTS_RD_EXEC_ACTUAL_HOURS_READ_ENFORCED, PROJECTS_RD_EXEC_ACTUAL_HOURS_READ_OPEN, PROJECTS_RD_EXEC_DEPENDENCY_READ_ENFORCED, PROJECTS_RD_EXEC_DEPENDENCY_READ_OPEN, PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_ENFORCED, PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_ENFORCED_CURSOR, PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_ENFORCED_QUERY, PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_ENFORCED_QUERY_CURSOR, PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN, PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN_CURSOR, PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN_QUERY, PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN_QUERY_CURSOR, PROJECTS_RD_EXEC_MILESTONE_READ_ENFORCED, PROJECTS_RD_EXEC_MILESTONE_READ_OPEN, PROJECTS_RD_EXEC_MILESTONE_SEARCH_ENFORCED, PROJECTS_RD_EXEC_MILESTONE_SEARCH_ENFORCED_CURSOR, PROJECTS_RD_EXEC_MILESTONE_SEARCH_ENFORCED_QUERY, PROJECTS_RD_EXEC_MILESTONE_SEARCH_ENFORCED_QUERY_CURSOR, PROJECTS_RD_EXEC_MILESTONE_SEARCH_OPEN, PROJECTS_RD_EXEC_MILESTONE_SEARCH_OPEN_CURSOR, PROJECTS_RD_EXEC_MILESTONE_SEARCH_OPEN_QUERY, PROJECTS_RD_EXEC_MILESTONE_SEARCH_OPEN_QUERY_CURSOR, PROJECTS_RD_EXEC_POSTED_COST_READ_ENFORCED, PROJECTS_RD_EXEC_POSTED_COST_READ_OPEN, PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_ENFORCED, PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_ENFORCED_CURSOR, PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_ENFORCED_QUERY, PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_ENFORCED_QUERY_CURSOR, PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN, PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN_CURSOR, PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN_QUERY, PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN_QUERY_CURSOR, PROJECTS_RD_EXEC_POSTED_COST_SEARCH_ENFORCED, PROJECTS_RD_EXEC_POSTED_COST_SEARCH_ENFORCED_CURSOR, PROJECTS_RD_EXEC_POSTED_COST_SEARCH_ENFORCED_QUERY, PROJECTS_RD_EXEC_POSTED_COST_SEARCH_ENFORCED_QUERY_CURSOR, PROJECTS_RD_EXEC_POSTED_COST_SEARCH_OPEN, PROJECTS_RD_EXEC_POSTED_COST_SEARCH_OPEN_CURSOR, PROJECTS_RD_EXEC_POSTED_COST_SEARCH_OPEN_QUERY, PROJECTS_RD_EXEC_POSTED_COST_SEARCH_OPEN_QUERY_CURSOR } from './native-projects-read';
/** Census dispatch for the native executive evidence reads: an enforced
 * purchase source carries positional binds (3, or 6 for posted-cost) where the
 * open source carries none, so `args.length > 0` selects the enforced kind.
 * Search kinds additionally split on query/cursor presence. Binds keep the
 * retired order: source args, cohort/scope values, query/cursor/id/filter
 * values, then limit+1. */
export function executiveMainEvidenceSources(db: SqlDatabase) {
    return { async factsSearchProjectMilestoneEvidence(actor: WorkContext, input: {
            filters: {
                from: string;
                to: string;
                currency: string;
            };
            query: string;
            limit: number;
            metric: "overdue-project-milestones";
            cursor?: string | undefined;
        }, referenceAt: number, cursor: {
            dueAt: number;
            id: string;
        } | null): Promise<{
            rows: ProjectMilestoneEvidenceRow[];
        }> {
            const projectSource=await projectMetricSource(db,actor,"overdue-project-milestones");
            const cohort = projectMilestoneOverdueCohort(actor, input.filters, referenceAt);
            const values: unknown[] = [...cohort.values];
            if (input.query) {
                values.push(input.query, input.query, input.query, input.query);
            }
            if (cursor) {
                values.push(cursor.dueAt, cursor.id);
            }
            const enforced = projectSource.args.length > 0;
            const kind = input.query ? (cursor ? (enforced ? PROJECTS_RD_EXEC_MILESTONE_SEARCH_ENFORCED_QUERY_CURSOR : PROJECTS_RD_EXEC_MILESTONE_SEARCH_OPEN_QUERY_CURSOR) : (enforced ? PROJECTS_RD_EXEC_MILESTONE_SEARCH_ENFORCED_QUERY : PROJECTS_RD_EXEC_MILESTONE_SEARCH_OPEN_QUERY))
                : cursor ? (enforced ? PROJECTS_RD_EXEC_MILESTONE_SEARCH_ENFORCED_CURSOR : PROJECTS_RD_EXEC_MILESTONE_SEARCH_OPEN_CURSOR) : (enforced ? PROJECTS_RD_EXEC_MILESTONE_SEARCH_ENFORCED : PROJECTS_RD_EXEC_MILESTONE_SEARCH_OPEN);
            const rows = (await nativeProjectReadAll<ProjectMilestoneEvidenceRow>(kind, [...projectSource.args,...values, input.limit + 1], db)).results;
            return { rows };
        }, async factsReadProjectMilestoneEvidence(actor: WorkContext, filters: {
            from: string;
            to: string;
            currency: string;
        }, referenceAt: number, id: string): Promise<{
            row: ProjectMilestoneEvidenceRow | null;
        }> {
            const projectSource=await projectMetricSource(db,actor,"overdue-project-milestones");
            const cohort = projectMilestoneOverdueCohort(actor, filters, referenceAt);
            const row = await nativeProjectReadFirst<ProjectMilestoneEvidenceRow>(projectSource.args.length > 0 ? PROJECTS_RD_EXEC_MILESTONE_READ_ENFORCED : PROJECTS_RD_EXEC_MILESTONE_READ_OPEN, [...projectSource.args,...cohort.values, id], db);
            return { row };
        }, async factsSearchProjectDependencyEvidence(actor: WorkContext, input: {
            filters: {
                from: string;
                to: string;
                currency: string;
            };
            query: string;
            limit: number;
            metric: "project-dependency-blockers";
            cursor?: string | undefined;
        }, cursor: {
            dueAt: number;
            id: string;
        } | null): Promise<{
            rows: ProjectDependencyEvidenceRow[];
        }> {
            const projectSource=await projectMetricSource(db,actor,"project-dependency-blockers");
            const cohort = projectDependencyBlockerCohort(actor, input.filters);
            const values: unknown[] = [...cohort.values];
            if (input.query) {
                values.push(input.query, input.query, input.query);
            }
            if (cursor) {
                values.push(cursor.dueAt, cursor.id);
            }
            const enforced = projectSource.args.length > 0;
            const kind = input.query ? (cursor ? (enforced ? PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_ENFORCED_QUERY_CURSOR : PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN_QUERY_CURSOR) : (enforced ? PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_ENFORCED_QUERY : PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN_QUERY))
                : cursor ? (enforced ? PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_ENFORCED_CURSOR : PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN_CURSOR) : (enforced ? PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_ENFORCED : PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN);
            const rows = (await nativeProjectReadAll<ProjectDependencyEvidenceRow>(kind, [...projectSource.args,...values, input.limit + 1], db)).results;
            return { rows };
        }, async factsReadProjectDependencyEvidence(actor: WorkContext, filters: {
            from: string;
            to: string;
            currency: string;
        }, id: string): Promise<{
            row: ProjectDependencyEvidenceRow | null;
        }> {
            const projectSource=await projectMetricSource(db,actor,"project-dependency-blockers");
            const cohort = projectDependencyBlockerCohort(actor, filters);
            const row = await nativeProjectReadFirst<ProjectDependencyEvidenceRow>(projectSource.args.length > 0 ? PROJECTS_RD_EXEC_DEPENDENCY_READ_ENFORCED : PROJECTS_RD_EXEC_DEPENDENCY_READ_OPEN, [...projectSource.args,...cohort.values, id], db);
            return { row };
        }, async factsSearchProjectActualEvidence(metric: "project-actual-hours" | "project-posted-cost", input: {
            filters: {
                from: string;
                to: string;
                currency: string;
            };
            query: string;
            limit: number;
            metric: "project-actual-hours" | "project-posted-cost";
            cursor?: string | undefined;
        }, actor: WorkContext, cursor: {
            date: string;
            id: string;
        } | null): Promise<{
            rows: ProjectActualEvidenceRow[];
        }> {
            const projectSource=await projectMetricSource(db,actor,metric);
            const values: unknown[] = [actor.companyId, actor.branchId, actor.branchId,
                actor.departmentId, actor.departmentId, actor.userId, actor.userId];
            const enforced = projectSource.args.length > 0;
            let kind: string;
            if (metric === "project-actual-hours") {
                values.push(input.filters.from, input.filters.to, actor.userId, actor.userId);
                if (input.query) {
                    values.push(input.query, input.query, input.query);
                }
                kind = input.query ? (cursor ? (enforced ? PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_ENFORCED_QUERY_CURSOR : PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN_QUERY_CURSOR) : (enforced ? PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_ENFORCED_QUERY : PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN_QUERY))
                    : cursor ? (enforced ? PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_ENFORCED_CURSOR : PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN_CURSOR) : (enforced ? PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_ENFORCED : PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN);
            }
            else {
                values.push(input.filters.currency, input.filters.from, input.filters.to);
                if (input.query) {
                    values.push(input.query, input.query, input.query);
                }
                kind = input.query ? (cursor ? (enforced ? PROJECTS_RD_EXEC_POSTED_COST_SEARCH_ENFORCED_QUERY_CURSOR : PROJECTS_RD_EXEC_POSTED_COST_SEARCH_OPEN_QUERY_CURSOR) : (enforced ? PROJECTS_RD_EXEC_POSTED_COST_SEARCH_ENFORCED_QUERY : PROJECTS_RD_EXEC_POSTED_COST_SEARCH_OPEN_QUERY))
                    : cursor ? (enforced ? PROJECTS_RD_EXEC_POSTED_COST_SEARCH_ENFORCED_CURSOR : PROJECTS_RD_EXEC_POSTED_COST_SEARCH_OPEN_CURSOR) : (enforced ? PROJECTS_RD_EXEC_POSTED_COST_SEARCH_ENFORCED : PROJECTS_RD_EXEC_POSTED_COST_SEARCH_OPEN);
            }
            if (cursor) {
                values.push(cursor.date, cursor.id);
            }
            const rows = (await nativeProjectReadAll<ProjectActualEvidenceRow>(kind, [...projectSource.args,...values, input.limit + 1], db)).results;
            return { rows };
        }, async factsReadProjectActualEvidence(metric: "project-actual-hours" | "project-posted-cost", actor: WorkContext, id: string, filters: {
            from: string;
            to: string;
            currency: string;
        }): Promise<{
            row: ProjectActualEvidenceRow | null;
        }> {
            const projectSource=await projectMetricSource(db,actor,metric);
            let row: ProjectActualEvidenceRow | null;
            if (metric === "project-actual-hours") {
                row = await nativeProjectReadFirst<ProjectActualEvidenceRow>(projectSource.args.length > 0 ? PROJECTS_RD_EXEC_ACTUAL_HOURS_READ_ENFORCED : PROJECTS_RD_EXEC_ACTUAL_HOURS_READ_OPEN, [...projectSource.args,actor.companyId, actor.branchId, actor.branchId, actor.departmentId, actor.departmentId, actor.userId, actor.userId, id, filters.from, filters.to, actor.userId, actor.userId], db);
            }
            else {
                row = await nativeProjectReadFirst<ProjectActualEvidenceRow>(projectSource.args.length > 0 ? PROJECTS_RD_EXEC_POSTED_COST_READ_ENFORCED : PROJECTS_RD_EXEC_POSTED_COST_READ_OPEN, [...projectSource.args,actor.companyId, actor.branchId, actor.branchId, actor.departmentId, actor.departmentId, actor.userId, actor.userId, id, filters.currency, filters.from, filters.to], db);
            }
            return { row };
        } };
}
