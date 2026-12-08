/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */
import type { JsonMode } from './jsonMode';

/**
 * What a provider's test found, step by step: reachable, then the token accepted, then the model answering a
 * schema-bound question.
 */
export interface TestReport {
  /**
     * The provider's own words about a failure, when it gave any.
     * @nullable
     */
  detail?: string | null;
  /**
     * The step that failed: `unreachable`, `token` or `model`.
     * @nullable
     */
  failed?: string | null;
  json_mode?: JsonMode | null;
  /** What the test found: the answer's time, or what is wrong and what to do, in a sentence for the host. */
  message: string;
  model_answered: boolean;
  /**
     * How many models the provider listed (none: it has no list).
     * @minimum 0
     * @nullable
     */
  models?: number | null;
  /**
     * The model's answer time, in milliseconds.
     * @minimum 0
     * @nullable
     */
  ms?: number | null;
  reachable: boolean;
  token_accepted: boolean;
}
