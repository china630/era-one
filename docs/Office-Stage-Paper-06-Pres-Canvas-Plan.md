# ERA Office — Paper Wave 06: Presentations object canvas (multi-shape)

**Дата:** 6 августа 2026 г.  
**Статус:** `[x]` executed lite 2026-08-06 — Master [`Office-Stage-Paper-Master-Plan.md`](Office-Stage-Paper-Master-Plan.md)
**Evidence:** `SlideObject` · DeckOp add/update/delete/z · `wave_paper06.js` · unit `object_canvas_ops`  
**Wave ID:** `PAPER-06`  
**Targets: Browser ✅ · Solo ✅ · Corporate ✅**  
**Effort:** XL  
**Depends on:** Paper-01 Pres co-edit (`DeckOp` extensible) · PA–PF H2H  
**Unblocks:** feeling «как Impress» for gov decks · richer pptx subset  
**Goal contribution:** main Pres engine gap vs PowerPoint/Libre (after co-edit)

---

## 1. Цель

Перейти от модели «title/body TextFrame + optional one image» к **object canvas lite**:

- N objects per slide: `text_box` | `image` | `shape_rect` (v1);  
- geometry: `x,y,w,h` in normalized 0–1 or EMU-lite;  
- z-order; select / move / resize in UI;  
- persist in `.erap`;  
- co-edit ops for object CRUD (extends Paper-01);  
- pptx export/import **subset** (not DrawingML twin).

**Не цель:** SmartArt · OLE · freeform ink · true Morph · animation pane (walls) · WordArt engine.

---

## 2. As-is

```text
ErapSlide {
  title_frame, body_frame, body2_frame,
  image_url?, layout, notes, hidden, ...
}
```

Layouts (`title_body`, `two_column`, …) position frames via CSS — not free placement.

---

## 3. Target model

```text
ErapSlide {
  // keep frames for backward compat / layout templates
  title_frame, body_frame, body2_frame, image_url?, layout, ...
  objects: Vec<SlideObject>  // NEW
}

SlideObject {
  id, kind, x, y, w, h, z,
  text_frame?, image_url?, fill?, stroke?
}
```

**Migration:** old decks load with `objects=[]`; layout templates still create frames; user can «convert layout to objects» optional later.

**DeckOp additions:**

| Op | Purpose |
|----|---------|
| `add_object` | |
| `update_object` | geom / text / image |
| `delete_object` | |
| `reorder_object_z` | |

---

## 4. Work packages

### P06-A — Core model

| ID | Task | AC |
|----|------|-----|
| P06-A1 | `SlideObject` serde + defaults | roundtrip |
| P06-A2 | apply ops | unit tests |
| P06-A3 | Fixture golden deck with 2 objects | |

### P06-B — UI canvas

| ID | Task | AC |
|----|------|-----|
| P06-B1 | Slide stage absolute positioning layer | |
| P06-B2 | Insert text box / rect / image | |
| P06-B3 | Drag + resize handles | |
| P06-B4 | Selection + delete key | |
| P06-B5 | Z-order bring forward/back | |
| P06-B6 | Solo sync | |

### P06-C — Co-edit

| ID | Task | AC |
|----|------|-----|
| P06-C1 | Wire new ops through Paper-01 WS | 2-client smoke |
| P06-C2 | Conflict: last-write per object id | honesty |

### P06-D — I/O

| ID | Task | AC |
|----|------|-----|
| P06-D1 | pptx export: shapes as sp tree subset or images | documented |
| P06-D2 | pptx import: map simple shapes → objects; drop rest + banner | |
| P06-D3 | ODP best-effort | |

### P06-E — Closeout

| ID | Task | AC |
|----|------|-----|
| P06-E1 | vs-PPT object canvas section | |
| P06-E2 | Canvas H2H notes | |
| P06-E3 | Inventory PRE-OBJECT-* | |
| P06-E4 | Lab-Demo | |
| P06-E5 | Master executed | |

---

## 5. Exit checklist

- [x] ≥3 object kinds / ≥2 objects persist reload — `golden_two_objects_reload` + UI insert  
- [x] Co-edit op for add/move (if Paper-01 done) — `ws_add_object_fanout`  
- [x] Dual-target synced — Solo presentations-web  
- [x] Walls SmartArt/OLE/Morph untouched  
- [x] Honesty ≠ freeform PPT canvas stated — `X-ERA-Export-Warnings` on pptx  

**Remediation closeout:** 2026-08-06 — R06.

---

## 6. Risks

| Risk | Mitigation |
|------|------------|
| Break layout templates | Keep frames; objects additive |
| Co-edit without Paper-01 | Sequence: Master runs 01 before 06 |
| pptx fidelity complaints | Banner + subset doc |

---

## 7. Handoff

Paper-03 PDF renders objects as HTML absolute boxes. Paper-08 corpus: 1 pptx with 2 shapes.
## Evidence closeout

Executed 2026-08-06 as part of Paper Master Program. See Master + Office-Paper-GA-Checklist.
