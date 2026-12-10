# Technical Development Roadmap
## From Concept to 50GB Disc

This is a **massive** project. To keep it achievable, we'll break it into 7 phases over an estimated **3–5 years** (for a small team) or **5–7 years** (solo dev). Each phase produces a playable milestone, so you can validate the concept early and iterate.

---

## 🛠️ Core Technology Stack (Locked In)

| Layer | Technology | Why |
| :--- | :--- | :--- |
| **Rendering** | Three.js + WebGPU (WebGL2 fallback) | Browser-native, massive ecosystem, PS2-style shaders are easy |
| **Physics** | Rapier (Rust → WASM) | Fast, deterministic, has official JS bindings |
| **Server** | Rust (Axum framework) | Tiny memory footprint, handles 50+ concurrent players on a $10 VPS |
| **Database** | SQLite (via `rusqlite`) | Single-file DB, trivial to backup/migrate, perfect for shard saves |
| **Networking** | WebSockets + WebRTC DataChannels | Reliable state + low-latency peer-assisted physics sync |
| **Build (Frontend)** | Vite + TypeScript | Fast dev cycles, great Three.js integration |
| **Build (Backend)** | Cargo (Rust) | Compiles to single binary, cross-platform |
| **Asset Pipeline** | glTF 2.0 + KTX2 (Basis compression) | Industry standard, 10x smaller than PNG textures |
| **Version Control** | Git + Git LFS | LFS handles the 50GB of assets cleanly |

---

## 📅 Phase 0: The "Ugly Prototype" (Months 1–3)

**Goal:** Prove the core fantasy works in a browser. No art, no polish — just systems talking to each other.

### Milestones
1. **Week 1-2:** Set up the monorepo (Turborepo or Nx) with:
   - `/client` (Vite + Three.js + TypeScript)
   - `/server` (Rust + Axum)
   - `/shared` (shared types between client/server)
2. **Week 3-4:** Get a colored cube moving in the browser via WASD, with a Rust server echoing position to a second browser tab.
3. **Week 5-8:** Implement Rapier physics. Make the cube push other cubes. Add a ground plane.
4. **Week 9-12:** Build the **"Agent Brain"** — a simple NPC that wanders, has a `needs` state (hunger, energy), and pathfinds to a "food" cube when hungry.

### Deliverable
A browser tab showing 10 cubes (NPCs) wandering around, bumping into each other, seeking food. Ugly but **the systems are talking**.

### Risk Check
- ❌ If WebGPU performance is bad → fall back to WebGL2
- ❌ If Rapier is too heavy → switch to a simpler custom physics
- ❌ If networking lags → drop WebRTC, stick with WebSockets only

---

## 📅 Phase 1: The Living City Core (Months 4–9)

**Goal:** A single, small, PS2-style neighborhood that feels alive.

### Milestones
1. **Procedural City Generator (Month 4-5):**
   - Grid-based lot system (like SimCity but smaller scale)
   - Modular building pieces (walls, roofs, windows) snap to grid
   - Seeded generation — same seed = same city
2. **NPC AI Expansion (Month 5-6):**
   - Needs matrix (The Sims style)
   - Schedule system (go to work, eat, sleep)
   - Memory system (remember last 10 interactions)
   - Social graph (relationship values between NPCs)
3. **Player Controls (Month 6-7):**
   - Third-person character controller
   - Vehicle entry/exit + driving physics
   - Interaction system (press E to talk/pick up/use)
4. **Basic Economy (Month 7-8):**
   - Player wallet
   - 3 shops with stock that depletes and restocks
   - Jobs: deliver packages for cash
5. **Day/Night + Weather (Month 8-9):**
   - 24-minute real-time = 1 in-game day
   - Simple weather: sun, rain, fog
   - NPCs react (open umbrellas, seek shelter)

### Deliverable
**"Neighborhood Alpha"** — A 4-block area with 50 NPCs living their lives. You can walk around, drive a car, take a delivery job, buy food. It's ugly but *alive*.

### Tech Debt to Track
- Asset pipeline not yet formalized (use placeholder cubes/textures)
- No save system yet
- No multiplayer yet

---

## 📅 Phase 2: The Destruction & Construction Engine (Months 10–15)

**Goal:** Make the world tactile and destructible. This is the "DAH2 / Teardown" layer.

