// The client only draws what the server says and sends key presses.
import { BUTTON, Pad, type PadFrame } from './gamepad';
import * as THREE from 'three';
import type { Activity, Building, ClientMsg, DebrisRow, PersonView, ServerMsg } from '../../shared/protocol';
import { box, carMesh, gem, loadModels, mat, personMesh, type CarMesh, type PersonMesh } from './models';

type Snapshot = Extract<ServerMsg, { type: 'snapshot' }>;
type Sync = Extract<ServerMsg, { type: 'sync' }>;

const $ = (id: string) => document.getElementById(id)!;
// Names are filtered server-side, but never put server strings into HTML unescaped.
const esc = (s: string) => s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

// ---- scene ----
const renderer = new THREE.WebGLRenderer({ antialias: false });
document.body.appendChild(renderer.domElement);
const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera(55, 1, 0.2, 500);
const fog = new THREE.Fog(0x88aacc, 60, 190);
scene.fog = fog;
const sky = new THREE.Color();
scene.background = sky;
const ambient = new THREE.HemisphereLight(0xffffff, 0x445533, 1.2);
const sun = new THREE.DirectionalLight(0xfff2d0, 1.4);
sun.position.set(30, 60, 20);
scene.add(ambient, sun);

// Render at half resolution for the chunky PS2-era look.
function resize() {
  renderer.setPixelRatio(0.5);
  renderer.setSize(innerWidth, innerHeight, false);
  camera.aspect = innerWidth / innerHeight;
  camera.updateProjectionMatrix();
}
addEventListener('resize', resize);
resize();

function label(text: string, y: number) {
  const c = document.createElement('canvas');
  c.width = 256; c.height = 48;
  const g = c.getContext('2d')!;
  g.font = 'bold 28px monospace';
  g.textAlign = 'center';
  g.fillStyle = 'rgba(0,0,0,.6)';
  g.fillRect(0, 0, 256, 48);
  g.fillStyle = '#fff';
  g.fillText(text, 128, 34);
  const s = new THREE.Sprite(new THREE.SpriteMaterial({ map: new THREE.CanvasTexture(c) }));
  s.scale.set(6, 1.125, 1);
  s.position.y = y;
  return s;
}

const windows: THREE.MeshLambertMaterial[] = [];
const walls: THREE.Box3[] = [];
let buildings: Building[] = [];

function buildCity(size: number, list: Building[]) {
  buildings = list;
  const half = size / 2;
  scene.add(box(size, 1, size, 0x6f8f4e, 0, -0.5, 0));
  // Roads: cells 0-2, 18-21 and 37-39 of the 40-cell grid.
  for (const [from, to] of [[0, 3], [18, 22], [37, 40]]) {
    const width = (to - from) * 2, mid = from * 2 + width / 2 - half;
    scene.add(box(width, 0.05, size, 0x3d3f45, mid, 0.01, 0));
    scene.add(box(size, 0.05, width, 0x3d3f45, 0, 0.02, mid));
  }
  list.forEach((b, i) => {
    const group = new THREE.Group();
    walls[i] = new THREE.Box3(new THREE.Vector3(b.x - b.w / 2 - 0.3, 0, b.z - b.d / 2 - 0.3), new THREE.Vector3(b.x + b.w / 2 + 0.3, b.layers + 0.5, b.z + b.d / 2 + 0.3));
    group.add(label(b.name, b.layers + 1.6));
    group.position.set(b.x, 0, b.z);
    scene.add(group);
    scene.add(box(1.8, 0.08, 1.8, 0xd8d0b0, b.doorX, 0.06, b.doorZ));
  });
}

// ---- destructible cells and rubble ----
// Every building is a 10 x 10 x layers grid of 1 m cells. One instanced mesh draws all
// solid cells and one draws all glass, so thousands of cells cost two draw calls.
const SIDE = 10;
let cellOffset: number[] = [];
let solid: THREE.InstancedMesh | undefined;
let glassCells: THREE.InstancedMesh | undefined;
let cellCodes: string[] = [];
const ROOF = new THREE.Color(0x4a3a36), GLASS = new THREE.Color(0x334455);
const hidden = new THREE.Matrix4().makeScale(0, 0, 0);
const spot = new THREE.Matrix4();
const tint = new THREE.Color();

