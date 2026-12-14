// Gamepad input: radial dead zone, response curve, edge-triggered buttons, rumble.
// Standard mapping (Xbox / PlayStation): 0 A/Cross, 1 B/Circle, 2 X/Square, 3 Y/Triangle,
// 4 LB, 5 RB, 6 LT, 7 RT, 8 Back, 9 Start, 10 L3, 11 R3, 12-15 D-pad up/down/left/right.

export const BUTTON = {
  A: 0, B: 1, X: 2, Y: 3, LB: 4, RB: 5, LT: 6, RT: 7, BACK: 8, START: 9, L3: 10, R3: 11,
  UP: 12, DOWN: 13, LEFT: 14, RIGHT: 15,
} as const;

/** Dead zone applied to the whole stick vector, rescaled so output still reaches 1. */
export function radial(x: number, y: number, dead: number): [number, number] {
  if (!Number.isFinite(x) || !Number.isFinite(y)) return [0, 0];
  const len = Math.hypot(x, y);
  if (len < dead) return [0, 0];
  const scaled = Math.min(1, (len - dead) / (1 - dead));
  return [(x / len) * scaled, (y / len) * scaled];
}

/** Gentle curve: fine control near the centre, full range at the edge. */
export function curve(v: number, power = 1.5): number {
  return Math.sign(v) * Math.abs(v) ** power;
}

export interface PadFrame {
  connected: boolean;
  move: [number, number];
  look: [number, number];
  throttle: number;
  brake: number;
  held: (b: number) => boolean;
  /** True only on the frame the button went down. */
  pressed: (b: number) => boolean;
}

const NONE: PadFrame = {
  connected: false, move: [0, 0], look: [0, 0], throttle: 0, brake: 0,
  held: () => false, pressed: () => false,
};

export class Pad {
  deadzone = 0.18;
  private previous: boolean[] = [];
  private actuator: GamepadHapticActuator | undefined;

  poll(pads: ArrayLike<Gamepad | null> | null | undefined = typeof navigator !== 'undefined' ? navigator.getGamepads?.() : undefined): PadFrame {
    const gp = pads ? Array.from(pads).find((p) => p && p.connected) : undefined;
    if (!gp) {
      this.previous = [];
      this.actuator = undefined;
      return NONE;
    }
    this.actuator = (gp as Gamepad & { vibrationActuator?: GamepadHapticActuator }).vibrationActuator;
    const button = (i: number) => gp.buttons[i]?.pressed ?? false;
    const value = (i: number) => gp.buttons[i]?.value ?? (button(i) ? 1 : 0);
    const now = gp.buttons.map((b) => b.pressed);
    const before = this.previous;
    this.previous = now;
    const move = radial(gp.axes[0] ?? 0, gp.axes[1] ?? 0, this.deadzone);
    const look = radial(gp.axes[2] ?? 0, gp.axes[3] ?? 0, this.deadzone);
    const trigger = (i: number) => (value(i) < 0.08 ? 0 : value(i));
    return {
      connected: true,
      move: [curve(move[0]), curve(move[1], 1.3)],
      look: [curve(look[0]), curve(look[1])],
      throttle: trigger(BUTTON.RT),
      brake: trigger(BUTTON.LT),
      held: button,
      pressed: (b) => button(b) && !before[b],
    };
  }

  /** Short, medium or long buzz. Silently does nothing without a rumble motor. */
  rumble(kind: 'short' | 'medium' | 'long') {
    const [ms, weak, strong] = kind === 'short' ? [80, 0.3, 0.2] : kind === 'medium' ? [200, 0.5, 0.5] : [600, 0.8, 1.0];
    try {
      void this.actuator?.playEffect('dual-rumble', { startDelay: 0, duration: ms, weakMagnitude: weak, strongMagnitude: strong });
    } catch { /* not supported */ }
  }
}
