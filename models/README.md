# Your models

Put `.glb` files here and name them in `manifest.json`, then reload the browser.
No rebuild is needed.

    {
      "person": { "file": "person.glb", "scale": 1.0, "turn": 0, "lift": 0 },
      "car":    { "file": "car.glb",    "scale": 1.0, "turn": 0, "lift": 0 }
    }

- `turn` is degrees around the vertical axis. Models should face +Z; use 180 if yours faces backwards.
- `lift` moves the model up (metres) if its origin is not at ground level.
- Sizes to aim for: person 1.8 m tall; car 1.9 wide, 4.2 long. Collision shapes stay these sizes.
- A car mesh named `door_driver`, with its origin on the front hinge, will swing open.
- Animations in the file are not played yet.
- Use self-contained `.glb`. Draco, Meshopt and KTX2 compression are not set up yet.

Only use models you made or have the right to use. Models ripped from commercial games
(for example PlayStation titles) are not safe to ship.

Buildings are made of destructible 1 m cells, not models, so they cannot be replaced by a model yet.
