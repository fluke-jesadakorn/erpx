import {z} from 'zod';
export const payrollCancelSchema = z.object({
  expectedVersion: z.number().int().positive(),
  reason: z.string().trim().min(8).max(1000),
}).strict();
