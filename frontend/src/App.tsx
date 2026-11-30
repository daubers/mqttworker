import './App.css';
import { WorkerTable } from './components/WorkerTable';
import { useWorkers } from './hooks/useWorkers';

function App() {
  const { workers, loading, error, lastUpdated, refresh } = useWorkers();
  const availableCount = workers.filter((w) => w.available).length;

  return (
    <div className="page">
      <header className="page-header">
        <div>
          <h1>Mqttworker Fleet</h1>
          <p className="subtitle">
            {workers.length === 0
              ? 'No workers registered'
              : `${availableCount} of ${workers.length} worker${workers.length === 1 ? '' : 's'} available`}
          </p>
        </div>
        <div className="header-actions">
          {lastUpdated && (
            <span className="cell-muted">Updated {lastUpdated.toLocaleTimeString()}</span>
          )}
          <button type="button" onClick={refresh} disabled={loading}>
            Refresh
          </button>
        </div>
      </header>

      {error && (
        <div className="error-banner" role="alert">
          Couldn't reach the API ({error}). Retrying automatically.
        </div>
      )}

      <main>
        {loading ? (
          <p className="empty-state">Loading workers…</p>
        ) : (
          <WorkerTable workers={workers} />
        )}
      </main>
    </div>
  );
}

export default App;
