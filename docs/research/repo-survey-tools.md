# Reference-repo survey: HighStakesRE and ReNFS5

Research input for the Rust rebuild's tooling (`nfs4-vfs`, `nfs4-assets`, `nfs4-tools`, launcher and
packaging). Scope: read the real source of both reference projects and extract what is reusable for
an asset converter, a launcher/installer and a release package.

Citation convention: `Repo:path:line`, repo roots being
`D:\GitHub\HighStakesRE` and `D:\GitHub\ReNFS5`. Line numbers are from the revisions below.

| | HighStakesRE (A) | ReNFS5 (B) |
|---|---|---|
| Revision surveyed | `a87d7c9` (2026-11-05) | `621b09e` (2026-11-13) |
| Language / stack | GDScript (Godot 4.7, Forward+), 262 `.gd`, 96 `.tscn` | C11 launcher (~2.7 kLOC) + Rust engine in a git submodule + Python/shell build scripts |
| License | GPL-3.0 (`HighStakesRE:LICENSE:1-3`) | MIT for launcher/scripts (`ReNFS5:LICENSE:1-3`), GPL-3.0-or-later engine |
| Ships game data | No (`HighStakesRE:README.md:14`) | No, by policy (`ReNFS5:README.md:81`, `ReNFS5:packaging/source/PLACE-YOUR-GAME-FILES-HERE.txt:1-22`) |
| Relevance to us | the asset→runtime data contract (what a converter must emit) | the launcher/verify/package/CI pipeline shape |

---

## 1. HighStakesRE

### 1.1 What the repository actually contains

Top level is `addons/`, `core/`, `import/`, `scripts/`, `tests/`, plus Godot project files
(`HighStakesRE:project.godot:15-35`). Autoloads are `CarDB`, `TrackDB`, `GameModeDB`,
`OptimizerServer`, `GlobalConfig` (`HighStakesRE:project.godot:25-31`); the game is Forward+ and
declares feature set `"4.7"` (`HighStakesRE:project.godot:19`).

Important negative result: **A contains no parser for VIV, QFS, FSH, TRK, FRD or CAN.** A
case-insensitive grep over `core/`, `addons/speedtools-gltf/`, `scripts/`, `README.md` and
`manifest.json` for `qfs|\.viv|fsh|\.trk|frd|\bcan\b` returns only the English word "can"
(`HighStakesRE:README.md:33`). There is no `tools/` directory and no `.py` file in the repo
(`git ls-files` extension histogram: `.uid`, `.gd`, `.import`, `.tscn`, `.csv`, `.tres`, …).

The binary→glTF conversion lives in two **external** projects, pinned by version and downloaded at
bundle time:

- `speedtools` 0.38.0 (Blender addon + `speedtool` CLI) — `HighStakesRE:manifest.json:1-7`,
  `HighStakesRE:scripts/make_bundle.sh:5-12`.
- `spt-pipeline` 0.8.2 — the end-user installer that converts a user's game folder
  (`HighStakesRE:scripts/make_bundle.sh:8-9,27-31`, `HighStakesRE:README.md:23-33`).

So A is not a format reference; it is a **consumer-side schema reference**. Everything it knows about
NFS4 assets arrives as glTF 2.0 JSON `extras`.

### 1.2 The Godot-side import pipeline (the part that is real source)

Three layers, in execution order:

1. **Editor plugin registration** — `GLTFDocument.register_gltf_document_extension(...)` on
   `_enter_tree`, unregistered on exit (`HighStakesRE:addons/speedtools-gltf/speedtools-gltf.gd:6-11`).
2. **`GLTFDocumentExtension`** — `gltf-extras.gd` (449 lines). `_import_post` runs
   `scale_light_energy` → `finalize_materials` → `process_scene_extras`
   (`HighStakesRE:addons/speedtools-gltf/gltf-extras.gd:440-449`), i.e. light units first, then
   materials, then the scene-level `SPT_car` / `SPT_track` payloads
   (`HighStakesRE:addons/speedtools-gltf/gltf-extras.gd:429-438`).
3. **`EditorScenePostImport`** — `post-import.gd` (352 lines) replaces the imported root with the
   engine's own scene (`RaceTrack.new()` / `core/car/car.tscn`) and does the node surgery
   (`HighStakesRE:addons/speedtools-gltf/post-import.gd:267-352`).

The `extras` contract, as read by A:

| Key | Read at | Meaning / effect |
|---|---|---|
| `type` = `"track"` / `"car"` | post-import.gd:268, 298 | selects the post-import branch |
| `dimensions` | post-import.gd:299-307 | collider box, shadow quad, minimap quad size |
| `color_set` (HSL dicts) | gltf-extras.gd:95-102 | `CarColorSet` array; primary/secondary/driver/interior |
| `performance` | gltf-extras.gd:296-297, post-import.gd:196-227 | ~30 handling parameters → `CarPerformance` |
| `engine_samples` (`tables`, `samples`, base64+gzip WAV) | gltf-extras.gd:254-279 | engine audio bank, per-sample root key/detune/volume/pitch-bend |
| `SPT_car` (+ `car_class`, `police`, `manufacturer`, `model`, `name`) | gltf-extras.gd:23-29, 282-306 | writes a sibling `<name>_manifest.res` next to the GLB |
| `SPT_track` (`environment`, `waypoints`, `traffic_handedness`, `audio_sources`) | gltf-extras.gd:354-372 | environment, AI path, ambience |
| `SPT_object` (`mass`, `dimensions`) | post-import.gd:44-75 | static prop becomes a `RigidBody3D` with a box collider |
| `SPT_emitter` (`type`) | post-import.gd:103-114 | particle emitter scene per type (`core/track/particles/kinds/<type>/day.tscn`) |
| `SPT_interior` | post-import.gd:317-321 | node moves to the `PLAYER_INTERIOR` render layer |
| `SPT_license_plate` | post-import.gd:245-260 | instantiates the plate scene, flips it if needed |
| `SPT_surface_type` | gltf-extras.gd:239-251 | copied onto the node as `surface_type` meta |
| `SPT_additive` / `SPT_transparent` / `SPT_billboard` | gltf-extras.gd:217-236 | blend mode / alpha+refraction / fixed-Y billboard |
| `SPT_uv_scroll` | gltf-extras.gd:338-352, 399-403 | swaps the material for the UV-scroll shader |
| `SPT_animation_images` + `SPT_animation_ticks` | gltf-extras.gd:374-398 | builds a `Texture2DArray` for animated track textures |
| `SPT_sun` | gltf-extras.gd:186-190 | sun sprite parameters (additive, in-front, world radius) |
| `hrz_*`, `cloud_*` | gltf-extras.gd:4-22, 154-185 | horizon/cloud shader parameters (mirror, radius, panorama, wind, lightning, fog) |

