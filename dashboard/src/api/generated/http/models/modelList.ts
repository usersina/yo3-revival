/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */

export interface ModelList {
  default_model: string;
  /** Whether the provider has a list (when not, the form offers `default_model` to change). */
  listed: boolean;
  message: string;
  models: string[];
}
