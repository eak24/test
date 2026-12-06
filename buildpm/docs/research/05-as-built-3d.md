# 05 - As-Built 3D: What It Means and a Minimal Browser Viewer Design

Research date: 2026-12-06. Sources cited inline; design sections are my proposals.

## 1. What "as-built 3D" means in practice

"As-built" = a record of what was actually constructed, which can differ from design. For a homeowner it answers: where are the pipes, wires, studs and shutoffs behind these finished walls, and what is the status of each element. Fidelity levels:

| Level | What it is | Typical tools | Effort/cost |
|---|---|---|---|
| L0 Photo log | Time-stamped photos before drywall, organized by room/wall, with a tape measure in frame | Phone camera, any PM app | Near zero; highest value per effort |
| L1 Annotated plans | PDF/CAD plans with markups and dimensions to hidden utilities | Bluebeam, Fieldwire, ACC sheets | Low |
| L2 360 capture | Walk-through panoramas, Matterport "digital twin" | Matterport Pro3 (about $3,995 camera US; subscriptions from about $90/mo; E57/BIM add-ons) or phone apps | Medium |
| L3 Parametric model | Simple room/wall/opening/fixture model with metadata and status, authored by hand or derived from scan | Custom (this design), SketchUp, Revit | Medium |
| L4 BIM as-built | Revit/IFC model with MEP systems modeled from scan | Revit + point cloud | High; usually commercial |
| L5 Point cloud | Dense LiDAR scan (E57/LAS/RCP) registered to project coordinates | Matterport Pro3, Leica, Faro, NavVis, iPhone LiDAR apps | Medium-high |

Matterport facts (verify; sources conflict): Pro3 listed at about $3,995 US; Pro3 bundles around $1,995-$7,995; Professional subscription tiers by active space count (about $90/mo for 10 spaces, $125/mo for 20, $245/mo for 50 per one tracker, October 2026); E57 and CAD/BIM deliverables are paid add-ons. Sources: https://matterport.com/en-gb/plans, https://matterport.com/en-GB/pro3-3d-camera, https://matterport.com/fr/blog/introducing-matterport-e57, https://pricingsaas.com/companies/matterport/diffs/2026W42.

## 2. Industry components

- Autodesk Construction Cloud / Forma Build and Autodesk Viewer: upload Revit/IFC/DWG/RCP; the APS Viewer (three.js-based, WebGL) renders 2D sheets and 3D models in-browser with markups, measurement, sectioning and "issues" pins; ACC Issues can be pinned to 2D sheet locations and 3D model positions; Photos module can attach photos to issues and locations; Model Coordination handles clashes. Model Derivative translation is metered (0.5 Flex tokens per complex job, 0.1 per simple, since Dec 2025): https://aps.autodesk.com/pricing, https://aps.autodesk.com/blog/aps-business-model-evolution. The ACC API exposes Issues, Photos, Locations (LBS), Relationships (cross-entity links), Sheets, Files, Model Coordination: https://aps.autodesk.com/en/docs/acc/v1/overview. Note pushpin RFIs are not supported in the RFI v3 API.
- Revit as-built: authors model post-construction, often from point cloud; heavy and requires licensed skill; useful for owners of complex buildings, rarely for residential basements.
- IFC (ISO 16739): open building-model schema; viewers: That Open Company (web-ifc, `@thatopen/components`), xeokit, BIMvoice, Trimble Connect. web-ifc is MIT licensed and reads/writes IFC at native speed via WASM; the older `web-ifc-three` and `web-ifc-viewer` wrappers are deprecated in favor of `@thatopen/components`: https://github.com/ThatOpen/engine_web-ifc, https://github.com/ThatOpen/web-ifc-three.
- BCF (BIM Collaboration Format): open standard for issues with viewpoints; useful for interchanging issue pins between tools.
- Point clouds (E57, LAS/LAZ, RCP, PLY): large files; browser rendering via Potree (octree streaming) or three.js Points with decimation; E57 is the interoperable standard: https://www.ri.cmu.edu/publications/the-astm-e57-file-format-for-3d-imaging-data-exchange/.
- Photo pinning: photos tied to location by (a) element reference, (b) 3D point + camera pose, (c) 2D sheet position; 360 images added to models as "hotspots".
- Markup: 2D PDF markups (Bluebeam, ACC), 3D markups (Autodesk Viewer markup, BCF viewpoints with camera, clipping planes and component visibility).
- Phone LiDAR (iPhone/iPad Pro: Polycam, Scaniverse, RoomPlan API) can produce rough room scans and floor plans exported as USDZ/OBJ/glTF; RoomPlan outputs parametric walls/openings, which fits the design below (EST; Apple RoomPlan API exists since iOS 16).