function buildCells(sync: Sync) {
  let total = 0;
  cellOffset = buildings.map((b) => { const o = total; total += b.layers * SIDE * SIDE; return o; });
  const geometry = new THREE.BoxGeometry(1, 1, 1);
  solid = new THREE.InstancedMesh(geometry, new THREE.MeshLambertMaterial({ flatShading: true }), total);
  const glass = new THREE.MeshLambertMaterial({ color: 0xffffff, emissive: 0x000000, flatShading: true });
  windows.push(glass);
  glassCells = new THREE.InstancedMesh(geometry, glass, total);
  for (const m of [solid, glassCells]) {
    m.frustumCulled = false;
    for (let i = 0; i < total; i++) { m.setMatrixAt(i, hidden); m.setColorAt(i, GLASS); }
    scene.add(m);
  }
  cellCodes = buildings.map((b) => '0'.repeat(b.layers * SIDE * SIDE));
}

/** Show or hide one cell to match its digit. */
function setCell(bi: number, ci: number, code: string) {
  const b = buildings[bi];
  const slot = cellOffset[bi] + ci;
  const ix = ci % SIDE, iy = Math.floor(ci / (SIDE * SIDE)), iz = Math.floor(ci / SIDE) % SIDE;
  const mesh = code === '2' ? glassCells! : solid!;
  const other = code === '2' ? solid! : glassCells!;
  other.setMatrixAt(slot, hidden);
  other.instanceMatrix.needsUpdate = true;
  if (code === '0') mesh.setMatrixAt(slot, hidden);
  else {
    mesh.setMatrixAt(slot, spot.makeTranslation(b.x - SIDE / 2 + ix + 0.5, iy + 0.5, b.z - SIDE / 2 + iz + 0.5));
    mesh.setColorAt(slot, code === '3' ? ROOF : code === '2' ? GLASS : tint.setHex(b.color));
    if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
  }
  mesh.instanceMatrix.needsUpdate = true;
}

function applyCells(codes: string[]) {
  codes.forEach((code, bi) => {
    const old = cellCodes[bi];
    for (let ci = 0; ci < code.length; ci++) if (code[ci] !== old[ci]) setCell(bi, ci, code[ci]);
    cellCodes[bi] = code;
  });
}

const DEBRIS_MAX = 700;
const chunkMesh = new THREE.InstancedMesh(new THREE.BoxGeometry(0.7, 0.7, 0.7), new THREE.MeshLambertMaterial({ flatShading: true }), DEBRIS_MAX);
chunkMesh.frustumCulled = false;
for (let i = 0; i < DEBRIS_MAX; i++) { chunkMesh.setMatrixAt(i, hidden); chunkMesh.setColorAt(i, GLASS); }
scene.add(chunkMesh);
const chunkSlot = new Map<number, number>();
const freeSlots: number[] = Array.from({ length: DEBRIS_MAX }, (_, i) => DEBRIS_MAX - 1 - i);
const chunkPos = new THREE.Vector3(), chunkRot = new THREE.Quaternion(), chunkScale = new THREE.Vector3(1, 1, 1);

function upsertDebris([id, x, y, z, qx, qy, qz, qw, color]: DebrisRow) {
  let slot = chunkSlot.get(id);
  if (slot === undefined) {
    slot = freeSlots.pop();
    if (slot === undefined) return;
    chunkSlot.set(id, slot);
    chunkMesh.setColorAt(slot, tint.setHex(color));
    chunkMesh.instanceColor!.needsUpdate = true;
  }
  chunkMesh.setMatrixAt(slot, spot.compose(chunkPos.set(x, y, z), chunkRot.set(qx, qy, qz, qw), chunkScale));
  chunkMesh.instanceMatrix.needsUpdate = true;
}

function applySync(s: Sync) {
  if (!solid) buildCells(s);
  applyCells(s.cells);
  s.ruined.forEach((r, i) => { if (r) walls[i] = new THREE.Box3(); });
  const keep = new Set(s.debris.map((d) => d[0]));
  for (const [id, slot] of chunkSlot)
    if (!keep.has(id)) { chunkMesh.setMatrixAt(slot, hidden); chunkSlot.delete(id); freeSlots.push(slot); }
  s.debris.forEach(upsertDebris);
}

// ---- people and crates ----
const activityColor: Record<Activity, number> = {
  wander: 0x5ec26a, work: 0x4a86e8, eat: 0xf0a030, sleep: 0x8a6ad0, shelter: 0xaab4bc,
};