### Milestones
1. **Voxel-Grid Structural System (Month 10-11):**
   - Each building is a 3D grid of "cells" (1m³ each)
   - Each cell has: material type, health, connections to neighbors
   - Load-bearing detection (remove a pillar → roof collapses)
2. **Damage Types (Month 11-12):**
   - Kinetic (ram with truck)
   - Thermal (fire spreads via adjacency graph)
   - Explosive (spherical erosion of cells)
   - Beam (UFO death ray — instant cell deletion)
3. **Debris Physics (Month 12-13):**
   - Destroyed cells spawn low-poly debris chunks
   - Use GPU instancing (10,000 chunks = 1 draw call)
   - Debris sleeps after 5 seconds to save CPU
4. **Construction Mode (Month 13-15):**
   - Grid-based building editor
   - Snap walls/floors/roofs
   - Plumbing/wiring routing (simple node graph)
   - Pre-made "catalog" buildings (drag-and-drop placement)

### Deliverable
You can buy a house, customize it, then drive a tank through it and watch it collapse cell-by-cell. Fire spreads realistically. The debris piles up and stays.

### Critical Performance Target
- 1,000 active debris chunks @ 60 FPS on a mid-range laptop
- 50 NPCs pathfinding around debris without hitches

---

## 📅 Phase 3: The Life Sim Layer (Months 16–22)

**Goal:** Make "boring" life activities actually fun. The Sims / Papers Please layer.

### Milestones
1. **Career System (Month 16-17):**
   - 6 careers: Handyman, Driver, Chef, Real Estate, Journalist, Office Worker
   - Each has a gameplay loop (not just a menu)
   - Skill progression through use
2. **Bureaucracy Mini-Games (Month 17-18):**
   - DMV driving test (physics-based grading)
   - Property closing (document review + signing)
   - Business permits (zoning puzzle)
   - Tax filing (annual event)
3. **Property Ownership (Month 18-19):**
   - Buy/sell homes
   - Mortgage system (bank AI evaluates your income)
   - Home maintenance (things break, you fix or pay)
4. **Relationship System (Month 19-20):**
   - Friendship/romance with NPCs
   - Dialogue tree + persuasion checks
   - NPCs form opinions of you based on actions
5. **Reputation System (Month 20-22):**
   - Legitimacy vs. Notoriety axes
   - Factions track you independently (police, gangs, businesses, civilians)
   - Affects prices, mission availability, NPC reactions

### Deliverable
A full "day in the life" loop: wake up, drive to work (pass DMV test first!), do your job, come home, fix the leaky sink, argue with your spouse, watch the news report on yesterday's fire.

---

## 📅 Phase 4: Multiplayer & The "Shard" System (Months 23–30)

**Goal:** The Ultima Online layer. Players host their own persistent cities.

### Milestones
1. **Authoritative Server (Month 23-24):**
   - Rust server owns all game state
   - Client is a "dumb terminal" — renders what server says
   - Anti-cheat: server validates all actions
2. **State Replication (Month 24-25):**
   - Entity-Component-System (ECS) for game state
   - Only send delta updates to clients
   - Interest management (only send entities within 100m of player)
3. **WebRTC Peer Assistance (Month 25-26):**
   - Nearby players sync physics peer-to-peer
   - Reduces host bandwidth by ~60%
4. **Shard Hosting UI (Month 26-27):**
   - One-click "Host My City"
   - Auto-configures dynamic DNS
   - Server rules menu (economy, disaster rate, etc.)
5. **Persistent World Save (Month 27-28):**
   - SQLite DB stores: player data, NPC states, building states, economy
   - Auto-save every 5 minutes
   - Backup/restore via single file copy
6. **Player Roles (Month 28-30):**
   - Mayor system (elections, taxes, zoning)
   - Police/worker roles (paid by city treasury)
   - Business ownership (player-run shops)

### Deliverable
**"Shard Zero"** — You host a city. 10 friends join via browser. One player is Mayor, another runs the only grocery store, another is causing chaos. The world persists after everyone logs off.

---

## 📅 Phase 5: The Generative Story Engine (Months 31–38)

**Goal:** The pyrokinetic baby. Long-term, cascading narratives.

### Milestones
1. **Story Seed System (Month 31-32):**
   - Pool of 50+ seed templates (corporate scandal, environmental, tech, social)
   - Seeds trigger based on world conditions (population, economy, player actions)
2. **Long-Term State Tracking (Month 32-33):**
   - NPC "life stage" data structure
   - Location history log
   - Global event timeline
