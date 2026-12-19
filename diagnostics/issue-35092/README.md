# Issue #35092 — Combine Join of two thin extrusions refused in make_faceuse

Reproduction material for SolidCraft issue #35092 (`tangency-labs/solidcraft`):
combining (joining) two valid thin U-shaped extrusions is refused with
`no radial sector lies between the faces`
(`TopologyFailure::NoRadialSectorBetween`) raised from `make_faceuse`
(`boolean::merge::p2`) via the radial-sector search
(`topology::edge::find_radial_sector_between`, `query::edge::sector_classify`).

## Contents

- `repro.json` — the engine script (two `solid.primitive` U-extrusions moved
  0.051 mm in x, one cut, then `solid.combine`).
- `000000-SmApiBoolean-*.smb` / `000001-SmApiBoolean-*.smb` — the dumped
  operands of the two failing `SmApiBoolean` calls (the first attempt and the
  `union_copies` retry; both refuse the same way).
- `00000*-SmApiBoolean.txt` — the call tags.

## Reproduce

```
cargo test -p solidcore-ops --test issue35092_scratch -- --nocapture
```

(from `solidcore/`; the test loads the two dumped operands and runs
`union_copies`, printing the refusal and the material layout around the
failing edge.)

## Diagnosis (2026-12-19, OpenHands session)

The two bodies' cut walls are near-parallel vertical planes crossing at about
4.1 degrees; their crossing line is the common edge the merge stumbles on.
Around that edge (radial, horizontal plane) the material sides are:

- body `a` lies on one side of its Q wall (trace direction
  `(-0.9888, -0.1495)`);
- body `b` lies on one side of its R wall (trace direction
  `(-0.9968, -0.0793)`), the same plane as `a`'s imprinted strip of `b`'s
  wall; each wall is split by the crossing line into two pieces.

The failing classification (`sector_classify`; all three faces are planes, so
the upstream `all_planes` shortcut decides from the binormals at the edge
alone):

- for the sector edge use on the R-plane piece, the classify face (the other
  operand's R-plane piece) has its binormal exactly antiparallel
  (`ang2 = pi`): the two pieces are collinear neighbours on one plane, and the
  single-step wedge test reads `Outside`;
- for the sector edge use on the Q-plane piece, the classify face's ray
  (184.5 deg) lies in the wedge between the Q piece (188.6 deg) and the radial
  partner (4.5 deg), but `is_inside_sector` sweeps the other way and also
  reads `Outside`.

A targeted completion of the `all_planes` shortcut (return the coincident
class when the classify face's surface is the same plane as the sector face's
or the radial partner's, per the same norm-dot rule the stepped-off exit
uses) gets past the first refusal, but the union then fails the same way at
further edges between the cut boxes' walls (which cross at other small
angles), and `intersect_copies` refuses independently with "the intersection
loop is left open across the cut". The failure is therefore layered: the
intersection curves of the two bodies do not close, and several distinct
radial-sector classifications fail in `make_faceuse`.

A correct fix needs the merge (or the strip/intersection stage) to handle
crossings of near-parallel cut walls of thin bodies as a family, not one
classification site.
