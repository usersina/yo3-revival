/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */
import type { TestReport } from './testReport';

export type TestResult = TestReport & {
  /** The saved provider was tested and its JSON mode recorded. */
  recorded: boolean;
};
