// req-0001 · RF-007 · RN-017 · RN-018 · CA-007 — Trail-only credential masking.
//
// A single helper for every copy of the activity trail (rendered events and the
// copied history), so the two paths cannot diverge. The transmitted request is
// never passed through here: masking applies only to trail copies.

import { REDACTED } from "./api/adapter";

/** Header or query-parameter names whose values are credentials. */
const SENSITIVE_NAME =
  /^(authorization|proxy-authorization|token|api[-_]?key|apikey|access[-_]?token|refresh[-_]?token|secret|password|x-api-key)$/i;

/** A bearer token carried inside free text. */
const BEARER_TOKEN = /\b(Bearer\s+)\S+/gi;

/** A credential carried as a URL query value. */
const QUERY_CREDENTIAL =
  /([?&][^=&#\s]*(?:token|api[-_]?key|apikey|secret|password|authorization)[^=&#\s]*=)([^&#\s]*)/gi;

/** Masks credential-looking text while leaving all other content untouched. */
export function redactValue(value: string): string {
  return value
    .replace(BEARER_TOKEN, (_match, scheme: string) => `${scheme}${REDACTED}`)
    .replace(QUERY_CREDENTIAL, (_match, name: string) => `${name}${REDACTED}`);
}

/** Deep-masks a trail object, preserving its shape. */
export function redactTrail<T>(value: T): T {
  if (typeof value === "string") {
    return redactValue(value) as T;
  }

  if (Array.isArray(value)) {
    return value.map((entry) => redactTrail(entry)) as T;
  }

  if (value !== null && typeof value === "object") {
    const copy: Record<string, unknown> = {};

    for (const [key, entry] of Object.entries(value as Record<string, unknown>)) {
      copy[key] = SENSITIVE_NAME.test(key) ? REDACTED : redactTrail(entry);
    }

    return copy as T;
  }

  return value;
}
