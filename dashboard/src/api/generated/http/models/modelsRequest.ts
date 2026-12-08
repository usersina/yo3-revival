/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */
import type { Service } from './service';

/**
 * The models a provider lists: the saved provider `id`'s (else the one used), or at the URL and with the token given.
 */
export interface ModelsRequest {
  /** @nullable */
  id?: string | null;
  service?: Service | null;
  /** @nullable */
  token?: string | null;
  /** @nullable */
  url?: string | null;
}
