import {peoplePayrollFinalOwnerProjections as organizationFinalOwnerProjections} from "@erpx/organization-server/public/people-payroll-final-owner-projections";
const organizationFinalSources=organizationFinalOwnerProjections();
import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { type PersonRow, type DirectorySelection, type SelectedPersonRow } from '@erpx/people-payroll-server/domain/directory-projection';
import { createDirectoryProjectionApplication, type DirectoryProjectionRepository } from '@erpx/people-payroll-server/application/directory-projection';
import { peopleDirectoryAssignmentFacts } from '@erpx/identity-access-server/public/directory-projection-facts';
import { peopleDirectoryHierarchyFacts } from '@erpx/organization-server/public/directory-projection-facts';
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_DIRECTORY_ARCHIVED,PEOPLE_PAYROLL_RD_DIRECTORY_SELECTED_CURRENT,PEOPLE_PAYROLL_RD_DIRECTORY_SELECTED_ARCHIVED} from '../native-people-payroll-read';
export type { DirectorySelection, DirectorySelectionRecord } from '@erpx/people-payroll-server/domain/directory-projection';

function application(database: SqlDatabase) {
    const repository: DirectoryProjectionRepository = { readDirectoryFacts1(...args) { return peopleDirectoryAssignmentFacts(database).readDirectoryFacts1(...args); },
        readDirectoryFacts7(value: (string | null)[]) {
            return nativePeoplePayrollReadAll<PersonRow>(PEOPLE_PAYROLL_RD_DIRECTORY_ARCHIVED,value,database);
        },
        readDirectoryFacts8(id: string) {
            return nativePeoplePayrollReadAll<SelectedPersonRow>(PEOPLE_PAYROLL_RD_DIRECTORY_SELECTED_CURRENT,[id],database).then(result=>result.results[0]??null);
        },
        readDirectoryFacts9(value: (string | null)[], id: string) {
            return nativePeoplePayrollReadAll<SelectedPersonRow>(PEOPLE_PAYROLL_RD_DIRECTORY_SELECTED_ARCHIVED,[...value,id],database).then(result=>result.results[0]??null);
        },
        readDirectoryFacts10(...args) { return peopleDirectoryHierarchyFacts(database).readDirectoryFacts10(...args); },
        readDirectoryFacts11(...args) { return peopleDirectoryHierarchyFacts(database).readDirectoryFacts11(...args); },
        readDirectoryFacts12(...args) { return peopleDirectoryHierarchyFacts(database).readDirectoryFacts12(...args); },
        readDirectoryFacts13(...args) { return peopleDirectoryHierarchyFacts(database).readDirectoryFacts13(...args); } };
    return createDirectoryProjectionApplication({ repository, clock: { now: Date.now } });
}
export async function directoryAssignmentActive(write: SqlDatabase, actor: WorkContext) { return application(write).directoryAssignmentActive(actor); }
export async function readArchivedPeopleDirectory(write: SqlDatabase, actor: WorkContext) { return application(write).readArchivedPeopleDirectory(actor); }
export async function readDirectorySelection(write: SqlDatabase, actor: WorkContext, selection: DirectorySelection, includeArchived: boolean) { return application(write).readDirectorySelection(actor, selection, includeArchived); }