interface Person extends PersonMesh { umbrella: THREE.Mesh; target: THREE.Vector3 }

function person(): Person {
  const mesh = personMesh();
  const umbrella = new THREE.Mesh(new THREE.ConeGeometry(0.8, 0.35, 7), mat(0xc03848));
  umbrella.position.y = 2.2;
  umbrella.visible = false;
  mesh.group.add(umbrella);
  scene.add(mesh.group);
  return { ...mesh, umbrella, target: new THREE.Vector3() };
}

interface Car extends CarMesh { target: THREE.Vector3; heading: number; open: boolean }

const npcs: Person[] = [];
const cars: Car[] = [];
const crates: THREE.Mesh[] = [];
let charges: Snapshot['charges'] = [];
const seenBlasts = new Set<number>();
const chargeMeshes: THREE.Mesh[] = [];
const flashes: { mesh: THREE.Mesh; born: number }[] = [];
const flashGeometry = new THREE.IcosahedronGeometry(1, 1);

function blastAt(x: number, y: number, z: number) {
  const mesh = new THREE.Mesh(flashGeometry, new THREE.MeshBasicMaterial({ color: 0xffb040, transparent: true, opacity: 0.9, depthWrite: false }));
  mesh.position.set(x, y, z);
  scene.add(mesh);
  flashes.push({ mesh, born: performance.now() });
  shake = 1;
}
let shake = 0;
const paint = [0xb83a3a, 0x3a62b8, 0xd8d8d0, 0x2f7a52, 0xc8a030, 0x6a6a74, 0x7a3a78, 0x2a8a98, 0xc86a2a, 0x39394a];
/** One gem per connected viewer, with their name under it. */
const gems = new Map<number, THREE.Group>();

const beacon = new THREE.Mesh(
  new THREE.CylinderGeometry(1.1, 1.1, 14, 8, 1, true),
  new THREE.MeshBasicMaterial({ color: 0xffe040, transparent: true, opacity: 0.35, side: THREE.DoubleSide, depthWrite: false }),
);
beacon.visible = false;
scene.add(beacon);

const RAIN = 1500;
const drops = new Float32Array(RAIN * 3).map((_, i) => (i % 3 === 1 ? Math.random() * 30 : Math.random() * 60 - 30));
const rainGeometry = new THREE.BufferGeometry();
rainGeometry.setAttribute('position', new THREE.BufferAttribute(drops, 3));
const rain = new THREE.Points(rainGeometry, new THREE.PointsMaterial({ color: 0xbcd4ff, size: 0.15 }));
rain.visible = false;
rain.frustumCulled = false;
scene.add(rain);

// ---- network ----
let socket: WebSocket;
let myId = -1;
let myName = new URLSearchParams(location.search).get('name') ?? 'Player';
let latest: Snapshot | undefined;
let you: Extract<ServerMsg, { type: 'you' }> | undefined;
let selected = -1;
const log: string[] = [];

/** Returns true if the message actually went out. */
function send(m: ClientMsg): boolean {
  if (socket?.readyState !== WebSocket.OPEN) return false;
  socket.send(JSON.stringify(m));
  return true;
}

function connect() {
  const scheme = location.protocol === 'https:' ? 'wss' : 'ws';
  socket = new WebSocket(`${scheme}://${location.host}/ws?name=${encodeURIComponent(myName)}`);
  socket.onmessage = (e) => handle(JSON.parse(e.data) as ServerMsg);
  socket.onclose = () => {
    $('status').textContent = 'Disconnected. Retrying…';
    lastSent = '';
    gems.forEach((g) => scene.remove(g));
    gems.clear();
    latest = you = undefined;
    setTimeout(connect, 1500);
  };
}

let built = false;
function handle(m: ServerMsg) {
  if (m.type === 'welcome') {
    myId = m.id;
    myName = m.name;
    if (!built) buildCity(m.city.size, m.city.buildings);
    built = true;
  } else if (m.type === 'sync') {
    applySync(m);
  } else if (m.type === 'snapshot') {
    apply(m);
  } else if (m.type === 'you') {
    you = m;
    drawStatus();
  } else if (m.type === 'event') {
    say(m.text);
  } else {
    drawInspector(m);
  }
}