### 1.3 Mesh / material / texture / collision / camera / AI-path mapping

**Meshes.** Track GLB nodes are used as-is, except: `StaticBody3D` children get colliders fixed up;
named objects carrying `SPT_object` become simulated props; emitters and animated objects are
replaced (`HighStakesRE:addons/speedtools-gltf/post-import.gd:36-114`). Car GLB nodes are re-parented
into `core/car/car.tscn`; meshes named `*_whl` become `CarWheel` nodes with `is_front` derived from
the name containing `front` (`HighStakesRE:addons/speedtools-gltf/post-import.gd:5-17`), `*_RPM` and
`*_MPH` quads become gauge nodes parsed out of names like `(0_0 to 0_8)`
(`HighStakesRE:addons/speedtools-gltf/post-import.gd:19-34, 329-334`).

**Materials.** A thin PBR mapping only: `KHR_materials_specular` → `metallic_specular`,
vertex-colour primitives → `vertex_color_use_as_albedo`, additive → `BLEND_MODE_ADD`, transparent →
`refraction_enabled` with alpha, billboard → fixed-Y with front-face culling, anisotropy forced on all
materials (`HighStakesRE:addons/speedtools-gltf/gltf-extras.gd:203-237`). Note that
`apply_car_material()` — the attempt to route car paint through a custom shader — is disabled dead
code (`HighStakesRE:addons/speedtools-gltf/post-import.gd:121-157`), evidence that the custom-paint
path was abandoned in favour of texture recolouring.

**Textures.** Two mechanisms:
- Palette recolouring at runtime: the albedo's **alpha band** selects which colour set channel a pixel
  is multiplied by (223-230 primary, 160-182 interior, 96-118 secondary, 32-46 driver —
  `HighStakesRE:core/resources/car_texture.gd:33-60`). One `CarTexture` per source image, shared by
  all surfaces using that image (`HighStakesRE:addons/speedtools-gltf/post-import.gd:168-193`).
  Per-car materials are made `resource_local_to_scene` so recolouring one car cannot leak into another
  (`HighStakesRE:addons/speedtools-gltf/post-import.gd:160-165`).
- Converter-provided PNGs for plate/SFX/fonts: the repo tracks only `.import` descriptors under
  `import/textures/{plate,sfx}/` (e.g. `HighStakesRE:import/textures/sfx/CHBD.png.import:1-9`), the
  PNGs themselves are produced by the external converter.

**Collision.** Derived from node naming and layering, not from a separate collision file:
`StaticBody3D` whose name contains `not_driveable` gets layer/mask `TRACK_WALLS`, every child shape
gets `backface_collision = true` (`HighStakesRE:addons/speedtools-gltf/post-import.gd:36-42`). Scene
collision layers are the engine contract: `TRACK_ROAD, TRACK_WALLS, TRACK_CEILING, RACERS, TRAFFIC,
POLICE, OBJECTS` plus render layers `TRACK, OPPONENTS, PLAYER, PLAYER_INTERIOR, MINIMAP`
(`HighStakesRE:core/constants.gd:4-20`). The minimap is generated **from the road collision mesh**:
`ConcavePolygonShape3D.get_faces()` → `ArrayMesh` (`HighStakesRE:addons/speedtools-gltf/post-import.gd:77-101`).

**Cameras.** Cars carry their cockpit camera in the GLB; post-import normalises `cull_mask` to
interior+track+opponents and forces `fov = 60` (`HighStakesRE:addons/speedtools-gltf/post-import.gd:322-324`).
Track GLBs may also carry cameras — the manual export steps enable `Include -> Data -> Cameras`
(`HighStakesRE:README.md:41-45,48`) — and A imports them untouched; the driving view is the car's own
interior camera or a `SpringArm3D` chase rig with a mode enum and smoothing
(`HighStakesRE:core/gameplay/player_spectator.gd:6-19, 91-118`). That camera usage is not
reconstructed from game data anywhere in A.

**AI paths.** The exporter emits per-waypoint `position`, `orientation` (forward/normal/right basis),
`forward_offset`, `left/right_lane_width`, `num_left/right_lanes`
(`HighStakesRE:addons/speedtools-gltf/gltf-extras.gd:40-76`). A turns that into `Waypoints` (a closed
`Curve3D`) plus a `NavPath` resource holding points, orientations, racing-line offsets and lane
widths/counts (`HighStakesRE:core/track/nav_path.gd:1-15`). Wall distances are **measured at load
time** by raycasting sideways through ten heights against the `TRACK_WALLS` layer
(`HighStakesRE:core/track/nav_path.gd:37-68`); cumulative distance, tangents and normals are
precomputed per point (`HighStakesRE:core/track/nav_path.gd:71-87`). This split — export the centreline
and lane metadata, derive geometry-dependent data at load — is the single most useful schema decision
in A for us.

