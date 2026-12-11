export const authenticatorCodeValid = (code: string) => /^\d{6}$/.test(code);
export const authenticatorCounters = (now: number) => [now - 1, now, now + 1];