function say(text: string) {
  log.push(text);
  if (log.length > 4) log.shift();
  $('log').innerHTML = log.map(esc).join('<br>');
}

function apply(s: Snapshot) {
  const first = !latest;
  latest = s;
  if (solid) for (const [bi, ci] of s.cellsGone) if (cellCodes[bi][ci] !== '0') {
    setCell(bi, ci, '0');
    cellCodes[bi] = cellCodes[bi].slice(0, ci) + '0' + cellCodes[bi].slice(ci + 1);
  }
  s.debris.forEach(upsertDebris);
  charges = s.charges;
  for (const [id, x, y, z] of s.blasts) if (!seenBlasts.has(id)) {
    seenBlasts.add(id);
    blastAt(x, y, z);
    if (focus.distanceTo(new THREE.Vector3(x, y, z)) < 40) pad.rumble('long');
  }
  s.npcs.forEach(([x, z, activity, hidden], i) => {
    const p = (npcs[i] ??= person());
    p.target.set(x, 0, z);
    if (!p.group.visible || first) p.group.position.copy(p.target);
    p.group.visible = !hidden;
    p.tint.color.setHex(activityColor[activity]);
    p.umbrella.visible = s.weather === 'rain';
  });
  s.cars.forEach(([x, z, heading, open, engine], i) => {
    let c = cars[i];
    if (!c) {
      c = cars[i] = { ...carMesh(paint[i % paint.length]), target: new THREE.Vector3(), heading, open };
      c.group.position.set(x, 0, z);
      c.group.rotation.y = heading;
      scene.add(c.group);
    }
    c.target.set(x, 0, z);
    c.heading = heading;
    c.open = open;
    c.lamps?.emissive.setHex(engine ? 0xffee99 : 0x000000);
  });
  const present = new Set(s.viewers.map((v) => v.id));
  for (const [id, g] of gems) if (!present.has(id)) { scene.remove(g); gems.delete(id); }
  for (const v of s.viewers) {
    if (gems.has(v.id)) continue;
    const g = gem(v.id === myId ? 0xffa820 : 0x30c8d8);
    if (v.id !== myId) g.add(label(v.name, 0.9));
    gems.set(v.id, g);
    scene.add(g);
  }
  s.crates.forEach(([x, y, z, qx, qy, qz, qw], i) => {
    if (!crates[i]) scene.add((crates[i] = box(1, 1, 1, 0xa9773f)));
    crates[i].position.set(x, y, z);
    crates[i].quaternion.set(qx, qy, qz, qw);
  });
}

// ---- HUD ----
const bar = (v: number) => `<span class="bar"><i style="width:${Math.round(v)}%"></i></span>`;

function drawStatus() {
  if (!latest || !you) return;
  const h = Math.floor(latest.hour), min = Math.floor((latest.hour - h) * 60);
  const time = `${String(h).padStart(2, '0')}:${String(min).padStart(2, '0')}`;
  const p = you.person;
  const parcel = you.delivery === null ? 'none' : `parcel for ${buildings[you.delivery].name}`;
  const where = you.car
    ? `Engine ${you.car.engine ? 'on' : 'off'} · <b>${you.car.gear}</b> · ${Math.round(Math.abs(you.car.speed) * 3.6)} km/h`
    : you.inside ? `Inside ${esc(you.inside)}` : 'On foot';
  const html = `<b>Day ${latest.day} · ${time} · ${latest.weather}</b><br>
    You are <b>${esc(p.name)}</b><br>$${p.money.toFixed(0)} · ${esc(parcel)}<br>
    Hunger ${bar(p.hunger)}<br>Energy ${bar(p.energy)}<br>${where}<br>`;
  let text = $('status').querySelector('div');
  if (!text) {
    // Buttons are created once so redraws do not swallow clicks.
    $('status').innerHTML = '<div></div>Speed ';
    text = $('status').querySelector('div')!;
    for (const v of [1, 4, 16]) {
      const b = document.createElement('button');
      b.textContent = `${v}×`;
      b.dataset.speed = String(v);
      b.onclick = () => { send({ type: 'speed', value: v }); b.blur(); };
      $('status').appendChild(b);
    }
  }
  text.innerHTML = html;
  for (const b of $('status').querySelectorAll('button'))
    b.classList.toggle('on', Number(b.dataset.speed) === latest.speed);
  $('mind').innerHTML = `<em>“${esc(p.thought)}”</em><br>${who(p)}Home: ${esc(p.home)}<br>Job: ${esc(p.job)}<br>${story(p)}`;
}

