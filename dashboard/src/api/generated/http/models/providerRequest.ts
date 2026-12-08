/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */
import type { Service } from './service';

/**
 * A change to the providers.
 */
export type ProviderRequest = {
  kind: 'set';
  model: string;
  /** @nullable */
  token?: string | null;
  url: string;
} | {
  /** @nullable */
  id?: string | null;
  kind: 'save';
  model: string;
  name: string;
  service: Service;
  /** @nullable */
  token?: string | null;
  /** @nullable */
  url?: string | null;
} | {
  /** @nullable */
  id?: string | null;
  kind: 'use';
} | {
  id: string;
  kind: 'duplicate';
} | {
  id: string;
  kind: 'remove';
} | {
  kind: 'clear';
};
