/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */
import type { JsonMode } from './jsonMode';
import type { ProviderEntry } from './providerEntry';
import type { ServiceInfo } from './serviceInfo';

/**
 * The providers as the API shows them. The first fields describe the one NPCs use (as v0.1.47's single provider did).
 */
export interface ProviderView {
  /**
     * The id of the provider NPCs use (none: none).
     * @nullable
     */
  active?: string | null;
  /** NPCs use a provider. */
  configured: boolean;
  /** The model the form shows when the provider lists none. */
  default_model: string;
  json_mode?: JsonMode | null;
  message: string;
  model: string;
  providers?: ProviderEntry[];
  services?: ServiceInfo[];
  token_saved: boolean;
  /** A token is kept but the key file can't open it (a backup restored elsewhere): enter it again. */
  token_unreadable: boolean;
  url: string;
}