function who(p: PersonView) {
  const mood = p.mood === undefined ? '' : `Mood ${p.mood.toFixed(0)}/100<br>`;
  const per = p.persona ? `${esc(p.persona.label)}<br>Free time: ${esc(p.persona.passion)}<br>` : '';
  return mood + per;
}

function story(p: PersonView) {
  const list = (items: string[], none: string) => `<ul>${(items.length ? items : [none]).map((i) => `<li>${esc(i)}</li>`).join('')}</ul>`;
  return `People:${list(p.friends.map(([f, v]) => `${f} (${v.toFixed(0)})`), 'nobody yet')}
    Remembers:${list([...p.memory].reverse(), 'nothing yet')}`;
}

const inspectorText = $('inspector').querySelector('div')!;
const possessButton = $('inspector').querySelector('button')!;

function closeInspector() {
  selected = -1;
  $('inspector').style.display = 'none';
}

function possess() {
  if (selected < 0) return;
  send({ type: 'possess', id: selected });
  closeInspector();
}
possessButton.onclick = () => { possess(); possessButton.blur(); };

function drawInspector(n: PersonView) {
  if (n.id !== selected) return;
  $('inspector').style.display = 'block';
  possessButton.style.display = n.possessed ? 'none' : '';
  inspectorText.innerHTML = `<b>${esc(n.name)}</b> (${n.activity})<br><em>“${esc(n.thought)}”</em><br>
    Hunger ${bar(n.hunger)}<br>Energy ${bar(n.energy)}<br>$${n.money.toFixed(0)}<br>
    ${who(n)}Home: ${esc(n.home)}<br>Job: ${esc(n.job)}<br>${story(n)}`;
}
setInterval(() => selected >= 0 && send({ type: 'inspect', id: selected }), 500);

// ---- input and camera ----
const keys = new Set<string>();
const views = ['third person', 'through their eyes', 'whole town'] as const;
let view = 0;
let yaw = 0, pitch = 0.35, zoom = 9, lastSent = '', lastDrag = 0;
addEventListener('keydown', (e) => {
  if (e.code === 'Space' || e.code.startsWith('Arrow')) e.preventDefault();
  keys.add(e.code);
  if (e.repeat) return;
  if (e.code === 'KeyE') send({ type: 'interact' });
  if (e.code === 'KeyF') send({ type: 'engine' });
  if (e.code === 'KeyG') send({ type: 'shift' });
  if (e.code === 'KeyP') possess();
  if (e.code === 'KeyX') send({ type: 'charge' });
  if (e.code === 'KeyV') { view = (view + 1) % views.length; say(`Camera: ${views[view]}`); }
  if (e.code === 'Escape') closeInspector();
});
addEventListener('keyup', (e) => keys.delete(e.code));
addEventListener('blur', () => keys.clear());
addEventListener('wheel', (e) => (zoom = THREE.MathUtils.clamp(zoom + e.deltaY * 0.01, 3, 25)), { passive: true });

const ray = new THREE.Raycaster();
const canvas = renderer.domElement;
let press: { x: number; y: number; moved: number } | undefined;
canvas.addEventListener('pointerdown', (e) => {
  press = { x: e.clientX, y: e.clientY, moved: 0 };
  canvas.setPointerCapture(e.pointerId);
});
canvas.addEventListener('pointermove', (e) => {
  if (!press) return;
  const dx = e.clientX - press.x, dy = e.clientY - press.y;
  press.x = e.clientX;
  press.y = e.clientY;
  press.moved += Math.abs(dx) + Math.abs(dy);
  if (press.moved < 5) return;
  yaw -= dx * 0.006;
  pitch = THREE.MathUtils.clamp(pitch + dy * 0.004, -0.5, 1.3);
  lastDrag = performance.now();
});
canvas.addEventListener('pointercancel', () => (press = undefined));
canvas.addEventListener('pointerup', (e) => {
  const click = press && press.moved < 5;
  press = undefined;
  if (!click) return;
  ray.setFromCamera(new THREE.Vector2((e.clientX / innerWidth) * 2 - 1, -(e.clientY / innerHeight) * 2 + 1), camera);
  // Pick the visible person closest to the click ray; forgiving for small targets.
  const mine = latest?.viewers.find((v) => v.id === myId)?.person;
  let best = -1, bestDistance = 1.2;
  npcs.forEach((p, i) => {
    if (!p.group.visible || i === mine) return;
    const d = ray.ray.distanceToPoint(p.group.position.clone().setY(1));
    if (d < bestDistance) { best = i; bestDistance = d; }
  });
  if (best < 0) return closeInspector();
  selected = best;
  send({ type: 'inspect', id: best });
});

