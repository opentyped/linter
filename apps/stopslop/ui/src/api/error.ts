// stopslop:allow resolved -- generated from the HTTP contract before type checking
import { type components, errorStatuses } from './generated';

type Schema = components['schemas'];

// Only infer a kind when the HTTP status uniquely identifies it.
function kindOf(status: number): Schema['Kind'] {
  const kinds = Object.keys(errorStatuses) as Schema['Kind'][];
  const matches = kinds.filter((key) => errorStatuses[key] === status);
  return matches.length === 1 && matches[0] ? matches[0] : 'unknown';
}

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isField(value: unknown): value is Schema['Field'] {
  return isObject(value) && typeof value.field === 'string' && typeof value.message === 'string';
}

function isDetails(value: unknown): value is Schema['Details'] {
  if (!isObject(value)) return false;
  const { fields, metadata } = value;
  return (
    (fields === undefined || (Array.isArray(fields) && fields.every(isField))) &&
    (metadata === undefined ||
      (isObject(metadata) && Object.values(metadata).every((entry) => typeof entry === 'string')))
  );
}

function isErrorBody(body: unknown): body is Schema['Error'] {
  if (!isObject(body)) return false;
  const { kind, message, reason, details } = body;
  return (
    typeof kind === 'string' &&
    Object.hasOwn(errorStatuses, kind) &&
    typeof message === 'string' &&
    (reason === undefined || typeof reason === 'string') &&
    (details === undefined || isDetails(details))
  );
}

/** Keep the public message for the UI and the recovery data for callers. */
export class ApiError extends Error {
  readonly kind: Schema['Kind'];
  readonly reason: string | undefined;
  readonly details: Schema['Details'];
  readonly status: number;

  constructor(body: unknown, status: number) {
    const error = isErrorBody(body) ? body : undefined;
    super(error?.message ?? `Invalid server response (HTTP ${status})`, { cause: body });
    this.name = 'ApiError';
    this.kind = error?.kind ?? kindOf(status);
    this.reason = error?.reason;
    this.details = error?.details ?? {};
    this.status = status;
  }

  override toString(): string {
    const fields = this.details.fields ?? [];
    const messages = new Set<string>();
    if (!fields.some(({ field, message }) => field !== 'body' && message === this.message)) {
      messages.add(this.message);
    }
    for (const { field, message } of fields) {
      if (field === 'body' && message === this.message) continue;
      messages.add(`${field}: ${message}`);
    }
    return [...messages].join(' · ');
  }
}
