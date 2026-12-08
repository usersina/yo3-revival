/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */
import type { ProviderView } from './providerView';

export interface ProviderResult {
  /**
     * The provider the change added or changed (a copy's new id).
     * @nullable
     */
  changed?: string | null;
  message: string;
  provider: ProviderView;
  request_id: string;
}
