import type { Worker } from './types';

export async function fetchWorkers(): Promise<Worker[]> {
  const res = await fetch('/api/workers');
  if (!res.ok) {
    throw new Error(`GET /api/workers failed: ${res.status} ${res.statusText}`);
  }
  return res.json() as Promise<Worker[]>;
}
