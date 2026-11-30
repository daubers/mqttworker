import { formatCount, formatLastSeen } from '../lib/format';
import type { Worker } from '../types';
import { StatusBadge } from './StatusBadge';

interface WorkerTableProps {
  workers: Worker[];
}

function Tags({ tags }: { tags: Worker['tags'] }) {
  const entries = tags ? Object.entries(tags) : [];
  if (entries.length === 0) return <span className="cell-muted">—</span>;

  return (
    <div className="tag-list">
      {entries.map(([key, value]) => (
        <span className="tag-pill" key={key}>
          {key}: {String(value)}
        </span>
      ))}
    </div>
  );
}

export function WorkerTable({ workers }: WorkerTableProps) {
  if (workers.length === 0) {
    return <p className="empty-state">No workers have announced themselves yet.</p>;
  }

  return (
    <table className="worker-table">
      <thead>
        <tr>
          <th>Status</th>
          <th>Name</th>
          <th>CPUs</th>
          <th>RAM</th>
          <th>Disk</th>
          <th>GPU</th>
          <th>Tags</th>
          <th>Last seen</th>
        </tr>
      </thead>
      <tbody>
        {workers.map((worker) => (
          <tr key={worker.id}>
            <td>
              <StatusBadge available={worker.available} />
            </td>
            <td className="cell-name">{worker.name}</td>
            <td>{formatCount(worker.cpus)}</td>
            <td>{formatCount(worker.ram)}</td>
            <td>{formatCount(worker.disk)}</td>
            <td>{formatCount(worker.gpu)}</td>
            <td>
              <Tags tags={worker.tags} />
            </td>
            <td className="cell-muted" title={worker.last_seen ?? undefined}>
              {formatLastSeen(worker.last_seen)}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
