/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */

/**
 * What went wrong, for the host: a sentence that says what to do, and the provider's own words when it gave any.
 */
export interface Explained {
  /** @nullable */
  detail?: string | null;
  sentence: string;
}
