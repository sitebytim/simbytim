// Mirrors the JSON built in server/src/sim.rs and main.rs. Change both together.
export type Activity = 'wander' | 'work' | 'eat' | 'sleep' | 'shelter';
export type Weather = 'sun' | 'rain' | 'fog';
export type Kind = 'home' | 'shop' | 'work' | 'depot';

export interface Building {
  kind: Kind; name: string; x: number; z: number; w: number; d: number; h: number;
  color: number; doorX: number; doorZ: number;
}

export type ServerMsg =
  | { type: 'welcome'; id: number; name: string; city: { size: number; buildings: Building[] } }
  | {
      type: 'snapshot'; day: number; hour: number; weather: Weather; speed: number;
      npcs: [x: number, z: number, activity: Activity, inside: boolean][];
      players: { id: number; name: string; x: number; z: number }[];
      crates: [number, number, number, number, number, number, number][];
      stock: [string, number][];
    }
  | { type: 'you'; wallet: number; hunger: number; delivery: number | null }
  | { type: 'event'; text: string }
  | {
      type: 'npc'; id: number; name: string; activity: Activity; hunger: number; energy: number;
      money: number; home: string; job: string; memory: string[]; friends: [string, number][];
    };

export type ClientMsg =
  | { type: 'input'; x: number; z: number }
  | { type: 'interact' }
  | { type: 'inspect'; id: number }
  | { type: 'speed'; value: number };
