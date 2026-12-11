/** Type-only compatibility for downstream `typeof` projections; no runtime
 * TypeScript transport remains. The mounted native Directory connection
 * routes (`/api/v1/holdings/{holding_slug}/iam/connections` and its
 * `{connection_id}/test|activate|disable` actions, directory_connection_http)
 * own the connection commands. */
export declare const nativeDirectoryConnectionAvailable: () => boolean;
export declare const nativeDirectoryConnectionCommand: (request: Request, holdingSlug: string, operation: string, id: string | null, body: unknown, key: string) => Promise<unknown>;
