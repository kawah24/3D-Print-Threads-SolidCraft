# Changelog

## 0.5.5

- Change: the 45° chamfer at the thread ends (Threaded Rod `chamfer_ends`, Hex or Round Nut `chamfer_mouth`, Thread Existing Shaft `chamfer_ends`, Thread Existing Hole `chamfer_mouth`) is now **half a pitch** long instead of one thread depth (3P/16). On a 2 mm pitch the 45° lead-in is 1.0 mm along and out from the corner instead of 0.375 mm (2.7×; for M10x2.0 the end face is Ø7.675 instead of Ø8.925), so it clears the first thread crests with a clearly visible bevel. New helper `thread_table::lead_chamfer(pitch) = pitch / 2`; the old `flank_depth` is gone. The free-end rule from 0.5.4 is unchanged.
- Tests updated for the deeper chamfer: hole-chamfer 6313.106912195025, rod-name-clash 2913.329696516751, shaft-chamfer 2127.9315331193, shaft-chamfer-on-base 5130.154376240388; 29/29 pass. Docs pngs rod-m10x1_5, nut-hex-m10x1_5, nut-round-m20x2_5 and shaft-chamfer-on-base regenerated.

## 0.5.4

- Fixed: the **45° chamfer at the thread ends** (“chamfer_ends” on Thread Existing Shaft, “chamfer_mouth” on Thread Existing Hole) is now cut only at a **free (convex) end** of the picked face: a shaft tip or an open hole mouth, where a plane of the body sits square on the end plane facing outward. Where the material widens past the end the corner is concave — a shaft standing on a base or block, a counterbore floor, the floor of a blind hole — and chamfering it cut a flared, partly blended skirt into the surrounding face (on the hex base the foot of the Ø10 shaft was widened past Ø10 onto the base top and the base was eaten by 0.4 mm³). Those ends now stay square: with M10x2.0 Clearance:0,4 on the Ø10×24 shaft on the hex base the thread gets the 45° lead-in cone at its free top end only and the base top is identical to the unchamfered result (volume 5138.781612023189, was 5139.192258647867). Both ends of a free shaft and both mouths of a through hole are still chamfered as before (shaft-chamfer unchanged, hole-chamfer unchanged).
- The result JSON reports `chamfered_ends: {low, high}`: which ends actually received a chamfer.
- Test: shaft-chamfer-on-base — the hex-base case above; 29 cases in total.

## 0.5.3

- Fixed: **Thread Existing Shaft** no longer cuts a ring slot into the part around the
  shaft. The turn-down ring added in 0.5.1 was 1 mm wider than the shaft radius, so a
  base plate, hex or collar the shaft stood on got a 1 mm wide circular slot cut into
  its face around the shaft. The ring now only wraps the shaft's own skin (outer
  radius clears the picked face by 0.001 mm), so nothing outside the shaft is touched.
- Fixed: the groove tool is trimmed exactly to the threaded span instead of 0.02 mm
  past each end, so it no longer scratches a shoulder the thread starts at. On a
  partial span this also drops the small runout notch the old 0.02 mm overshoot left
  in the wider shaft surface beside the band (shaft-partial volume 2283.819665994847,
  was 2283.5600294288474); threads on whole shafts are unchanged.
- Test: shaft-on-base — M10x1.5 on a Ø10×24 shaft standing on a hex base; volume
  5218.658899275402 = hex base + the same thread on a free Ø10×24 shaft, so the base
  top is untouched. 28 cases in total.

## 0.5.2

- Renamed the plugin to **3D Print Threads (XML)**; the README, manifest descriptions and
  the diameter error message no longer name the CAD program the thread tables came from —
  they are described as the thread XML tables.
- `tools/gen_table.py` takes the two XML paths as arguments; the hard-coded local folder
  defaults are gone.

## 0.5.1

- Fixed: **Thread Existing Shaft** now cuts the thread to the table's external major
  diameter instead of leaving the shaft blank as the crest. A shaft thicker than the
  major diameter — a Ø10 blank for M10x1.5, the usual case when threading an existing
  screw — used to keep its own surface as the crest, so the thread came out at Ø10.0
  and the 0.1 mm radial clearance class collapsed to 0.003 mm at every crest against a
  Clearance:0,2 hole (visible as a pinched gap between crest and nut root in a
  section). The blank is now turned down to the major diameter over the threaded span
  first — a ring tool (`turn tool`, `turn bore`) cuts the outer layer away, leaving
  `turn to major` in the timeline — and the groove is cut into that surface: crest
  Ø9.80625, crest flat 0.3125 P, 0.1 mm gap on both flanks and at the crest, identical
  to a rod thread. The ring runs past the face ends only where the threaded span
  reaches them, so a partial span gets plain steps at both ends.
