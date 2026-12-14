// Mirrors the JSON built in server/src/sim.rs and main.rs. Change both together.
export type Activity = 'wander' | 'work' | 'eat' | 'sleep' | 'shelter';
export type Weather = 'sun' | 'rain' | 'fog';
export type Kind = 'home' | 'shop' | 'work' | 'depot';

export interface Building {
  kind: Kind; name: string; x: number; z: number; w: number; d: number; h: number;
  /** whole metres tall; the building is a 10 x 10 x layers grid of 1 m cells */
  layers: number;
  color: number; doorX: number; doorZ: number;
}

/** [id, x, y, z, qx, qy, qz, qw, colour] */
export type DebrisRow = [number, number, number, number, number, number, number, number, number];

export interface PersonView {
  type: 'npc'; id: number; name: string; activity: Activity; hunger: number; energy: number;
  money: number; home: string; job: string; thought: string; possessed: boolean;
  memory: string[]; friends: [string, number][];
  mood?: number; persona?: { label: string; passion: string } | null;
}

export type ServerMsg =
  | { type: 'welcome'; id: number; name: string; city: { size: number; buildings: Building[] } }
  | {
      type: 'snapshot'; day: number; hour: number; weather: Weather; speed: number;
      /** hidden = indoors or in a car */
      npcs: [x: number, z: number, activity: Activity, hidden: boolean][];
      viewers: { id: number; name: string; person: number }[];
      cars: [x: number, z: number, heading: number, doorOpen: boolean, engine: boolean][];
      crates: [number, number, number, number, number, number, number][];
      stock: [string, number][];
      /** [building, cell index] removed since the last snapshot */
      cellsGone: [number, number][];
      /** only chunks that are moving */
      debris: DebrisRow[];
      charges: [x: number, z: number, secondsLeft: number][];
      blasts: [id: number, x: number, y: number, z: number][];
    }
  | {
      /** Full damage state, repeated every couple of seconds so a missed message heals. */
      type: 'sync';
      /** per building, one digit per cell: 0 empty, 1 wall, 2 glass, 3 roof */
      cells: string[];
      ruined: boolean[];
      debris: DebrisRow[];
    }
  | {
      type: 'you'; person: PersonView; delivery: number | null; inside: string | null;
      car: { index: number; engine: boolean; gear: 'P' | 'R' | 'D'; speed: number } | null;
    }
  | { type: 'event'; text: string }
  | PersonView;

export type ClientMsg =
  | { type: 'walk'; x: number; z: number }
  | { type: 'drive'; throttle: number; brake: number; steer: number; handbrake: boolean }
  | { type: 'interact' }
  | { type: 'engine' }
  | { type: 'shift' }
  | { type: 'possess'; id: number }
  | { type: 'charge' }
  | { type: 'inspect'; id: number }
  | { type: 'speed'; value: number };