// ---- gamepad ----
const pad = new Pad();
let padFrame: PadFrame = pad.poll();
const ring = new THREE.Mesh(
  new THREE.RingGeometry(0.7, 0.9, 32).rotateX(-Math.PI / 2),
  new THREE.MeshBasicMaterial({ color: 0xffe066, side: THREE.DoubleSide, depthTest: false, transparent: true, opacity: 0.9 }),
);
ring.visible = false;
ring.renderOrder = 10;
scene.add(ring);
let padWasConnected = false;

/** Cycle the inspected person through the nearest ones; wraps around. */
function cycleTarget(step: 1 | -1) {
  const mine = latest?.viewers.find((v) => v.id === myId)?.person;
  if (mine === undefined || !npcs[mine]) return;
  const from = npcs[mine].group.position;
  const near = npcs
    .map((p, i) => ({ i, d: p.group.position.distanceTo(from), ok: p.group.visible && i !== mine }))
    .filter((c) => c.ok && c.d < 40)
    .sort((a, b) => a.d - b.d);
  if (!near.length) return;
  const at = near.findIndex((c) => c.i === selected);
  const next = near[(at < 0 ? (step > 0 ? 0 : near.length - 1) : (at + step + near.length) % near.length)].i;
  selected = next;
  send({ type: 'inspect', id: next });
  pad.rumble('short');
}

function handlePad(dt: number) {
  padFrame = pad.poll();
  const p = padFrame;
  if (p.connected !== padWasConnected) {
    padWasConnected = p.connected;
    say(p.connected ? 'Controller connected' : 'Controller disconnected');
  }
  if (!p.connected) return;
  // Right stick orbits the camera; counts as looking around so car-follow waits.
  if (p.look[0] || p.look[1]) {
    yaw -= p.look[0] * dt * 2.8;
    pitch = THREE.MathUtils.clamp(pitch + p.look[1] * dt * 1.8, -0.5, 1.3);
    lastDrag = performance.now();
  }
  if (p.pressed(BUTTON.LB)) cycleTarget(-1);
  if (p.pressed(BUTTON.RB)) cycleTarget(1);
  if (p.pressed(BUTTON.B)) {
    if (selected >= 0) closeInspector();
    else if (you?.car) send({ type: 'interact' });
  }
  if (p.pressed(BUTTON.A)) {
    send({ type: you?.car ? 'engine' : 'interact' });
    pad.rumble('short');
  }
  if (p.pressed(BUTTON.X) && !you?.car) send({ type: 'charge' });
  if (p.pressed(BUTTON.Y)) {
    if (you?.car) send({ type: 'shift' });
    else if (selected >= 0) possess();
  }
  if (p.pressed(BUTTON.L3) || p.pressed(BUTTON.R3)) { view = (view + 1) % views.length; say(`Camera: ${views[view]}`); }
  if (p.pressed(BUTTON.LEFT)) send({ type: 'speed', value: 1 });
  if (p.pressed(BUTTON.RIGHT)) send({ type: 'speed', value: 4 });
  if (p.pressed(BUTTON.UP)) say("The Traveler's Trunk is not built yet");
}

function sendControls() {
  const axis = (plus: string, minus: string) => Number(keys.has(plus)) - Number(keys.has(minus));
  const pd = padFrame;
  let message: ClientMsg;
  if (you?.car) {
    message = {
      type: 'drive',
      throttle: Math.max(Number(keys.has('KeyW')), pd.throttle),
      brake: Math.max(Number(keys.has('KeyS')), pd.brake),
      steer: pd.move[0] || axis('KeyD', 'KeyA'),
      handbrake: keys.has('Space') || pd.held(BUTTON.X),
    };
  } else {
    // Rotate by the camera's heading so W always means "away from the camera".
    const forward = pd.move[1] ? -pd.move[1] : axis('KeyW', 'KeyS');
    const right = pd.move[0] || axis('KeyD', 'KeyA');
    message = {
      type: 'walk',
      x: +(-Math.sin(yaw) * forward + Math.cos(yaw) * right).toFixed(2),
      z: +(-Math.cos(yaw) * forward - Math.sin(yaw) * right).toFixed(2),
    };
  }
  // Include who you are, so keys still held after a switch are sent to the new body.
  const key = JSON.stringify([message, you?.person.id]);
  if (key !== lastSent && send(message)) lastSent = key;
}

