// Placeholder meshes, replaced by your .glb files when models/manifest.json names them.
import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { clone } from 'three/examples/jsm/utils/SkeletonUtils.js';

interface Entry { file: string; scale?: number; turn?: number; lift?: number }
type Slot = 'person' | 'car';

export const mat = (color: number) => new THREE.MeshLambertMaterial({ color, flatShading: true });
export const box = (w: number, h: number, d: number, color: number, x = 0, y = 0, z = 0) => {
  const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), mat(color));
  m.position.set(x, y, z);
  return m;
};

const custom: Partial<Record<Slot, THREE.Object3D>> = {};

export async function loadModels(warn: (text: string) => void) {
  let manifest: Partial<Record<Slot, Entry | null>>;
  try {
    manifest = await (await fetch('/models/manifest.json')).json();
  } catch {
    return warn('models/manifest.json is missing or not valid JSON.');
  }
  for (const slot of ['person', 'car'] as const) {
    const entry = manifest[slot];
    if (!entry) continue;
    try {
      const { scene } = await new GLTFLoader().loadAsync(`/models/${encodeURIComponent(entry.file)}`);
      scene.scale.setScalar(entry.scale ?? 1);
      scene.rotation.y = THREE.MathUtils.degToRad(entry.turn ?? 0);
      scene.position.y = entry.lift ?? 0;
      custom[slot] = scene;
    } catch {
      warn(`Could not load model ${entry.file}; using the placeholder.`);
    }
  }
}

export interface PersonMesh { group: THREE.Group; tint: THREE.MeshLambertMaterial }

export function personMesh(): PersonMesh {
  const group = new THREE.Group();
  const tint = mat(0xffffff);
  if (custom.person) {
    group.add(clone(custom.person));
    // Your model keeps its own colours; a ring at the feet shows the activity.
    const ring = new THREE.Mesh(new THREE.RingGeometry(0.45, 0.6, 12), tint);
    ring.rotation.x = -Math.PI / 2;
    ring.position.y = 0.08;
    group.add(ring);
  } else {
    const body = new THREE.Mesh(new THREE.BoxGeometry(0.7, 1.1, 0.45), tint);
    body.position.y = 0.75;
    group.add(body, box(0.45, 0.45, 0.45, 0xe8b890, 0, 1.55, 0));
  }
  return { group, tint };
}

export interface CarMesh { group: THREE.Group; door: THREE.Object3D | undefined; lamps: THREE.MeshLambertMaterial | undefined }

export function carMesh(color: number): CarMesh {
  const group = new THREE.Group();
  if (custom.car) {
    const model = clone(custom.car);
    group.add(model);
    return { group, door: model.getObjectByName('door_driver'), lamps: undefined };
  }
  group.add(box(1.9, 0.65, 4.2, color, 0, 0.65, 0));
  group.add(box(1.7, 0.6, 2.0, 0x223040, 0, 1.25, -0.25), box(1.75, 0.08, 1.7, color, 0, 1.58, -0.3));
  for (const x of [-0.95, 0.95]) for (const z of [-1.35, 1.35]) group.add(box(0.28, 0.65, 0.7, 0x111114, x, 0.33, z));
  const lamps = new THREE.MeshLambertMaterial({ color: 0xddddbb });
  for (const x of [-0.6, 0.6]) {
    const lamp = new THREE.Mesh(new THREE.BoxGeometry(0.35, 0.2, 0.08), lamps);
    lamp.position.set(x, 0.72, 2.12);
    group.add(lamp, box(0.35, 0.16, 0.08, 0xaa2020, x, 0.72, -2.12));
  }
  // Driver's door, hinged at its front edge.
  const door = new THREE.Group();
  door.position.set(0.98, 0.8, 0.65);
  door.add(box(0.07, 0.8, 1.2, color, 0, 0, -0.6), box(0.09, 0.06, 0.2, 0x111114, 0, 0.1, -1));
  group.add(door);
  return { group, door, lamps };
}

/** A cut gem that floats over whoever is possessed. */
export function gem(color: number) {
  const m = new THREE.MeshLambertMaterial({ color, emissive: color, emissiveIntensity: 0.45, flatShading: true });
  const group = new THREE.Group();
  const crown = new THREE.Mesh(new THREE.CylinderGeometry(0.22, 0.4, 0.18, 6), m);
  crown.position.y = 0.09;
  const point = new THREE.Mesh(new THREE.ConeGeometry(0.4, 0.42, 6), m);
  point.rotation.x = Math.PI;
  point.position.y = -0.21;
  group.add(crown, point);
  return group;
}
