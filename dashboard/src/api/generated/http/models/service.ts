/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */

/**
 * The service a provider is: four by name, each with its address fixed and its own way of being called, and any other
 * that speaks OpenAI's API, at the address the host gives.
 */
export type Service = typeof Service[keyof typeof Service];


export const Service = {
  openai: 'openai',
  anthropic: 'anthropic',
  gemini: 'gemini',
  deepseek: 'deepseek',
  openrouter: 'openrouter',
  compatible: 'compatible',
} as const;
