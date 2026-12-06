/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */
import type { JsonMode } from './jsonMode';

/**
 * The provider as the API shows it: never its token, only whether one is saved.
 */
export interface ProviderView {
  configured: boolean;
  /** The model the form shows when the provider lists none. */
  default_model: string;
  json_mode?: JsonMode | null;
  message: string;
  model: string;
  token_saved: boolean;
  /** A token is kept but the key file can't open it (a backup restored elsewhere): enter it again. */
  token_unreadable: boolean;
  url: string;
}