### 1.4 Outputs and the on-disk contract

- Tracks: `import/tracks/<NAME>/<NAME>[-n|-w|-nw].glb` — four weather/night variants selected by
  suffix at load time (`HighStakesRE:core/db/track_db.gd:16-47`), instantiated with
  `load(track_data.get_path(...)).instantiate()` (`HighStakesRE:core/gameplay/race_setup_state.gd:22`).
- Cars: `import/cars/<NAME>/<NAME>.glb` plus `<NAME>_manifest.res` written by the importer
  (`HighStakesRE:addons/speedtools-gltf/gltf-extras.gd:286-294`); the car DB only lists a car when
  **both** files exist (`HighStakesRE:core/db/car_db.gd:25-44`).
- Discovery is directory polling, not a registry: a `DirectoryWatcher` emits `content_changed` when
  the listing differs (`HighStakesRE:core/utils/directory_watcher.gd:24-40`), so dropping files in
  while the game runs is supported.
- `import/cars` and `import/tracks` are gitignored except placeholders (`HighStakesRE:.gitignore:1-9`):
  the repo contains zero converted assets, consistent with the "own the game" policy
  (`HighStakesRE:README.md:14`).

Correction worth recording: the README is stale against the build. README says Godot 4.6 and Blender
5.0.1 (`HighStakesRE:README.md:17-21`) while `manifest.json` pins Godot 4.7.2 and Blender 5.2.2
(`HighStakesRE:manifest.json:1-7`) and `project.godot` declares 4.7
(`HighStakesRE:project.godot:19`). Trust the manifest.

### 1.5 Automation flow

`scripts/make_bundle.sh` is the whole automation: read versions from `manifest.json`, download the
speedtools addon zip **and** prebuilt `speedtool`/`speedtool.exe` binaries, FFmpeg, Godot for
Windows/Linux, and the two `spt-pipeline` installers, then zip `git ls-files` + the downloaded
binaries into `highstakesre-bundle.zip` (`HighStakesRE:scripts/make_bundle.sh:1-44`). CI runs that
script on every push, names the artifact with `git describe`, and creates a **draft** GitHub release
(`HighStakesRE:.github/workflows/make-bundle.yml:1-49`).

Two consequences for us:

1. The user-facing conversion step (game path → Blender → GLB → Godot import) is *not* in A; it is
   inside the opaque `installer_*` binaries. Nothing about FRD/CAN interpretation is auditable here.
2. Downloading Godot and FFmpeg at bundle time and shipping them in a GPL-licensed project artefact
   with no third-party notice file is a compliance gap we should not copy (see 1.7).

### 1.6 `core/` runtime summary

**Car physics.** `Car` is a `RigidBody3D` (`HighStakesRE:core/car/car.gd:1-2`) with force integration
in `_integrate_forces` (`HighStakesRE:core/car/car.gd:333`) and a road probe via raycasts
(`HighStakesRE:core/car/car.gd:206-217, 317-332`). The handling model is a **pipeline of composable
`Callable`s** (`extract`/`extend`/`integrate`/`enable_if`/`make_model_pipeline` —
`HighStakesRE:core/car/handling_model.gd:109-228`), which makes the original NFS4 force equations
individually testable; the reimplementation lives in `handling_model_re.gd`
(traction model: torque curve, gear ratios, drag, grip loss, RPM targets, engine wear, airborne
behaviour — `HighStakesRE:core/car/handling_model_re.gd:78-500`). Parameters are the ~30 fields of
`CarPerformance` (`HighStakesRE:core/car/performance.gd:4-32`), filled from glTF extras
(`HighStakesRE:addons/speedtools-gltf/post-import.gd:196-227`). Damage state is
engine/body/suspension/steering arrays (`HighStakesRE:core/car/car.gd:4-8`).

**AI.** A three-part design: a state machine for behaviour (race / recover, with a stuck timer —
`HighStakesRE:core/ai/behavior/ai_behavior_algo_racing.gd:1-21`), a steering state that blends heading
error, cross-track error and a speed-scaled lookahead along the NavPath
(`HighStakesRE:core/ai/steering/ai_steering_algo_follow_path.gd:10-40`), and a **GPU racing-line
optimizer** built on `RenderingDevice` storage buffers that relaxes path offsets against curvature,
walls and up to 32 obstacles in 120 iterations (`HighStakesRE:core/ai/optimizer_server.gd:1-45`).
AI personalities are data resources (`HighStakesRE:core/resources/config/ai_personalities.gd`).

**Track.** `RaceTrack` replays one `AnimationPlayer` per animated object (converted from the GLB's
animation library, `HighStakesRE:addons/speedtools-gltf/post-import.gd:278-295`), exposes waypoints and
closest-transform helpers (`HighStakesRE:core/track/track.gd:1-35`), and carries `night` and
`traffic_handedness` from the GLB (`HighStakesRE:addons/speedtools-gltf/gltf-extras.gd:364-367`).

**HUD.** Digital KPH/RPM gauges, lap timer, leaderboard, damage meter, pursuit ticket status, minimap
window and rear-view mirror, all as separate scenes under `core/ui/game/`.

**Modes.** Single race and pursuit (police), each with a rules resource
(`HighStakesRE:core/gameplay/modes/`, `HighStakesRE:core/resources/config/modes/`).

