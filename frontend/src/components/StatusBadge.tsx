interface StatusBadgeProps {
  available: boolean;
}

export function StatusBadge({ available }: StatusBadgeProps) {
  return (
    <span className={`status-badge ${available ? 'status-badge--available' : 'status-badge--offline'}`}>
      <span className="status-badge__dot" aria-hidden="true" />
      {available ? 'Available' : 'Unavailable'}
    </span>
  );
}
