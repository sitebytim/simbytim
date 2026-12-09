// The client only draws what the server says and sends key presses.
import * as THREE from 'three';
import type { Activity, Building, ClientMsg, ServerMsg } from '../../shared/protocol';

type Snapshot = Extract<ServerMsg, { type: 'snapshot' }>;

const $ = (id: string) => document.getElementById(id)!;
// Names are filtered server-side, but never put server strings into HTML unescaped.
const esc = (s: string) => s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

// ---- scene ----
const renderer = new THREE.WebGLRenderer({ antialias: false });
document.body.appendChild(renderer.domElement);
const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera(55, 1, 0.5, 500);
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

const mat = (color: number) => new THREE.MeshLambertMaterial({ color, flatShading: true });
const box = (w: number, h: number, d: number, color: number, x = 0, y = 0, z = 0) => {
  const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), mat(color));
  m.position.set(x, y, z);
  return m;
};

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
  for (const b of list) {
    const group = new THREE.Group();
    group.add(box(b.w, b.h, b.d, b.color, 0, b.h / 2, 0));
    group.add(box(b.w + 0.4, 0.35, b.d + 0.4, 0x4a3a36, 0, b.h + 0.17, 0));
    const glass = new THREE.MeshLambertMaterial({ color: 0x334455, emissive: 0x000000 });
    windows.push(glass);
    for (let y = 1.6; y < b.h - 0.4; y += 2.4)
      for (const x of [-3, 0, 3])
        for (const side of [-1, 1]) {
          const w = new THREE.Mesh(new THREE.BoxGeometry(1.2, 1, 0.1), glass);
          w.position.set(x, y, side * (b.d / 2 + 0.03));
          group.add(w);
        }
    group.add(label(b.name, b.h + 1.6));
    group.position.set(b.x, 0, b.z);
    scene.add(group);
    scene.add(box(1.8, 0.08, 1.8, 0xd8d0b0, b.doorX, 0.06, b.doorZ));
  }
}

// ---- people and crates ----
const activityColor: Record<Activity, number> = {
  wander: 0x5ec26a, work: 0x4a86e8, eat: 0xf0a030, sleep: 0x8a6ad0, shelter: 0xaab4bc,
};

interface Person { group: THREE.Group; body: THREE.Mesh; umbrella: THREE.Mesh; target: THREE.Vector3 }

function person(color: number): Person {
  const group = new THREE.Group();
  const body = box(0.7, 1.1, 0.45, color, 0, 0.75, 0);
  group.add(body, box(0.45, 0.45, 0.45, 0xe8b890, 0, 1.55, 0));
  const umbrella = new THREE.Mesh(new THREE.ConeGeometry(0.8, 0.35, 7), mat(0xc03848));
  umbrella.position.y = 2.2;
  umbrella.visible = false;
  group.add(umbrella);
  scene.add(group);
  return { group, body, umbrella, target: new THREE.Vector3() };
}

const npcs: Person[] = [];
const players = new Map<number, Person>();
const crates: THREE.Mesh[] = [];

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
  if (socket.readyState !== WebSocket.OPEN) return false;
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
  } else if (m.type === 'snapshot') {
    apply(m);
  } else if (m.type === 'you') {
    you = m;
    drawStatus();
  } else if (m.type === 'event') {
    log.push(m.text);
    if (log.length > 4) log.shift();
    $('log').innerHTML = log.map(esc).join('<br>');
  } else {
    drawInspector(m);
  }
}