/** Shorten the camera boom so a building never sits between you and the camera. */
const boom = new THREE.Ray(), hit = new THREE.Vector3();
function clearDistance(from: THREE.Vector3, direction: THREE.Vector3, wanted: number) {
  boom.set(from, direction);
  let best = wanted;
  for (const wall of walls)
    if (!wall.containsPoint(from) && boom.intersectBox(wall, hit)) best = Math.min(best, from.distanceTo(hit) - 0.2);
  return Math.max(best, 1.2);
}

// ---- frame loop ----
const clock = new THREE.Clock();
const night = new THREE.Color(0x0c1230), day = new THREE.Color(0x8fbbe0), grey = new THREE.Color(0x77808a);
const focus = new THREE.Vector3(), head = new THREE.Vector3(), direction = new THREE.Vector3();
let focusedPerson = -1;

/** Where a person is right now: their body, their car, or the door they went through. */
function whereabouts(i: number): { at: THREE.Vector3; height: number } {
  const p = npcs[i];
  if (you && you.person.id === i && you.car) return { at: cars[you.car.index].group.position, height: 2.3 };
  if (p.group.visible) return { at: p.group.position, height: 2.4 };
  const car = cars.find((c) => c.target.distanceTo(p.target) < 0.3);
  return car ? { at: car.group.position, height: 2.3 } : { at: p.target, height: 2.4 };
}

function updateCamera(dt: number, blend: number) {
  const mine = latest?.viewers.find((v) => v.id === myId)?.person;
  if (mine === undefined) return;
  const { at } = whereabouts(mine);
  // Cut straight to a newly possessed person instead of flying across town.
  if (mine !== focusedPerson) { focus.copy(at); focusedPerson = mine; }
  focus.lerp(at, blend);

  const car = you?.car && you.person.id === mine ? cars[you.car.index] : undefined;
  if (car && performance.now() - lastDrag > 1500) {
    // Settle in behind the car unless the player is looking around.
    const behind = car.group.rotation.y + Math.PI;
    yaw += Math.atan2(Math.sin(behind - yaw), Math.cos(behind - yaw)) * Math.min(1, dt * 4);
  }
  yaw += (Number(keys.has('ArrowLeft')) - Number(keys.has('ArrowRight'))) * dt * 2;

  npcs[mine].group.visible &&= view !== 1;
  if (view === 1) {
    camera.position.set(focus.x, car ? 1.38 : 1.65, focus.z);
    camera.lookAt(focus.x - Math.sin(yaw) * Math.cos(pitch - 0.3), camera.position.y - Math.sin(pitch - 0.3), focus.z - Math.cos(yaw) * Math.cos(pitch - 0.3));
    return;
  }
  const wanted = view === 2 ? zoom * 8 : zoom + (car ? 3 : 0);
  let elevation = view === 2 ? 0.95 : THREE.MathUtils.clamp(pitch, 0.05, 1.3);
  head.set(focus.x, 1.7, focus.z);
  const aim = () => direction.set(Math.sin(yaw) * Math.cos(elevation), Math.sin(elevation), Math.cos(yaw) * Math.cos(elevation));
  let distance = wanted;
  if (view === 0) {
    // With a wall behind you, rise over it rather than crushing into the character's head.
    distance = clearDistance(head, aim(), wanted);
    while (distance < Math.min(wanted, 5) && elevation < 1.3) {
      elevation = Math.min(1.3, elevation + 0.1);
      distance = clearDistance(head, aim(), wanted);
    }
  }
  aim();
  camera.position.copy(head).addScaledVector(direction, distance);
  camera.lookAt(head);
}

