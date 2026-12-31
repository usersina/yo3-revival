/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */
import type { DeletePlayerResult } from './deletePlayerResult';
import type { EffectState } from './effectState';

export interface DeletePlayerResponse {
  disconnect?: EffectState | null;
  result: DeletePlayerResult;
}
