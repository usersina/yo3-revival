// What the NPC language model page says, kept apart from its components so tests can reach it.

/** What NPCs send to the model, said where the model is chosen. */
export const SENT =
  'NPCs send each duel’s state and the player’s chat in it to this provider. One running on the same machine as the server keeps them there.'

/** How long typing must pause before the address is asked for its models. */
export const LIST_AFTER = 700

export const PLAY: Record<string, string> = {
  off: 'Duel bot only',
  guided: 'Guided by the model',
  free: 'Model’s own choice',
  own: 'Plays as the character',
}

/** The address is one the server takes: http or https, something after it. */
export const addressOk = (url: string) => /^https?:\/\/\S+$/i.test(url.trim())

/** What a failed test step means, in one plain sentence. */
export function failedStep(step: string) {
  if (step === 'unreachable')
    return 'Nothing answers at that address: is the model’s program running?'
  if (step === 'token') return 'It refused the key: check the API key.'
  return 'The model didn’t answer: check its name, or pick another.'
}

/** Which NPCs, in a line: every NPC, or the first names and how many more. */
export function chosenLine(npcs: string) {
  const names = npcs
    .split(',')
    .map((n) => n.trim())
    .filter(Boolean)
  if (names.length === 0 || (names.length === 1 && names[0].toLowerCase() === 'all'))
    return 'Every NPC.'
  if (names.length === 1) return `${names[0]} only.`
  if (names.length === 2) return `${names[0]} and ${names[1]}.`
  return `${names[0]}, ${names[1]} and ${names.length - 2} more.`
}