3. **Cascading Event Chains (Month 33-35):**
   - Each seed has 5-10 stages spanning in-game years
   - Stages trigger based on time + world state + player actions
   - Example: Baby formula scandal → 20-year arc with multiple resolution paths
4. **Player Integration (Month 35-36):**
   - Player can witness, exploit, join, or shape each story
   - Stories affect world state permanently (burned towns stay burned)
5. **Dynamic News/Media (Month 36-38):**
   - Radio/TV generates scripts from world state
   - Newspaper articles reference real events
   - NPC gossip spreads news organically

### Deliverable
A 100-hour playthrough where 3-5 major story arcs unfold naturally, each with player-altered outcomes that reshape the city.

---

## 📅 Phase 6: The 50GB Content Pipeline (Months 39–48)

**Goal:** Fill the disc with enough variety to feel like a real city.

### Asset Production Targets
| Category | Quantity | Production Method |
| :--- | :--- | :--- |
| Building modules | 500+ pieces | Model once, procedural variation via shader params |
| Furniture/props | 2,000+ items | Modular kits (chair base + 50 cushion variants) |
| Character outfits | 500+ combinations | Base mesh + swappable clothing layers |
| Vehicles | 150+ models | 30 base chassis + cosmetic/destroyed variants |
| Textures | 10,000+ tiles | Hand-painted base + procedural weathering overlays |
| Audio | 5,000+ clips | Voice acting for key NPCs + procedural SFX |

### Tooling Needed
- **Blender → glTF pipeline** with auto-LOD generation
- **Substance Painter** for stylized textures (PS2 aesthetic)
- **Custom asset validator** (enforces poly count, texture size limits)
- **KTX2 batch compressor** (10x smaller than PNG)
- **Audio normalization + compression** (Ogg Vorbis for music, Opus for voice)

### Milestones
1. **Month 39-41:** Asset pipeline tooling + style guide finalized
2. **Month 41-45:** Bulk asset production (outsource what you can)
3. **Month 45-47:** Integration, QA, performance profiling
4. **Month 47-48:** Disc authoring (BD-50), installer build

---

## 📅 Phase 7: Polish, License & Launch (Months 49–54)

### Final Milestones
1. **Open Urban License** legal text finalized (consult a lawyer — ~$2k)
2. **Physical disc manufacturing** (Disc Makers or similar, ~$3k for 500 units)
3. **Documentation:**
   - Player manual
   - Server host guide
   - Modder API docs
4. **Marketing site** with:
   - Shard browser (list of public servers)
   - Download/buy page
   - Community forums
5. **Launch:**
   - Physical discs ship
   - Digital download available
   - Official "Vanilla Shard" hosted by you

---

## 💰 Budget Estimate (Solo Dev, Lean)

| Category | Cost |
| :--- | :--- |
| Software licenses (Blender free, Substance ~$20/mo, etc.) | $500/year |
| Asset outsourcing (furniture, vehicles) | $10,000–$30,000 |
| Voice acting (key NPCs) | $3,000–$8,000 |
| Legal (license drafting) | $2,000 |
| Disc manufacturing (500 units) | $3,000 |
| Server for official shard (first year) | $600 |
| **Total** | **$19,000–$44,000** |

This is achievable via:
- Pre-sales of the Founder's Edition disc
- Patreon during development
- Revenue from the first 6 months of sales funding later phases

---

## 🎯 Immediate Next Steps (This Week)

If you're serious about starting, here's your **week 1 checklist**:

1. [ ] **Initialize the monorepo** (Turborepo + `/client` + `/server` + `/shared`)
2. [ ] **Get a cube on screen** in Three.js via Vite (30 min tutorial)
3. [ ] **Get a Rust server running** that the cube can talk to via WebSocket
4. [ ] **Push to GitHub** with Git LFS configured
5. [ ] **Write a 1-page design doc** locking in the PS2 aesthetic + core fantasy

Once you have the cube moving and the server echoing, you've proven the hardest technical risk (browser ↔ Rust ↔ Three.js) is viable. Everything after that is content and systems — hard work, but no longer existential risk.

---

Want me to drill into any specific phase? I can:
- Write the **actual Vite + Three.js + Rust starter code** for Week 1
- Detail the **Rapier physics integration** for the destruction system
- Draft the **Open Urban License** legal text
- Map out the **SQLite schema** for shard persistence