**Multiplayer.** Godot ENet transport (`create_server`/`create_client` —
`HighStakesRE:core/ui/lobby/lobby_state_disconnected.gd:42-54`), host (peer 1) authoritative:
`CarSynchronizer` publishes `transform`, `linear_velocity`, `angular_velocity` every physics tick and
writes them back on the remote side (`HighStakesRE:core/multiplayer/car_synchronizer.gd:1-38`); a
second synchronizer carries a sequence counter for on-demand events
(`HighStakesRE:core/multiplayer/on_demand_synchronizer.gd:1-23`).

**Audio.** Engine sound is synthesised from imported WAV samples with per-sample root key, detune and
pitch-bend range (`HighStakesRE:addons/speedtools-gltf/gltf-extras.gd:254-279`); track ambience is
positional `AudioStreamPlayer3D` per exported source (`HighStakesRE:addons/speedtools-gltf/gltf-extras.gd:317-336`).

**Tests.** GUT-based unit tests, notably a large `tests/handling-model/` suite (drag, downforce,
braking, angular velocity, collisions), plus `tests/camera/` and `tests/audio/`. The handling model's
testability is a direct consequence of the pipeline design and is worth mirroring in Rust.

### 1.7 Licensing / compliance (A)

GPL-3.0 (`HighStakesRE:LICENSE:1-3`). Practical consequences:

