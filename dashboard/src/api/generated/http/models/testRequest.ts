/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */
import type { Service } from './service';

/**
 * A provider's test: as for the models, with the model given (else the saved one).
 */
export interface TestRequest {
  /** @nullable */
  id?: string | null;
  /** @nullable */
  model?: string | null;
  service?: Service | null;
  /** @nullable */
  token?: string | null;
  /** @nullable */
  url?: string | null;
}
