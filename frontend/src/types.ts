// Mirrors `mqttboss::models::workers::Workers` (mqttboss/src/models/workers/generated.rs),
// as returned verbatim by `GET /api/workers` in the `web` crate.
export interface Worker {
  id: number;
  name: string;
  // Naive (timezone-less) timestamp string, e.g. "2026-09-18T11:43:00" — see
  // formatLastSeen() in lib/format.ts for how this is interpreted.
  last_seen: string | null;
  cpus: number | null;
  ram: number | null;
  disk: number | null;
  gpu: number | null;
  tags: Record<string, unknown> | null;
  available: boolean;
}
