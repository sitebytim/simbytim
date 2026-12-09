// Mirrors the JSON built in server/src/sim.rs and main.rs. Change both together.
export type Activity = 'wander' | 'work' | 'eat' | 'sleep' | 'shelter';
export type Weather = 'sun' | 'rain' | 'fog';
export type Kind = 'home' | 'shop' | 'work' | 'depot';

export interface Building {
  kind: Kind; name: string; x: number; z: number; w: number; d: number; h: number;
  color: number; doorX: number; doorZ: number;
}

export interface PersonView {
  type: 'npc'; id: number; name: string; activity: Activity; hunger: number; energy: number;
  money: number; home: string; job: string; thought: string; possessed: boolean;
  memory: string[]; friends: [string, number][];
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
  | { type: 'inspect'; id: number }
  | { type: 'speed'; value: number };
