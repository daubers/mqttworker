# frontend

A React + TypeScript dashboard for the [`web`](../web) crate's REST API.
Currently a single page: a live, auto-refreshing table of workers from
`GET /api/workers`.

This is a plain npm project, not part of the Cargo workspace — it has no
Rust dependency and doesn't affect `cargo build --workspace`.

## Running

Requires the `web` crate's API running (see the
[web README](../web/README.md); by default `http://localhost:3000`).

```bash
npm install
npm run dev
```

Open the printed `http://localhost:5173` URL. In dev, Vite proxies any
`/api/...` request to `http://localhost:3000` (see `vite.config.ts`), so the
app can just `fetch('/api/workers')` with no CORS setup needed on the
Rust side.

## Building

```bash
npm run build
```

Type-checks (`tsc -b`) and produces a static bundle in `dist/`. There's no
production serving story yet — the `web` crate doesn't serve static files,
so `dist/` needs to be hosted separately (e.g. behind a reverse proxy that
also proxies `/api` to the `web` server, the same role the dev proxy plays
locally) or the `web` crate would need a static-file endpoint added.

## Structure

| Path | Purpose |
|---|---|
| `src/types.ts` | The `Worker` type, mirroring `mqttboss::models::workers::Workers` as returned by the API. |
| `src/api.ts` | `fetchWorkers()` — thin wrapper around `fetch('/api/workers')`. |
| `src/hooks/useWorkers.ts` | Polls `fetchWorkers()` every 5s, tracking loading/error/last-updated state. Errors don't clear existing data — the table keeps showing the last-known state with an error banner on top. |
| `src/components/WorkerTable.tsx` | Renders the worker list as a table; empty state when there are none. |
| `src/components/StatusBadge.tsx` | Available/unavailable pill used in the table. |
| `src/lib/format.ts` | Display formatting for timestamps and numeric fields. |

## Known limitations

- **`cpus`/`ram`/`disk`/`gpu` have no established unit.** Nothing in
  `mqttboss` currently populates these columns from a worker's
  `CapabilitiesMessage` (see the open tickets in the
  [mqttworker README's roadmap](../mqttworker/README.md#roadmap)), and the
  `ram` column is a 32-bit integer — too small to hold a byte-precise RAM
  figure for most real machines. Rather than guess at a unit that might not
  match what eventually lands there, these are rendered as plain numbers.
- **`last_seen` timezone is ambiguous.** The API returns a naive
  (timezone-less) timestamp (the backend stores `Utc::now().naive_local()`
  — the server's local wall-clock time with the offset discarded). The
  frontend has no way to know what timezone that was, so it's parsed as the
  *browser's* local time, which is only correct if the frontend and the
  `mqttboss` server happen to share a timezone.
- No filtering, sorting, or pagination — fine for the small worker counts
  this project currently targets, but would need attention if that changes.