function apply(s: Snapshot) {
  const first = !latest;
  latest = s;
  s.npcs.forEach(([x, z, activity, inside], i) => {
    const p = (npcs[i] ??= person(0xffffff));
    p.target.set(x, 0, z);
    if (!p.group.visible || first) p.group.position.copy(p.target);
    p.group.visible = !inside;
    (p.body.material as THREE.MeshLambertMaterial).color.setHex(activityColor[activity]);
    p.umbrella.visible = s.weather === 'rain';
  });
  const present = new Set(s.players.map((p) => p.id));
  for (const [id, p] of players) if (!present.has(id)) { scene.remove(p.group); players.delete(id); }
  for (const q of s.players) {
    let p = players.get(q.id);
    if (!p) {
      p = person(q.id === myId ? 0xff3355 : 0xffd040);
      p.group.add(label(q.name, 2.9));
      p.group.position.set(q.x, 0, q.z);
      players.set(q.id, p);
    }
    p.target.set(q.x, 0, q.z);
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
  const job = you.delivery === null ? 'none (visit the depot)' : `parcel for ${buildings[you.delivery].name}`;
  const html = `<b>Day ${latest.day} · ${time} · ${latest.weather}</b><br>
    ${esc(myName)} · $${you.wallet.toFixed(0)}<br>
    Hunger ${bar(you.hunger)}<br>Job: ${esc(job)}<br>
    Outdoors: ${latest.npcs.filter((n) => !n[3]).length} of ${latest.npcs.length}<br>
    Stock: ${latest.stock.map(([n, q]) => `${esc(n)} ${q}`).join(', ')}<br>`;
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
}

function drawInspector(n: Extract<ServerMsg, { type: 'npc' }>) {
  if (n.id !== selected) return;
  $('inspector').style.display = 'block';
  $('inspector').innerHTML = `<b>${esc(n.name)}</b> (${n.activity})<br>
    Hunger ${bar(n.hunger)}<br>Energy ${bar(n.energy)}<br>$${n.money.toFixed(0)}<br>
    Home: ${esc(n.home)}<br>Job: ${esc(n.job)}<br>
    Friends:<ul>${n.friends.map(([f, v]) => `<li>${esc(f)} (${v.toFixed(0)})</li>`).join('') || '<li>none yet</li>'}</ul>
    Memory:<ul>${[...n.memory].reverse().map((m) => `<li>${esc(m)}</li>`).join('') || '<li>nothing yet</li>'}</ul>`;
}
setInterval(() => selected >= 0 && send({ type: 'inspect', id: selected }), 500);

// ---- input ----
const keys = new Set<string>();
let yaw = 0, zoom = 38, lastSent = '';
addEventListener('keydown', (e) => {
  keys.add(e.code);
  if (e.code === 'KeyE' && !e.repeat) send({ type: 'interact' });
  if (e.code === 'Escape') { selected = -1; $('inspector').style.display = 'none'; }
});
addEventListener('keyup', (e) => keys.delete(e.code));
addEventListener('blur', () => keys.clear());
addEventListener('wheel', (e) => (zoom = THREE.MathUtils.clamp(zoom + e.deltaY * 0.02, 10, 90)), { passive: true });

const ray = new THREE.Raycaster();
renderer.domElement.addEventListener('click', (e) => {
  ray.setFromCamera(new THREE.Vector2((e.clientX / innerWidth) * 2 - 1, -(e.clientY / innerHeight) * 2 + 1), camera);
  // Pick the visible person closest to the click ray; forgiving for small targets.
  let best = -1, bestDistance = 1.2;
  npcs.forEach((p, i) => {
    if (!p.group.visible) return;
    const d = ray.ray.distanceToPoint(p.group.position.clone().setY(1));
    if (d < bestDistance) { best = i; bestDistance = d; }
  });
  selected = best;
  if (best < 0) $('inspector').style.display = 'none';
  else send({ type: 'inspect', id: best });
});

function sendMovement() {
  const forward = Number(keys.has('KeyW')) - Number(keys.has('KeyS'));
  const right = Number(keys.has('KeyD')) - Number(keys.has('KeyA'));
  // Rotate by the camera's heading so W always means "away from the camera".
  const x = +(-Math.sin(yaw) * forward + Math.cos(yaw) * right).toFixed(3);
  const z = +(-Math.cos(yaw) * forward - Math.sin(yaw) * right).toFixed(3);
  const key = `${x},${z}`;
  if (key !== lastSent && send({ type: 'input', x, z })) lastSent = key;
}

// ---- frame loop ----
const clock = new THREE.Clock();
const night = new THREE.Color(0x0c1230), day = new THREE.Color(0x8fbbe0), grey = new THREE.Color(0x77808a);
const focus = new THREE.Vector3();

renderer.setAnimationLoop(() => {
  const dt = Math.min(clock.getDelta(), 0.1);
  yaw += (Number(keys.has('ArrowLeft')) - Number(keys.has('ArrowRight'))) * dt * 2;
  sendMovement();

  const blend = 1 - Math.exp(-dt * 14);
  for (const p of [...npcs, ...players.values()]) {
    const before = p.group.position.clone();
    p.group.position.lerp(p.target, blend);
    const move = p.group.position.clone().sub(before);
    if (move.lengthSq() > 1e-5) p.group.rotation.y = Math.atan2(move.x, move.z);
  }

  const me = players.get(myId);
  if (me) focus.lerp(me.group.position, blend);
  camera.position.set(focus.x + Math.sin(yaw) * zoom, zoom * 0.85, focus.z + Math.cos(yaw) * zoom);
  camera.lookAt(focus.x, 1, focus.z);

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

connect();
