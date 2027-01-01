import {
  Coins,
  DoorOpen,
  GalleryVerticalEnd,
  Gauge,
  ListChecks,
  Scale,
  ShieldCheck,
  Swords,
  TabletSmartphone,
} from 'lucide-react'
import type { LucideIcon } from 'lucide-react'

// Presentation only: values, types, permissions and validation still come from the registry. A setting that isn't
// named here shows in the last group under its own name, with the registry's help.
interface Words {
  label: string
  help?: string
  choices?: Record<string, string>
}
interface Section {
  name: string
  icon: LucideIcon
  description: string
  /** Tuning few servers need: closed until opened or searched. */
  advanced?: boolean
  settings: Record<string, Words>
}

export const sections: Section[] = [
  {
    name: 'Server & access',
    icon: DoorOpen,
    description: 'How players find and join your server.',
    settings: {
      'server-name': { label: 'Server name', help: 'Shown in the launcher’s server list.' },
      headline: { label: 'Server headline', help: 'A line of news under the server’s name.' },
      registration: {
        label: 'Registration',
        help: 'Who can make an account.',
        choices: {
          open: 'Open to anyone',
          invite: 'With an invite code',
          closed: 'Closed: you create accounts',
        },
      },
      'min-launcher': {
        label: 'Minimum launcher version',
        help: 'Older launchers are asked to update. Empty: the version this server came with.',
      },
    },
  },
  {
    name: 'Duels',
    icon: Swords,
    description: 'Banlist, Life Points and clocks.',
    settings: {
      'login-regulation': { label: 'Default banlist' },
      'start-lp': {
        label: 'Starting Life Points',
        help: 'In Auto Duels and NPC duels. A hosted duel sets its own.',
      },
      'turn-seconds': {
        label: 'Turn clock (seconds)',
        help: 'Between players, when the duel sets none. 0 turns it off.',
      },
      'total-seconds': {
        label: 'Total duel clock (seconds)',
        help: 'Each player’s time for the whole duel. 0 turns it off.',
      },
      'ultimate-cpu-wait': {
        label: 'Ultimate Match wait (seconds)',
        help: 'How long an entrant waits for a player before the computer steps in. 0: players only.',
      },
    },
  },
  {
    name: 'Cards',
    icon: GalleryVerticalEnd,
    description:
      'Which added cards are in play. Players see a change from their next game start; cards out of play stay in their trunks.',
    settings: {
      'legacy-boosters': {
        label: 'Legacy Boosters',
        help: 'Printed DM, GX and 5D’s cards the game never had.',
      },
      'future-boosters': {
        label: 'Future Boosters',
        help: 'Printed cards of ZEXAL, ARC-V and VRAINS.',
      },
      'legacy-episodes': {
        label: 'Legacy Episodes',
        help: 'Anime-only cards of DM, GX and 5D’s, with the manga’s and the Boss Duel cards.',
      },
      'future-episodes': { label: 'Future Episodes', help: 'Anime-only cards from ZEXAL on.' },
      'anime-effects': {
        label: 'Anime Effects',
        help: 'Cards with an anime version play by it. Off: every card as printed.',
      },
    },
  },
  {
    name: 'House rules',
    icon: Scale,
    description: 'Where duels here differ from the official rules.',
    settings: {
      'revival-rule': {
        label: 'Reviving monsters never properly Summoned',
        help: 'Whether a Fusion, Synchro or Ritual Monster can come back before it was Summoned its own way.',
        choices: {
          official: 'Never (official)',
          'ignoring-means-all': 'If a card ignores conditions',
          'graveyard-is-graveyard': 'Any revival works',
        },
      },
      'face-up-defense-summons': {
        label: 'Face-up Defense Summons',
        help: 'A Normal Summon may put the monster in face-up Defense Position, as in the anime.',
      },
      'npc-luck': {
        label: 'NPC luck',
        help: 'Heroes and seers get lucky on card effects. Joey usually gets lucky on coins and dice only, and Carly glimpses how they will land.',
      },
      'destiny-draw': {
        label: 'Destiny Draw',
        help: 'Once a duel, a player in danger may draw one of their Destiny cards at random.',
      },
      'debug-duels': {
        label: 'Debug duels',
        help: 'Administrators can type !dev commands in a duel to place cards and set Life Points.',
      },
      'debug-duels-count': {
        label: 'Debug duels count',
        help: 'A duel where they were used still gives its record, BP and titles.',
      },
    },
  },
  {
    name: 'Shop & BP',
    icon: Coins,
    description: 'What Blister charges, rents and trades.',
    settings: {
      'pack-cost': { label: 'Booster pack (BP)', help: 'The game shows it when a pack is picked.' },
      'anime-pack-cost': {
        label: 'Anime Collection pack (BP)',
        help: 'On sale while an Episodes group is in play.',
      },
      'special-packs': {
        label: 'Sell Special Packs',
        help: 'Random Rare, Dragon’s Hoard and New Horizons.',
      },
      'special-pack-cost': { label: 'Special Pack (BP)', help: 'What each of them costs.' },
      'deck-cost': { label: 'Structure deck (BP)', help: 'What a structure deck costs.' },
      'trade-cards': {
        label: 'Trade Card price (cards)',
        help: 'How many of their own cards a player gives for one.',
      },
      'rental-cards': { label: 'Rental size (cards)', help: 'How many cards one rental lends.' },
      'rental-bp': { label: 'Rental price (BP)', help: 'What one rental costs.' },
      'rental-days': { label: 'Rental length (days)', help: 'When the cards go back.' },
      presents: {
        label: 'Presents between players',
        help: 'Up to 20 cards and 2,000 BP a day, never between linked accounts.',
      },
    },
  },
  {
    name: 'Players & fair play',
    icon: TabletSmartphone,
    description: 'Several games on one PC, reports and personal banlists.',
    settings: {
      'games-per-device': {
        label: 'Games per PC',
        help: 'Raise it to let friends share a PC. Staff are exempt.',
      },
      'linked-accounts': {
        label: 'Accounts seen on one PC or address',
        help: 'Fair: a duel between them gives nothing, and they can’t trade or rent to each other.',
        choices: { fair: 'Fair play limits', off: 'Treated as strangers' },
      },
      'clean-game': {
        label: 'Require a clean game folder',
        help: 'The launcher won’t start the game here with another program’s .dll or .asi in its folder.',
      },
      'player-banlists': {
        label: 'Personal banlists per account',
        help: 'Imported from banlist files in the launcher. 0 turns them off.',
      },
      'report-limit': {
        label: 'Player reports an hour',
        help: 'How many /report one player may send. 0 turns reports off.',
      },
    },
  },
  {
    name: 'Capacity & traffic',
    icon: Gauge,
    description: 'Player limits and connection pacing. The defaults suit most servers.',
    advanced: true,
    settings: {
      'max-players': { label: 'Maximum players' },
      'max-duels': { label: 'Maximum duels' },
      'max-connections': { label: 'Maximum connections' },
      'connections-per-account': { label: 'Connections per account' },
      'request-burst': { label: 'Game request burst' },
      'requests-per-second': { label: 'Game requests per second' },
      'outbox-max': { label: 'Queued game messages' },
    },
  },
  {
    name: 'Sign-in protection',
    icon: ShieldCheck,
    description: 'Limits and waits after failed sign-ins. The defaults suit most servers.',
    advanced: true,
    settings: {
      'handshake-burst': { label: 'Connection burst per address' },
      'handshakes-per-second': { label: 'Connections per second' },
      'address-burst': { label: 'Account request burst' },
      'address-refill-seconds': { label: 'Account request refill (seconds)' },
      'backoff-max-seconds': { label: 'Maximum sign-in wait (seconds)' },
    },
  },
  {
    name: 'Records & other',
    icon: ListChecks,
    description: 'What is kept, and for how long.',
    settings: {
      'audit-keep-days': {
        label: 'Audit log (days)',
        help: 'Older entries are removed. 0 keeps all.',
      },
      'recording-days': {
        label: 'Duel recordings (days)',
        help: 'For replaying a reported problem; pinned ones stay. 0: duels aren’t recorded.',
      },
      'problem-reports': {
        label: 'Collect problem reports',
        help: 'Launchers send their log here when a game breaks. They are listed under Problem reports.',
      },
    },
  },
]

const words: Record<string, Words> = Object.assign({}, ...sections.map((s) => s.settings))
export const wordsFor = (name: string): Words => words[name] ?? { label: name }
// Changed only on their own pages, so each has one place.
export const elsewhere = (name: string) =>
  name === 'news' || name.startsWith('maintenance-') || name.startsWith('npc-llm-')
