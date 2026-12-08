/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */
import type { Explained } from './explained';
import type { JsonMode } from './jsonMode';
import type { Service } from './service';

/**
 * One provider of the list as the API shows it: never its token, only whether one is saved.
 */
export interface ProviderEntry {
  /**
     * Its calls since the last one that answered failed (this server's run): how many, and the last failure.
     * @minimum 0
     */
  failing: number;
  id: string;
  json_mode?: JsonMode | null;
  /**
     * What it still needs before NPCs can use it (`an API key`); none: ready.
     * @nullable
     */
  missing?: string | null;
  model: string;
  name: string;
  problem?: Explained | null;
  service: Service;
  token_saved: boolean;
  /** A token is kept but the key file can't open it (a backup restored elsewhere): enter it again. */
  token_unreadable: boolean;
  url: string;
}