Practical stance for a basement owner: L0 photos + L3 parametric model + optional L2 scan gives 90% of as-built value for under $500 of tooling. L4/L5 only if the house is unusual or resale/BIM is needed.

## 3. Minimal viewer design (browser, three.js)

Goal: fast, lightweight, embeddable viewer driven by a JSON "room model" authored by humans or agents, supporting layers per trade, status coloring, photo pins, and issues pinned to elements. No heavy BIM stack required; optional IFC/glTF import later.

### 3.1 Data model (JSON, versioned)

```json
{
  "schema": "buildpm.room-model/1",
  "units": "inch",
  "origin": "SW corner of slab, x east, y north, z up",
  "levels": [{"id":"L0","name":"Basement","slab_z":0,"ceiling_z":96}],
  "rooms": [{"id":"R1","name":"Rec room","level":"L0","polygon":[[0,0],[240,0],[240,180],[0,180]]}],
  "walls": [{
    "id":"W1","level":"L0","room":"R1","type":"stud_2x4_16oc",
    "path":[[0,0],[240,0]],"thickness":4.5,"height":96,
    "layers":{"framing":{"status":"installed"},"insulation":{"status":"planned"},"drywall":{"status":"planned"}}
  }],
  "openings": [{"id":"O1","host":"W1","kind":"door","offset":30,"width":32,"height":80,"sill":0}],
  "fixtures": [{"id":"F1","kind":"sump_pit","trade":"plumbing","pos":[200,20,0],"size":[18,18,24],"status":"installed"}],
  "runs": [{"id":"P1","kind":"drain_pipe","trade":"plumbing","diameter":3,"points":[[200,20,-4],[200,150,-4]],"status":"in_progress"}],
  "photos": [{"id":"PH1","file":"p1.jpg","taken":"2026-12-01T14:00Z","element":"W1","pos":[60,0,48],"dir":[0,1,0],"stage":"pre-drywall"}],
  "issues": [{"id":"I1","title":"Missing blocking for TV","element":"W3","pos":[100,180,52],"status":"open","linked_rfi":"RFI-004"}]
}
```

Principles: stable element IDs (the same IDs the PM backend uses for tasks, RFIs, photos, issues); geometry is derived from parameters (walls from polylines, openings as boolean cuts or segmented wall meshes), so an agent can edit with simple JSON patches ("move opening O1 offset to 36"); all positions in a documented coordinate system with origin referenced to measurable corners (field-measurable). Each element carries `trade`, `layer`, `status`, `task_ids`, `submittal_ids`, `inspection_ids`, `as_built` flag and `verified_by`.

### 3.2 Rendering architecture

- Stack: three.js (WebGL2, optionally WebGPU renderer) + TypeScript; Vite; small state store (Zustand or a reducer); no framework lock-in (React wrapper optional). Alternatives: Babylon.js (heavier, built-in inspector), WebGPU/WASM (Rust/wgpu) if performance demands — not needed at this scale (hundreds of elements).
- Geometry generation: walls as extruded rectangles (ExtrudeGeometry from offset polylines) with openings subtracted using a CSG library (three-bvh-csg) or by constructing wall segments + header/sill boxes (faster, simpler; recommended). Slab and ceiling as planes. Fixtures as primitives (boxes/cylinders) or glTF assets (toilet, sump, panel, water heater). Pipes/ducts/conduits as TubeGeometry along polylines.
- Instancing and merging: merge static meshes per (layer, status) into BufferGeometry groups; use `InstancedMesh` for repeated studs/outlets; picking via BVH (three-mesh-bvh) or GPU id-buffer picking.
- Layers: each trade maps to a three.js `Layers` channel and a UI toggle: structure, framing, waterproofing, plumbing, electrical, HVAC, insulation, drywall, finish, fixtures, photos, issues. A "section/cutaway" plane (clipping plane) and "exploded wall layers" slider reveal cavity contents.
- Status colors (color-blind safe, also encode with patterns/outline for accessibility):
  - planned: light gray/blue wireframe or 30% opacity ghost
  - in progress: amber, hatched
  - installed: green
  - inspected/approved: solid blue with check badge
  - issue/failed inspection: red outline
  - Provide a legend and a time slider that replays status by date from the event log.
- Camera: orbit controls, plan view (orthographic), wall elevation snap, first-person "stand in room" walk mode, and quick bookmarks. Device targets: laptop and phone (touch controls), progressive quality (reduce shadows, no MSAA on phone).
- Overlay UI: HTML labels via CSS2DRenderer for pins; side panel with element properties, tasks, photos and discussion; filter by trade/status/room/date.

### 3.3 Photo pins

