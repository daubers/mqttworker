// `last_seen` comes from the API as a naive (timezone-less) timestamp — the
// backend stores `Utc::now().naive_local()`, i.e. the server's local wall-clock
// time with no offset attached. The browser has no way to know what timezone
// that was, so this treats it as the *browser's* local time, which is only
// correct when the frontend and the mqttboss server share a timezone.
export function formatLastSeen(lastSeen: string | null): string {
  if (!lastSeen) return 'never';

  const date = new Date(lastSeen);
  if (Number.isNaN(date.getTime())) return lastSeen;

  const diffMs = Date.now() - date.getTime();
  const diffSec = Math.round(diffMs / 1000);

  if (diffSec < 5) return 'just now';
  if (diffSec < 60) return `${diffSec}s ago`;
  const diffMin = Math.round(diffSec / 60);
  if (diffMin < 60) return `${diffMin}m ago`;
  const diffHour = Math.round(diffMin / 60);
  if (diffHour < 24) return `${diffHour}h ago`;
  const diffDay = Math.round(diffHour / 24);
  return `${diffDay}d ago`;
}

// `ram`/`disk`/`gpu`/`cpus` have no established unit in the API today: nothing
// in mqttboss currently populates them from a worker's CapabilitiesMessage
// (see the `mqttworker` README's roadmap — MW-4 and friends), and the
// `ram` column is a 32-bit int, too small to hold a byte-precise RAM figure
// for most real machines. So these are rendered as plain numbers rather than
// guessing at a unit (bytes/MB/GB) that may not match what eventually lands
// in that column.
export function formatCount(value: number | null): string {
  return value === null ? '—' : value.toLocaleString();
}
