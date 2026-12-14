import test from 'node:test';
import assert from 'node:assert/strict';
import { Pad, radial, curve, BUTTON } from '../src/gamepad.ts';

const pad = (axes: number[], pressed: number[] = [], values: Record<number, number> = {}) => ({
  connected: true,
  axes,
  buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: pressed.includes(i), touched: false, value: values[i] ?? (pressed.includes(i) ? 1 : 0) })),
}) as unknown as Gamepad;

test('dead zone removes drift and rescales to full range', () => {
  assert.deepEqual(radial(0.1, 0.1, 0.18), [0, 0]);
  const [x, y] = radial(1, 0, 0.18);
  assert.ok(Math.abs(x - 1) < 1e-9 && y === 0);
  const [dx, dy] = radial(0.7, 0.7, 0.18); // diagonal stays diagonal
  assert.ok(Math.abs(dx - dy) < 1e-9 && Math.hypot(dx, dy) <= 1);
  assert.deepEqual(radial(NaN, 1, 0.18), [0, 0]);
});

test('curve keeps sign and is gentler near centre', () => {
  assert.equal(curve(0), 0);
  assert.ok(curve(0.5) < 0.5 && curve(-0.5) > -0.5);
  assert.equal(curve(1), 1);
});

test('buttons are edge triggered', () => {
  const p = new Pad();
  assert.equal(p.poll([pad([0, 0, 0, 0])]).pressed(BUTTON.A), false);
  assert.equal(p.poll([pad([0, 0, 0, 0], [BUTTON.A])]).pressed(BUTTON.A), true);
  const held = p.poll([pad([0, 0, 0, 0], [BUTTON.A])]);
  assert.equal(held.pressed(BUTTON.A), false);
  assert.equal(held.held(BUTTON.A), true);
});

test('missing buttons and no pad are safe', () => {
  const short = { connected: true, axes: [0, 0], buttons: [{ pressed: false, touched: false, value: 0 }] } as unknown as Gamepad;
  const f = new Pad().poll([short]);
  assert.equal(f.throttle, 0);
  assert.equal(f.pressed(BUTTON.RB), false);
  assert.equal(new Pad().poll([null]).connected, false);
  assert.equal(new Pad().poll(null).connected, false);
});

test('triggers are analog with a small dead band', () => {
  const f = new Pad().poll([pad([0, 0, 0, 0], [], { [BUTTON.RT]: 0.5, [BUTTON.LT]: 0.04 })]);
  assert.equal(f.throttle, 0.5);
  assert.equal(f.brake, 0);
});