- Pin = (element id, local point or world point, optional camera pose, photo id, stage tag such as "rough-in", "pre-drywall", "as-built", "inspection", timestamp, author).
- Placement methods: tap element in 3D to attach; or phone capture flow: "select wall -> shoot photos -> auto-pin at wall center, drag to refine"; or automatic via EXIF GPS (unreliable indoors) and compass heading (use device orientation) as hints, agent proposes location with confidence; confirm by user.
- Display: billboards with thumbnail; clustering when zoomed out; "cover report" shows wall coverage by pre-drywall photos (heatmap: green = photographed, red = missing).
- Storage: original image + thumbnail + optional 360 image (equirectangular) rendered as sphere view; measured-reference tag (tape visible).
- Agent: classify photo content (plumbing/electrical, studs, blocking), detect missing blocking or unprotected wires? (suggestions only), extract measurements when tape visible (flagged EST), and write captions.

### 3.4 Issues pinned to elements

- Issue = (id, title, description, element id(s), local position, severity, trade, assignee, status, due, linked RFI/CO/punch/inspection, viewpoint (camera, clipping, visible layers), attachments, comments).
- 3D viewpoint snapshot stored as BCF-compatible viewpoint (camera position/direction/field of view, visible/hidden components, clipping planes) enabling import/export to ACC/Trimble via BCF.
- Statuses: open, in progress, ready for review, closed, verified; link status to project state (for example "ready for drywall" gate fails if open rough-in issues exist).
- Agent can create issues from photo + note ("this blocking is 2 inches off center"), pin to wall W3 at 52 in height, assign to framer, and propose RFI or punch item.

### 3.5 Import/export

- Import: glTF/GLB (SketchUp, Blender, RoomPlan conversion), IFC through web-ifc (convert to glTF + property tables at ingest), floor-plan PDF/PNG as underlay with scale calibration, point cloud (Potree/PLY decimation).
- Export: model JSON, glTF snapshot, PDF elevation sheets with pins, BCF for issues, CSV (elements and status), IFC export of walls/openings/MEP runs via IfcOpenShell (server-side, optional).
- Sync with ACC: optionally push model as OBJ/IFC to ACC Docs and use APS Viewer for pros; map issues to ACC Issues API; keep our JSON as source of truth.

### 3.6 Agent API (viewer-relevant)

- `GET /projects/{id}/model` (JSON), `PATCH /projects/{id}/model` (JSON Patch with validation and dry run).
- `POST /elements/{id}/status` {status, evidence_ids}; `POST /photos` (multipart + pin); `POST /issues` with element locator.
- Spatial queries: `GET /model/query?near=[x,y,z]&radius=24&trade=electrical`, `GET /elements/{id}/neighbors`, and a semantic locator resolver ("north wall of rec room, 30 inches from the east corner").
- Render endpoints: `GET /viewpoints/{id}.png` (headless render via Puppeteer/Playwright or node-gl) so agents can "see" the model and attach images to RFIs and reports; `GET /model/summary` (counts by status/trade).
- Events: `element.status_changed`, `photo.pinned`, `issue.created` (webhooks/SSE).

### 3.7 Milestones

1. Week 1: JSON schema + three.js renderer: floor, walls with openings, orbit/plan camera, picking, side panel.
2. Week 2: Layers/trades toggles, status coloring, legend, fixtures library, pipe/conduit runs.
3. Week 3: Photo upload/pins, issue pins, viewpoints, backend integration, cover report.
4. Week 4: Time slider/replay, glTF/IFC import, BCF export, headless render API, mobile polish.
5. Later: point cloud underlay, AR (WebXR) overlay in-situ, scan-to-model with RoomPlan, ACC sync.

### 3.8 Performance and testing targets

- 60 fps on mid phones with up to about 20k triangles per room and about 500 pins; merge geometries per layer/status; lazy-load images; dispose resources properly.
- Golden-image tests of headless renders; JSON-schema validation; round-trip tests for IFC/BCF.

### 3.9 Risks

- Accuracy: hand-entered dimensions are usually +/- 1/2 inch; label as-built confidence per element (`measured`, `estimated`, `from_scan`).
- Privacy of photos/home layout: encrypt storage, share by scoped links.
- Scope creep into BIM authoring: keep the model simple; MEP runs as polylines with clearances; do not attempt full IFC authoring in-browser.

## 4. Sources

- https://aps.autodesk.com/en/docs/acc/v1/overview
- https://aps.autodesk.com/pricing
- https://aps.autodesk.com/blog/aps-business-model-evolution
- https://github.com/ThatOpen/engine_web-ifc
- https://github.com/ThatOpen/web-ifc-three
- https://matterport.com/en-GB/pro3-3d-camera
- https://matterport.com/fr/blog/introducing-matterport-e57
- https://pricingsaas.com/companies/matterport/diffs/2026W42
- https://www.ri.cmu.edu/publications/the-astm-e57-file-format-for-3d-imaging-data-exchange/
