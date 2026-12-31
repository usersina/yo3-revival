/**
 * Generated from Rust endpoints by Orval. DO NOT EDIT.
 * Regenerate: npm run api:generate
 */

export interface DeletePlayerRequest {
  /**
     * Must match player_id. The dashboard asks the administrator to type this player number.
     * @minimum 0
     * @maximum 4294967295
     */
  confirm_player_id: number;
  /**
     * @minimum 0
     * @maximum 4294967295
     */
  player_id: number;
  /**
     * @minimum 0
     * @maximum 4294967295
     */
  user_id: number;
}