- Code cannot be copied into our MIT/Apache-2.0 workspace. Ideas, schemas and parameter lists can be
  re-derived independently (they are facts about the original game's data), but not transcribed from
  A's GDScript.
- A redistributes Godot and FFmpeg binaries in its bundle
  (`HighStakesRE:scripts/make_bundle.sh:14-39`) without a third-party notice file; only the EA
  disclaimer is present (`HighStakesRE:README.md:76-78`). We should ship
  `THIRD-PARTY`/license texts by default.
- The external `speedtools` and `spt-pipeline` licenses are not reproduced in A and could not be
  verified from this checkout.

---

## 2. ReNFS5

### 2.1 Layout, with size and role

| Path | Size | Role |
|---|---|---|
| `engine/` | git submodule, **empty in this checkout** (`git submodule status` → `-8968e15…`) | Open-Unleashed fork (`renfs5-h700` branch) = the game (`ReNFS5:.gitmodules:1-4`) |
| `launcher/` | 2.7 kLOC C | verify/import, settings UI, controller remap, headless modes |
| `packaging/` | ~1.1 kLOC + docs | PortMaster metadata, launch script, env script, cross Dockerfile |
| `runtime/` | 39 files | shared `configuration.c`, plus the **legacy** static-recomp runtime (D3D7→GLES, audio, profiling) |
| `scripts/` | 9 scripts | cross build, package, CI entry, desktop run |
| `tools/` | 6 Python | legacy recomp tooling (`translate_game.py`, …) |
| `third_party/` | miniz, pcrecomp | ZIP extraction, legacy static translation |

The current product is engine + launcher; `runtime/` and `tools/` are explicitly kept "for reference"
(`ReNFS5:README.md:60-66`). That matters: the GLES renderer claims in the README
(`ReNFS5:README.md:6-11`) are engine-side and **could not be verified** here; only the legacy GLES
context code and the env plumbing are readable in this repo.

### 2.2 Importing and verifying the user's own game files

The launch contract is a `source/` folder (`ReNFS5:packaging/source/PLACE-YOUR-GAME-FILES-HERE.txt:1-12`):
an installed tree, a ZIP of it, or a CD image; the launcher copies it into `data/`, and the package
itself never contains game data.

Verification is hash-based but **tolerant by design**:

- Expected pair is pinned in the header: `Porsche.exe` and `Drivers/dx7z.dll` SHA-256 plus
  `version.txt` = 3.2, with an explicit note that the EXE/DLL are version markers only and never
  executed (`ReNFS5:launcher/install.h:13-23`).
- A tree is "installed" when `FEData/` and `GameData/` exist and are non-empty (case-insensitive, for
  ISO9660 upper-case names — `ReNFS5:launcher/install.c:128-156`); "verified" additionally requires
  both hashes to match (`ReNFS5:launcher/install.c:65-121`). Hash mismatch but plausible data ⇒ install
  as-is, report *unverified*, unless `NFS5_STRICT_VERSION` is set (`ReNFS5:launcher/install.c:100-117`).
- Crash safety: a `.nfs5-importing` marker is created and fsynced before copying, removed only after
  the manifest commit; its presence blocks a later verify (`ReNFS5:launcher/install.c:73-77, 512-535`).
- Source discovery walks `source/` and `source/.extracted` to depth 6 and prefers the shortest path
  (`ReNFS5:launcher/install.c:178-239`); image discovery prefers `.iso`, then `.cue`/`.bin`/`.mdf`/`.mds`,
  then `.zip` (`ReNFS5:launcher/install.c:241-266`).
- Unpacking is **native**: miniz for ZIP, and a small ISO9660/Joliet reader handling 2048- and
  2352-byte sectors plus `.cue`/`.mds` parsing (`ReNFS5:launcher/unpack.c:138-233, 250-262, 341-417`);
  path traversal is rejected (`nfs5_unpack_zip`, `safe_rel_path` — `ReNFS5:launcher/unpack.c:53-95`).
- Import copies the tree, skipping `Support/`, `Ereg/`, `Uninstall/` and archive extensions at depth 0
  (`ReNFS5:launcher/install.c:312-324`), never following symlinks out of the source tree, skipping
  files whose size and mtime already match, and capping the count at 200 000
  (`ReNFS5:launcher/install.c:369-437`). A `config/install.json` manifest records version, hashes and
  file count (`ReNFS5:launcher/install.c:439-463`).
- UI vs work: check/import run in a `fork()`ed worker with its own process group and a
  `configs/launcher-worker.log`; progress crosses via a 4-line status file written atomically
  (`ReNFS5:launcher/nfs5_launcher.c:164-206, 266-317`). A worker that dies without a terminal status is
  converted into an ERROR message with the log path (`ReNFS5:launcher/nfs5_launcher.c:293-306`).
- Exit codes are the contract with the shell: `0` launch the game, `10` user quit, `2` failure
  (`ReNFS5:launcher/nfs5_launcher.c:1441-1448`; consumed at `ReNFS5:packaging/NFS5.sh:167-171`).
- Headless modes make the whole thing CI-testable: `--verify`, `--import`, `--selftest`,
  `--screenshot PAGE`, `--autotest` (`ReNFS5:launcher/nfs5_launcher.c:1-20, 1453-1487`).

### 2.3 Settings, saves, logging

- Settings file is a flat `key=value` file, `configs/launcher.cfg`, schema documented in the header
  (`ReNFS5:runtime/configuration.h:1-15`): `frame_cap`, `fps_counter`, `detail`, `resolution`,
  `movies`, `aspect`, `screen`, `graphics`, `vibration`.
- Parsing is **strict**: unknown keys or invalid values make the whole load fail and leave the current
  settings untouched (`ReNFS5:runtime/configuration.c:97-170`); saving validates every field, writes a
  temp file, fsyncs and renames (`ReNFS5:runtime/configuration.c:172-209`).
- The launcher exports the same values as environment variables so the game binary has no UI
  dependency (`ReNFS5:runtime/configuration.h:10-14`, `ReNFS5:runtime/configuration.c:211-230`); the
  shell mirrors this and lets an explicit env var win over the file
  (`ReNFS5:packaging/nfs5-env.sh:1-7, 32-77`).
- Paths: `data/` (user game), `saves/`, `configs/`, with one-time migration from `userdata/` and from a
  flat `config/` layout (`ReNFS5:launcher/nfs5_launcher.c:94-121`,
  `ReNFS5:packaging/NFS5.sh:104-119`). Saves are seeded once from `data/SaveData`
  (`ReNFS5:packaging/nfs5-env.sh:89-95`). Shader cache lives in `configs/shader-cache`
  (`ReNFS5:packaging/nfs5-env.sh:85-86`).
- Logging has three sinks: the launch script `tee`s everything to `nfs5/log.txt`
  (`ReNFS5:packaging/NFS5.sh:62`), the launcher worker writes `configs/launcher-worker.log`, and the
  engine writes `open-unleashed.log` beside the saves (`ReNFS5:scripts/package_engine.sh:60`,
  `ReNFS5:packaging/README.md:60-64`). `RUST_BACKTRACE=1` is exported by default
  (`ReNFS5:packaging/nfs5-env.sh:116`).

### 2.4 SDL2 / GLES integration

Current engine-side integration is in the submodule (`ReNFS5:.gitmodules:1-4`, README
`ReNFS5:README.md:9-11`: graphics through the GLES/Vulkan driver SDL2 loads, no GPU or audio library
linked). The readable evidence in this repo:

- The legacy renderer creates an **ES 3.0 context via SDL2** with an ES2 fallback and an EGL fallback,
  setting depth/stencil/colour attributes before context creation
  (`ReNFS5:runtime/render/gles_ctx.c:57-124`); there is a dedicated
  `NFS5_SDL_GLES` path so GLES is resolved through SDL2 rather than a vendor `libmali`
  (`ReNFS5:runtime/render/gles_ctx.c:124`, enforcement in `ReNFS5:scripts/package_port.sh:233-238`).
- GL work runs on its own thread (`pthread_create` for the dx7 worker —
  `ReNFS5:runtime/render/renderer.c:1560`), enabled by default through `NFS_RENDER_THREAD=1`
  (`ReNFS5:packaging/nfs5-env.sh:87-88`).
- SDL init disables signal handlers and sets the video driver per firmware
  (`ReNFS5:runtime/main.c:250`); fullscreen/offscreen selection is environment driven
  (`ReNFS5:runtime/main.c:387-399`), which is what makes headless desktop runs possible
  (`ReNFS5:scripts/run_desktop.sh:9-13`).
- Frame pacing is a small enum (`0|30|60`) mapped to `NFS_FPS_CAP`
  (`ReNFS5:packaging/nfs5-env.sh:98-101`), with the README recommending 30 for even pacing
  (`ReNFS5:README.md:33`).

### 2.5 LAN multiplayer

Engine feature, documented rather than readable here: a lobby with host **create…** / client
**join** / **ready** / host **RACE**, discovery by **UDP broadcast on port 9442**, same-subnet
requirement (`ReNFS5:README.md:40-45`, `ReNFS5:packaging/README.md:36-40`). Recent fixes are described
in the release notes: host start button, per-player profile picture built byte-identically to the
original game's `SaveData\pic16.fsh` (`ReNFS5:packaging/RELEASE_NOTES.md:3-9`). Known limitation: the
on-screen IP keypad for peer-to-peer entry does not deliver digits; internet play untested
(`ReNFS5:packaging/KNOWN_ISSUES.md:14-16`). Treat this as protocol guidance only — the transport code
is in the submodule and was not reviewed.

### 2.6 Packaging: self-contained, reproducible, validated

- Toolchain: Debian bullseye cross image (glibc 2.31) with `gcc-aarch64-linux-gnu`, arm64 SDL2, and a
  pinned Rust toolchain with `aarch64-unknown-linux-gnu` as the only target
  (`ReNFS5:packaging/Dockerfile.portmaster-cross:1-33`).
- Engine build: `cargo build --release --locked -p open-unleashed --target aarch64-unknown-linux-gnu
  --no-default-features` with `-C target-cpu=cortex-a53`, then strip (`ReNFS5:scripts/ci_build.sh:23-30`).
  `--no-default-features` is the SDL2-only audio configuration (no ALSA/cpal link).
- Launcher build: one explicit source list, host or aarch64, same flags
  (`ReNFS5:scripts/cross_build_launcher.sh:13-41`).
- **Link-graph gate**: the engine must be an aarch64 ELF and its `DT_NEEDED` set must be a subset of
  `libSDL2-2.0.so.0, libc, libm, libdl, libpthread, libgcc_s, ld-linux-aarch64` — anything else aborts
  the package (`ReNFS5:scripts/package_engine.sh:34-41`).
- Payload staging is explicit and licensing-complete: both binaries, `nfs5-env.sh`, `cpu-session.sh`,
  `nfs5.gptk`, README/port.json/gameinfo, default `launcher.cfg`, the `source/` placeholder, saves
  README, MIT + engine GPL texts, a generated `ENGINE-SOURCE.txt` with the engine revision and source
  URL, `third_party_licenses.py` output, `BUILD.json`, then a deterministic ZIP and SHA-256
  (`ReNFS5:scripts/package_engine.sh:46-88`).
- PortMaster metadata is part of the contract: `port.json` version 4 with exactly two items
  (`NFS5.sh` and `nfs5/`), `arch: ["aarch64"]`, `min_glibc: "2.30"`, `availability: "commercial"`
  and an install note telling the user to supply their own game
  (`ReNFS5:packaging/port.json:1-33`); `gameinfo.xml` points at the same script and screenshot
  (`ReNFS5:packaging/gameinfo.xml:1-11`). Input ownership is split explicitly: `nfs5.gptk` maps **no**
  buttons to keys because the game reads gptokeyb2's virtual Xbox pad itself, and only Start+Select
  stays a hotkey (`ReNFS5:packaging/nfs5.gptk:1-9`, `ReNFS5:packaging/NFS5.sh:194-221`).
- The legacy packager (`package_port.sh`) is worth reading for its **pre-packaging validation**, which
  is stronger than the current path: source-freshness gate against a recorded source-manifest hash,
  `flock` against concurrent builds, ELF64/AArch64 machine check, `port.json`/`gameinfo.xml`
  cross-checks, 640×480 screenshot requirement, `KNOWN_ISSUES.md` must contain the unverified 30 FPS
  wording, no firmware/link libraries, forbidden file types (`.exe .dll .iso .zip .7z .rar .so`), no
  Python files, no `build/` or `translated/` content, `bash -n` and CRLF checks on scripts, manifest
  size verification, then a `PASS … no game files` line and a report mapping the zip to sources and
  build inputs (`ReNFS5:scripts/package_port.sh:44-72, 200-264, 292-330`).

### 2.7 CI / release

`build.yml` builds the cross image with buildx (GitHub Actions cache), caches the Cargo registry and
`engine/target-pm` keyed on `engine/Cargo.lock`, derives a version from the tag (`portmaster-v*`) or a
UTC timestamp + short SHA, runs `scripts/ci_build.sh`, uploads `nfs5.zip` + `.sha256`, and on tags
creates a **pre-release** whose notes are `packaging/RELEASE_NOTES.md` plus the source commit, engine
source URL/tree and the ZIP hash (`ReNFS5:.github/workflows/build.yml:1-84`). The engine commit is
resolved from the submodule (`git -C engine rev-parse HEAD`) so a package can always be traced back to
the GPL source (`ReNFS5:.github/workflows/build.yml:70-77`).

### 2.8 Licensing and the no-game-data policy (B)

- MIT for original work (`ReNFS5:LICENSE:1-3`), engine GPL-3.0-or-later, per-component table in
  `ReNFS5:THIRD_PARTY.md:1-25`, and the shipped package carries both licenses plus the engine's source
  pointer (`ReNFS5:scripts/package_engine.sh:61-75`).
- No game data, ever: the user supplies `FEData/` + `GameData/`; the EXE/DLL are hashed but never
  executed (`ReNFS5:launcher/install.h:20-23`), the package validator rejects game/archive file types
  (`ReNFS5:scripts/package_port.sh:244-252`), and the docs state it repeatedly
  (`ReNFS5:packaging/RELEASE_NOTES.md:17`, `ReNFS5:README.md:81`,
  `ReNFS5:packaging/source/PLACE-YOUR-GAME-FILES-HERE.txt:20-22`).
- Honest-status culture is enforced mechanically: `BUILD.json` carries gameplay status and
  `device_30fps_verified: false` (`ReNFS5:scripts/package_port.sh:269-297`), and `KNOWN_ISSUES.md` is
  validated for its "UNVERIFIED" wording (`ReNFS5:scripts/package_port.sh:209-211`).

---

## 3. Adoption plan for `nfs4-tools` (Rust)

Current state of our workspace: `crates/nfs4-tools` is a stub (`crates/nfs4-tools/src/main.rs` is
`fn main() {}`) whose Cargo.toml already declares `anyhow`, `clap`, `log`, `env_logger`, `png` and path
dependencies on `nfs4-vfs` and `nfs4-assets` (`crates/nfs4-tools/Cargo.toml:1-15`; `serde`/`serde_json`
exist only as workspace dependencies, `Cargo.toml:31-32`); `nfs4-vfs` already has `viv.rs`/`qfs.rs`
modules and a description naming "BIGF/VIV archives, QFS payloads"
(`crates/nfs4-vfs/Cargo.toml:1-10`). Nothing is committed yet (`git ls-files` = 0). So both reference repos inform *design*, none of their code is
importable (A is GPL; B's engine is GPL and absent; B's launcher is MIT but C).

### 3.1 What each repo does and does not answer

| Question | A (HighStakesRE) | B (ReNFS5) |
|---|---|---|
| How to parse VIV/QFS/FSH/TRK/FRD/CAN | **No.** Delegated to external `speedtools`/`spt-pipeline` binaries; only the post-parse contract is visible | Not applicable (different game: FEData/GameData trees) |
| What a converted track/car must contain | **Yes**, in detail: waypoint/lane/racing-line schema, collision by naming+layers, environment params, prop mass/dimensions, performance fields, palette alpha bands | No |
| How to derive runtime data from geometry at load vs convert time | Yes: centreline exported, wall distances raycast at load (`NavPath._measure_walls`) | No |
| How a converter should package its output | GLB + sidecar manifest, weather-suffixed variants, directory-watch discovery | N/A |
| How to verify user-provided game files | No | **Yes**: hash pair + tolerant mode + strict env, non-empty dir checks, staging marker |
| How to import without external tools | No | **Yes**: miniz + in-process ISO9660/Joliet, `..` rejection |
| How to build a headless-testable installer UI | No | **Yes**: worker + status file + `--verify/--import/--selftest/--screenshot/--autotest` |
| Settings/config format | Project settings only | **Yes**: flat key=value, strict parse, atomic save, env export contract |
| Self-contained cross packaging | Bundle downloads (Godot/FFmpeg) | **Yes**: bullseye cross image, DT_NEEDED allowlist, payload staging, deterministic zip, SHA-256 |
| Release/CI discipline | artifact + draft release | buildx + cargo cache + tagged pre-release with provenance |
| Multiplayer design | host-authoritative transform/velocity sync + on-demand events | LAN UDP-broadcast lobby discovery on 9442 |

### 3.2 Workstreams

**W1 — Container + codec layer (`nfs4-vfs`, `nfs4-assets`).** Implement VIV/QFS enumeration and
extraction, then FSH→PNG, TRK/FRD/CAN→intermediate structures. Neither repo provides parsers, so the
authority is our own RE material (`re/ida/out/`, `re/ida/bin/`) plus the observable behaviour encoded in
A's schema. Deliverable: `nfs4-tools ls <archive>`, `nfs4-tools extract <archive> <dir>`,
`nfs4-tools inspect <file>` with per-format fixtures and round-trip tests for the container layer.
Do not invent format semantics from A's field names alone — they are the *result* of `speedtools`'
interpretation, not the on-disk layout.

**W2 — Conversion target schema (`nfs4-assets::export`).** Mirror A's split, not its file format:
- a GLB with the visual scene (track/car), and
- a sidecar JSON manifest (our own `format: 1`) holding what glTF cannot express cleanly:
  nav path (`points`, `orientations` as 3×3 bases, `racing_line_offset`, `left/right_lane_widths`,
  `left/right_lane_counts`), prop list (`mass`, `dimensions`, transform), emitters, environment block
  (`hrz_*`/`cloud_*` equivalents), weather/night variants, traffic handedness, car metadata
  (class, police flag, manufacturer/model/name) and performance parameters.

Rationale from A: the GLB path is stable and tooling exists, while `extras` becomes unreadable at
scale; A itself keeps the car manifest **outside** the GLB (`*_manifest.res`). Keep a
`--compat-spt` reader that understands `SPT_*` keys so we can diff our output against an A conversion
of the same source asset — that is a free oracle for correctness.

**W3 — Collision and AI-path derivation.** Copy the *decisions*, not the code: collision is
layer-tagged geometry (`road` / `walls` / `ceiling` / `props`), walls get backface collision, props get
box colliders from `mass`+`dimensions`, and the minimap is generated from road triangles. Export the
centreline and lane metadata; compute wall distances and cumulative distances at load. Our manifest
should therefore carry `surfaces[]` with a layer enum rather than embedding collision rules in names —
A's name-based rules (`*_whl`, `not_driveable`, `(0_0 to 0_8)`) show how fragile names are, and we can
do better with explicit fields while accepting those name patterns in the importer for
compatibility.

**W4 — Launcher / installer (`nfs4-tools` + a small `nfs4-launcher`).** Adopt B's shape wholesale:
`--verify`, `--import`, `--selftest`, `--screenshot`, `--autotest` subcommands; `source/` → `data/`
with a `.nfs4-importing` marker and fsync; tolerant verification with `NFS4_STRICT_VERSION=1`; atomic
`config/install.json`; JSON status file (simpler than B's 4-line text) plus a worker log; strict
`config.cfg` parser with unknown-key rejection and temp+fsync+rename saves; env-var export so the
engine has no UI dependency; exit codes 0/10/2. In Rust: `sha2` + `zip`/`miniz_oxide` crates instead of
B's hand-rolled SHA-256 and miniz, `fork` replaced by a thread or a re-exec'd child (portability), and
`saves/`+`configs/` beside the binary exactly as B does.

**W5 — Packaging + release gate.** Take B's gates as requirements for `nfs4-tools package`:
aarch64 ELF machine check, `DT_NEEDED` allowlist, forbidden file types (`.exe .dll .iso .zip .7z .rar .so`),
no firmware link libraries, manifest size verification, `bash -n`/CRLF checks for shell assets,
screenshot dimension check, and a `report.txt` mapping package → source revision → binary hashes.
Reproducibility: `cargo build --locked --release --target aarch64-unknown-linux-gnu`, cross image
pinned like B's bullseye image, deterministic ZIP entry metadata, `.sha256` file, and a `BUILD.json`
carrying an honest gameplay-status field. CI: buildx image + Cargo cache keyed on `Cargo.lock`, tag
`v*` → release with notes assembled from `CHANGELOG` + source commit + ZIP hash (B's pattern,
`ReNFS5:.github/workflows/build.yml:65-84`), and A's `git describe`-named artifacts for nightlies
(`HighStakesRE:.github/workflows/make-bundle.yml:15-28`).

**W6 — LAN multiplayer (later).** Design guidance only: B's UDP-broadcast lobby on a fixed port with
same-subnet assumption is a cheap, proven discovery mechanism for handheld/desktop mixes; A's
host-authoritative synchronizer (transform + linear/angular velocity each tick, discrete events via a
sequence counter) is the minimal replication set that still looks smooth. Both are ideas to
re-implement against our own transport.

### 3.3 Deliberately not copying

- A's GDScript (GPL-3.0) and its Godot-specific hacks: per-frame `Image.set_pixel` recolouring
  (`HighStakesRE:core/resources/car_texture.gd:40-59`) is a CPU loop in GDScript; we should do palette
  mapping in a shader or at convert time.
- A's dead material path (`HighStakesRE:addons/speedtools-gltf/post-import.gd:121-123`) — do not
  assume a custom car shader is needed; palette + PBR was enough.
- A's bundle practice of redistributing engines/tools without notices
  (`HighStakesRE:scripts/make_bundle.sh:14-39`).
- B's legacy recomp tree (`runtime/`, `tools/`, `third_party/pcrecomp/`) as an architecture model: it
  is D3D7/Win32 HLE emulation, unrelated to our clean-room Rust engine, and B itself marks it as
  reference-only (`ReNFS5:README.md:60-66`).
- B's hand-rolled SHA-256 and ISO9660 reader as code, though the ISO9660/Joliet sector handling
  (2048 vs 2352, `.cue`/`.mds`) is a useful checklist if we ever support CD images
  (`ReNFS5:launcher/unpack.c:138-233`).

### 3.4 Verification plan for the converter

1. **Golden schema tests**: convert one car and one track, snapshot the sidecar JSON; every schema
   change is a reviewed diff.
2. **Cross-implementation diff**: run A's `speedtools` + Godot import on the same source assets and
   compare node/material/waypoint counts and lane metadata against our manifest (`SPT_*` compat reader,
   W2). A's numbers are ground truth for *interpretation*, not for layout.
3. **Round-trip container tests**: extract → repack VIV/QFS → byte-identical for uncompressed entries;
   tolerant comparison for QFS-compressed ones.
4. **Launcher integration tests**: point `nfs4-tools import` at a directory with a missing `FEData/`,
   a truncated ZIP, a ZIP with `../` entries, and a valid tree; assert exit codes and that no partial
   `data/` survives a kill (the marker must block the next verify).
5. **Package gate tests**: feed `nfs4-tools package` a package containing a `.dll`, a wrong-arch ELF, a
   missing screenshot and a tampered manifest; each must fail with a specific message, mirroring
   `ReNFS5:scripts/package_port.sh:200-264`.

### 3.5 Open risks / unknowns

- **Format authority.** With no NFS4 parser in either repo, the FRD/CAN/TRK field semantics remain our
  own RE problem; A only tells us which values the runtime needs. Budget RE time accordingly, and use
  A's `CarPerformance` field list (`HighStakesRE:core/car/performance.gd:4-32`) as the *minimum* set the
  converter must recover.
- **Reverse-engineered tuning.** A's handling values are a re-derivation, not proof of the original
  equations; treat them as a cross-check, and only where our own RE (`re/ida`) agrees.
- **Engine-side unverifiability in B.** LAN, GLES3 renderer and save formats are documented but not
  readable in this checkout (empty submodule); anything we build against them needs its own
  verification before we claim parity.
- **Godot/Blender dependency.** A's pipeline needs Blender and Godot on the user's machine (or its
  opaque installer); our Rust converter's selling point is removing both. Keep the output schema
  compatible enough that A can consume our GLBs as a sanity check, but do not require its toolchain.

---

## Appendix — evidence index

HighStakesRE: `addons/speedtools-gltf/{speedtools-gltf,gltf-extras,post-import}.gd` (13/449/352
lines), `core/{constants,car/car,car/performance,car/handling_model,car/handling_model_re,track/track,
track/nav_path,track/waypoints,db/car_db,db/track_db,utils/directory_watcher}.gd`,
`core/ai/**`, `core/multiplayer/**`, `core/ui/game/**`, `core/gameplay/**`, `scripts/make_bundle.sh`
(44), `.github/workflows/make-bundle.yml` (49), `manifest.json`, `project.godot`, `README.md`.

ReNFS5: `launcher/{nfs5_launcher.c 1488, install.c 540, unpack.c 417, sha256.c 131}`,
`runtime/configuration.{c 348, h 96}`, `packaging/{NFS5.sh 235, nfs5-env.sh 134, port.json,
gameinfo.xml, launcher.cfg, nfs5.gptk, README.md, KNOWN_ISSUES.md, RELEASE_NOTES.md}`,
`scripts/{ci_build.sh 39, package_engine.sh 89, package_port.sh 330, cross_build_launcher.sh 48}`,
`packaging/Dockerfile.portmaster-cross` (33), `.github/workflows/build.yml` (84), `LICENSE`,
`THIRD_PARTY.md`, `README.md`.

Not read / not available: `ReNFS5/engine/` (empty submodule at `8968e15`), `HighStakesRE`'s external
`speedtools` and `spt-pipeline` sources, `ReNFS5/tools/*.py` and `runtime/` beyond spot checks.