renderer.setAnimationLoop(() => {
  const dt = Math.min(clock.getDelta(), 0.1);
  handlePad(dt);
  sendControls();
  const ringed = selected >= 0 ? npcs[selected] : undefined;
  ring.visible = !!ringed?.group.visible;
  if (ringed) ring.position.set(ringed.group.position.x, 0.05, ringed.group.position.z);

  const blend = 1 - Math.exp(-dt * 14);
  for (const p of npcs) {
    const before = p.group.position.clone();
    p.group.position.lerp(p.target, blend);
    const move = p.group.position.clone().sub(before);
    if (move.lengthSq() > 1e-5) p.group.rotation.y = Math.atan2(move.x, move.z);
  }
  for (const c of cars) {
    c.group.position.lerp(c.target, blend);
    const turn = c.heading - c.group.rotation.y;
    c.group.rotation.y += Math.atan2(Math.sin(turn), Math.cos(turn)) * blend;
    if (c.door) c.door.rotation.y = THREE.MathUtils.lerp(c.door.rotation.y, c.open ? -1.15 : 0, blend * 0.6);
  }
  // In first person your own body is hidden; restore it before deciding again.
  npcs.forEach((p, i) => (p.group.visible = latest ? !latest.npcs[i][3] : false));
  updateCamera(dt, blend);
  for (const v of latest?.viewers ?? []) {
    const g = gems.get(v.id);
    if (!g || !npcs[v.person]) continue;
    const { at, height } = whereabouts(v.person);
    g.position.set(at.x, height + 0.35 + Math.sin(clock.elapsedTime * 2.5) * 0.08, at.z);
    g.rotation.y += dt * 1.8;
    g.visible = !(v.id === myId && view === 1);
  }

  if (latest) {
    // 0 at night, 1 in daylight, with dawn 5-7 and dusk 18-20.
    const h = latest.hour;
    const light = THREE.MathUtils.clamp(Math.min((h - 5) / 2, (20 - h) / 2), 0, 1);
    sky.copy(night).lerp(latest.weather === 'sun' ? day : grey, light);
    fog.color.copy(sky);
    fog.near = latest.weather === 'fog' ? 12 : 60;
    fog.far = latest.weather === 'fog' ? 65 : 190;
    ambient.intensity = 0.45 + light * 0.9;
    sun.intensity = light * (latest.weather === 'sun' ? 1.5 : 0.5);
    for (const w of windows) w.emissive.setHex(light < 0.5 ? 0xc09030 : 0x000000);
    rain.visible = latest.weather === 'rain';
  }
  // Planted charges blink faster as the fuse runs down.
  while (chargeMeshes.length < charges.length) {
    const m = box(0.5, 0.35, 0.5, 0xcc2020);
    scene.add(m);
    chargeMeshes.push(m);
  }
  chargeMeshes.forEach((m, i) => {
    const c = charges[i];
    m.visible = !!c;
    if (!c) return;
    m.position.set(c[0], 0.2, c[1]);
    (m.material as THREE.MeshLambertMaterial).emissive.setHex(Math.sin(clock.elapsedTime * (6 + (3 - c[2]) * 6)) > 0 ? 0xff2200 : 0x000000);
  });
  for (let i = flashes.length - 1; i >= 0; i--) {
    const age = (performance.now() - flashes[i].born) / 1000;
    const f = flashes[i].mesh;
    if (age > 0.7) { scene.remove(f); (f.material as THREE.Material).dispose(); flashes.splice(i, 1); continue; }
    f.scale.setScalar(1 + age * 14);
    (f.material as THREE.MeshBasicMaterial).opacity = 0.9 * (1 - age / 0.7);
  }
  if (shake > 0) {
    camera.position.x += (Math.random() - 0.5) * shake * 0.5;
    camera.position.y += (Math.random() - 0.5) * shake * 0.5;
    shake = Math.max(0, shake - dt * 2.5);
  }
  if (rain.visible) {
    for (let i = 1; i < drops.length; i += 3) drops[i] = (drops[i] - 22 * dt + 30) % 30;
    rainGeometry.attributes.position.needsUpdate = true;
    rain.position.set(focus.x, 0, focus.z);
  }
  const target = you?.delivery != null ? buildings[you.delivery] : undefined;
  beacon.visible = !!target;
  if (target) beacon.position.set(target.doorX, 7, target.doorZ);

  renderer.render(scene, camera);
});

// Models first, so people and cars are built with them.
loadModels(say).then(connect);
