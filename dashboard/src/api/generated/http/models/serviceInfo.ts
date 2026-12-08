/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */
import type { Service } from './service';

/**
 * A service the form offers.
 */
export interface ServiceInfo {
  /**
     * Its fixed address (none: typed).
     * @nullable
     */
  address?: string | null;
  /**
     * Where its API keys are made.
     * @nullable
     */
  keys_page?: string | null;
  label: string;
  needs_key: boolean;
  service: Service;
}
