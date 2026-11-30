import { useEffect, useState } from 'react';
import { fetchWorkers } from '../api';
import type { Worker } from '../types';

const POLL_INTERVAL_MS = 5000;

interface UseWorkersResult {
  workers: Worker[];
  /** True only until the first request settles; background polls don't re-trigger it. */
  loading: boolean;
  error: string | null;
  lastUpdated: Date | null;
  refresh: () => void;
}

export function useWorkers(): UseWorkersResult {
  const [workers, setWorkers] = useState<Worker[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [lastUpdated, setLastUpdated] = useState<Date | null>(null);
  const [generation, setGeneration] = useState(0);

  const refresh = () => setGeneration((g) => g + 1);

  useEffect(() => {
    let cancelled = false;

    async function load() {
      try {
        const data = await fetchWorkers();
        if (cancelled) return;
        setWorkers(data);
        setError(null);
        setLastUpdated(new Date());
      } catch (err) {
        if (cancelled) return;
        setError(err instanceof Error ? err.message : String(err));
      } finally {
        if (!cancelled) setLoading(false);
      }
    }

    load();
    const interval = setInterval(load, POLL_INTERVAL_MS);
    return () => {
      cancelled = true;
      clearInterval(interval);
    };
  }, [generation]);

  return { workers, loading, error, lastUpdated, refresh };
}