- Result JSON: `turned_to_diameter` — the diameter the blank was turned down to, or
  null when the shaft was already at or below the major diameter.
- Tests: shaft-m10x1_5 2139.070017…, shaft-x 2139.070017…, shaft-chamfer 2138.027152…,
  shaft-chamfer-through 2098.021901…, shaft-partial 2283.560029…; 27 cases in total.

## 0.5.0

- Changed: **Thread Existing Hole** with a countersunk mouth now ends as a continuous
  straight thread right to the mouth face. v0.4.2 swept a groove along a conical helix
  on the cone itself; the result read as a spiral on a funnel, not as a thread in a
  hole. Now the widening chamfer cone is filled back to a cylindrical blank
  (`chamfer fill high/low`: a joined cylinder of the cone's mouth radius + 0.2 mm over
  the cone's axial band) and the ordinary coil thread is cut straight through the whole
  span: constant major and minor diameters from end to end, exactly like a threaded
  hole that never had a countersink. A Ø10 hole with a 5 mm 45° countersink to Ø20
  (M10x2.5) becomes a full-length M10x2.5 thread, identical to threading a straight
  Ø10 hole of the same length.
- `chamfer_thread: {low, high}` now reports the chamfer cone length filled and threaded
  at each end (the full cone extent: 5.0 for that countersink, 1.0 for a 1 mm chamfer).
- Removed the v0.4.2 conical sweep: `sketch.options`, `sketch.helix` and `solid.sweep`
  are no longer needed (12–13 host commands per hole again).
- Tests: the chamfer tests now expect the full-thread geometry — hole-chamfer-fill
  6362.193064…, hole-chamfer-fill-mid 6362.193064…, hole-chamfer-through 6325.322302…
  (Ø9 hole, M10x1.5), hole-chamfer-big and -big-left 6362.193064…, hole-chamfer-low
  6362.193064…; 27 cases in total.

## 0.4.2

- Fixed: **Thread Existing Hole** now threads the hole's widening chamfer cone. The coil
  groove only reaches the thread root diameter, so a countersink wider than the root
  stayed plain — a Ø10 hole with a 5 mm 45° countersink to Ø20 had thread only in the
  lower cylindrical part. The cone is now threaded as well: the thread outline is
  measured from the bore radius (constant thread depth below the cone surface), sheared
  along the cone slope, placed normal to the path at the start circle and swept along a
  conical helix from the face junction to the mouth; the sweep is trimmed to the cone
  band (so its start profile does not notch the cylindrical face) and cut from the body.
  A reamed hole starts the conical groove where the cone reaches the minor diameter; a
  filled hole starts at the cone base. Both ends of the face are handled, right- or
  left-hand; a cone too short to thread (< 0.05 mm or < 2 % of a pitch) is left plain.
- Result JSON: `chamfer_thread: {low, high}` — length of chamfer cone actually threaded
  at each end (0 where none).
- Tests: updated volumes for hole-chamfer-fill (cone threaded, 2 mm), hole-chamfer-fill-mid
  (1 mm) and hole-chamfer-through (0.778125 mm of the 1 mm chamfer, reamed hole); new
  hole-chamfer-big (Ø10 → Ø30 ring, 5 mm 45° countersink, M10x2.5), hole-chamfer-big-left
  and hole-chamfer-low (27 cases in total).

## 0.4.1

- Fixed: **Thread Existing Hole** on a hole larger than the thread's minor diameter
  (the fill-to-minor path) with a chamfer made before threading. The fill cylinder was
  stretched over the chamfer cone like the groove, and since the widening cone is wider
  than the fill cylinder it left a raised sleeve standing inside the countersink. The
  fill now covers only the picked cylindrical face (base at `start`, height `length`);
  the ream/fill of the bore and the groove stay as before and the groove still runs
  through the cone band, cutting the cone where it is narrower than the thread root.
- New tests: Ø10 hole with 2 mm chamfer, M10x2.5 (fill, cone stays plain) and Ø9.6 hole
  with 1 mm chamfer, M10x2.5 (fill, groove cuts into the cone) — 24 cases in total.

## 0.4.0

- **Thread Existing Shaft / Thread Existing Hole**: a chamfer made before threading no
  longer stops the thread. When a chamfer cone joins the picked face at an end the
  threaded band reaches, the thread runs through the cone: the span, the ream/fill and
  the groove are stretched over the cone (e.g. a 2 mm chamfer on a Ø10x30 shaft gives a
  thread 30 mm long over the 28 mm face; a 1 mm hole-mouth chamfer gives 10 mm over 9).
  A `start` or `length` that stops inside the face is not extended. An end with a chamfer
  cone is not chamfered again by the plugin's own chamfer option.
- Result JSON: `thread_length` now covers the chamfer extension, `thread_start` (negative
  when the low end was extended) and `chamfer_extension: {low, high}` are new.
- New tests: shaft with a 2 mm chamfer threaded M10x1.5 (thread through the cone), hole
  with a 1 mm mouth chamfer threaded M10x1.5 (22 cases in total).

## 0.3.1

- Fixed: running any entry in a design that already had a thread of the same size failed
  with `sketch.create failed: another feature is called 'M10x1.5 thread profile'`.
  SolidCraft refuses two features with the same name; the plugin now reads the existing
  feature names (new `timeline.inspect` command) and uses a numbered stem — `M10x1.5 #2
  thread profile`, `M10x1.5 #2 coil`, folder `M10x1.5 #2 hole 0.2`, then `#3`… — for the
  features, body and timeline folder it creates. Earlier features are left untouched.
- Result JSON gains `feature_prefix`: the stem the run used (`M10x1.5` normally,
  `M10x1.5 #2` on a name clash).
- New test: hole M10x1.5 in a ring of a design that already contains an M10x1.5 rod
  (20 cases in total).

## 0.3.0

- **Thread Existing Hole** now normalises the hole automatically in both directions. A hole
  larger than the thread's minor diameter (up to the nominal diameter) is filled down to the
  minor diameter — a joined `fill to minor` cylinder reaching 0.2 mm into the wall, then the
  `bore` re-cut — before the thread is cut. Example: a Ø10.0 hole with M10x2.5 is filled to
  Ø9.00625 and threaded. A hole smaller than the minor diameter is still reamed up to it.
- Only a hole larger than the thread's nominal diameter is refused, with a message to pick a
  thread at least as large as the hole.
- Tests: Ø9.6 hole with M10x1.5, Ø10.0 hole with M10x1.5, Ø10.0 hole with M10x2.5 (the dialog
  case), Ø12 hole with M10x1.5 refused (19 cases in total).

## 0.2.0

- New entry **Thread Existing Shaft**: cuts an external thread into a round shaft of an
  existing body. Pick the shaft's cylindrical face; the thread follows that face's own
  axis, centre and diameter, at any position or orientation. Optional `start`, `length`
  and end chamfer. A shaft between the thread's minor diameter and
  Ø (pitch diameter + 0.45 × pitch) is accepted; the shaft's own diameter becomes the crest.
- New entry **Thread Existing Hole**: cuts an internal thread into a round hole of an
  existing body. Pick the hole's cylindrical face. A hole smaller than the thread's
  minor diameter is reamed to it first (new `bore` feature), a hole between minor and
  pitch diameter is threaded as it is, and a hole at or above the pitch diameter is refused.
- Works on full round faces anywhere in the design (tested on an offset Ø10 shaft, a
  shaft along X, a ring with a Ø9 hole and a Ø9.6 hole).
- New tests for both entries: partial range, X-axis shaft, chamfers, point-only pick,
  refusal of a too-thick shaft, a non-round face and a too-large hole (17 cases in total).

## 0.1.0

- First release: **Threaded Rod** and **Hex or Round Nut** entries.
- Thread data generated from `Custom Threads 3D 6-40mm.xml` and
  `Custom Threads 3D 40-100mm.xml`: M6 to M100, pitches 1.0–3.0 mm, classes
  Clearance:0,2 and Clearance:0,4 (475 designations, 1,900 profiles).
- Exact XML major, pitch and minor diameters; 90° V profile with 0.375 P depth.
- The thread profile sketch is hidden once the coil is built (no floating outline on the finished part).
- Optional 45° end chamfers, right/left hand, X/Y/Z axis, hex or round nut, auto
  width across flats / outside diameter, one timeline folder per part.
