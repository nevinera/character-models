//! What cultists of the flame wear and carry on a person's body, so they play the people clips.
//! Their robe is the chest's cloth armor: soot black, dyed deep red and then orange toward its hem
//! as if dipped in fire, the hem cut into tongues of flame (toon.rs cuts its skirt), its sleeves
//! ending past the elbow in dyed cuffs over bare forearms. A red sash hangs its tails at the hip,
//! brass bands bind the forearms, and a three-tongued flame in brass sits on the chest and the
//! back. The sigil's branded into the skin of the forearm, or the chest where it's bare. Faces are
//! smeared with ash. The higher ranks wear a hood lined in flame red, a tall headdress of brass
//! flames, or a brass mask crested with them. The fire-touched have hands charred black and split
//! with glowing cracks. The look's `trappings` lists them, as it does a void cultist's
//! (toon/cult.rs).

use std::f32::consts::{PI, TAU};

use glam::Vec3;

use super::super::look::Look;
use super::troll::Troll;
use super::{BODY, BODY_PART, Build, Colors, Joints, Shape, Skin, bone, chain, cone, one, shade, two};

const X: Vec3 = Vec3::X;
const UP: Vec3 = Vec3::Y;
const FWD: Vec3 = Vec3::Z;

/// The robe's soot black.
pub(super) const SOOT: [f32; 3] = [0.09, 0.08, 0.08];
/// The deep red the robe's dyed below its knees, and the sash.
pub(super) const EMBER: [f32; 3] = [0.42, 0.06, 0.03];
/// The orange of the robe's hem, as it's dyed.
pub(super) const FLAME: [f32; 3] = [0.85, 0.36, 0.06];
/// Flame as it glows: the tips of the hem's tongues, cracks in charred skin.
const BLAZE: [f32; 3] = [1.0, 0.55, 0.12];
const BRASS: [f32; 3] = [0.72, 0.54, 0.22];
const ASH: [f32; 3] = [0.5, 0.48, 0.46];
const CHAR: [f32; 3] = [0.06, 0.05, 0.05];
/// Old wood, darkened by smoke.
const WOOD: [f32; 3] = [0.26, 0.16, 0.09];
/// Blackened iron.
const IRON: [f32; 3] = [0.17, 0.16, 0.16];

/// What a cultist of the flame holds in the right hand, the first listed it has.
pub(super) const HELD: [&str; 4] = ["burning-brand", "flame-sickle", "censer-flail", "brazier-staff"];

/// Whether a look wears the flame cult's robe.
pub(super) fn robed(look: &Look) -> bool {
    look.trappings.iter().any(|t| t == "flame-robe")
}

/// What the robe's skirt is dyed at `f` of the way from its top to its hem: soot black to the
/// knee, deep red below, orange at the hem.
pub(super) fn dyed(f: f32) -> [f32; 3] {
    let mix = |a: [f32; 3], z: [f32; 3], t: f32| -> [f32; 3] {
        let t = t.clamp(0.0, 1.0);
        [
            a[0] + (z[0] - a[0]) * t,
            a[1] + (z[1] - a[1]) * t,
            a[2] + (z[2] - a[2]) * t,
        ]
    };
    if f < 0.45 {
        SOOT
    } else if f < 0.8 {
        mix(SOOT, EMBER, (f - 0.45) / 0.35)
    } else {
        mix(EMBER, FLAME, (f - 0.8) / 0.2)
    }
}

/// The robe's hem cut into tongues of flame round a ring at `low`, `r` out along x and z: each a
/// flat point falling and flaring out, red at its root and orange to a glowing tip, bound to the
/// pelvis and more to each thigh, as the skirt is.
pub(super) fn flame_hem(b: &mut Build, low: Vec3, r: (f32, f32), len: f32, [pelvis, tl, tr]: [u16; 3]) {
    let n = 14u32;
    let width = TAU * (r.0 + r.1) * 0.5 / n as f32 * 0.55;
    for k in 0..n {
        let a = TAU * (k as f32 + 0.5) / n as f32;
        let out = Vec3::new(a.sin() * r.0, 0.0, a.cos() * r.1);
        let dir = out.normalize_or_zero();
        // Long and short in turn, as flames lick.
        let l = len * if k % 2 == 0 { 1.0 } else { 0.55 } * (0.85 + 0.3 * jit(3, k));
        let root = low + out - UP * (len * 0.04);
        let tip = root - UP * l + dir * (l * 0.25);
        let side = UP.cross(dir).normalize_or_zero();
        let side = if side == Vec3::ZERO { X } else { side };
        let left = ((dir.x + 0.7) / 1.4).clamp(0.0, 1.0);
        let s: Skin = ([pelvis, tl, tr, 0], [0.25, 0.75 * left, 0.75 * (1.0 - left), 0.0]);
        b.tube(
            root,
            tip,
            side,
            4,
            &[0.0, 0.5, 1.0],
            move |f| (width * (1.0 - f).powf(0.8) + 0.002, width * 0.12),
            move |f| if f < 0.5 { dyed(0.85 + 0.3 * f) } else { FLAME },
            move |_| s,
            true,
        );
        b.glowing = true;
        let t = root + (tip - root) * 0.82;
        b.tube(
            t,
            tip + (tip - root) * 0.04,
            side,
            4,
            &[0.0, 1.0],
            move |f| (width * 0.22 * (1.0 - f) + 0.002, width * 0.14),
            move |_| BLAZE,
            move |_| s,
            true,
        );
        b.glowing = false;
    }
}

/// A steady scatter in 0..1 for `k` of a set marked `seed`, so the same look builds the same.
/// A fire burning up from `at` along `up`, `r` wide: tongues of orange round a bright core.
fn fire(b: &mut Build, at: Vec3, up: Vec3, r: f32, seed: u32, on: u16) {
    let across = if up.y.abs() < 0.9 {
        UP.cross(up).normalize()
    } else {
        X
    };
    let other = up.cross(across).normalize();
    b.glowing = true;
    for k in 0..7u32 {
        let a = TAU * k as f32 / 7.0 + jit(seed, k);
        let foot = at + (across * a.cos() + other * a.sin()) * (r * 0.55);
        let lean = (across * a.cos() + other * a.sin()) * (r * 0.35);
        let tall = r * (1.2 + 0.9 * jit(seed + 1, k));
        cone(b, foot, foot + up * tall + lean, r * 0.32, r * 0.32, FLAME, on);
    }
    cone(b, at, at + up * (r * 2.4), r * 0.45, r * 0.45, BLAZE, on);
    b.glowing = false;
}

fn jit(seed: u32, k: u32) -> f32 {
    let v = (seed.wrapping_mul(2_654_435_761) ^ k.wrapping_mul(40_503).wrapping_add(0x9e37))
        .wrapping_mul(2_246_822_519);
    ((v >> 8) & 0xffff) as f32 / 65_535.0
}

/// What a body's flame cult trappings put on it.
pub(super) fn dress(b: &mut Build, shape: &Shape, look: &Look, j: &Joints, c: &Colors) {
    let has = |t: &str| look.trappings.iter().any(|w| w == t);
    b.region = BODY;
    b.part = BODY_PART;
    let t = Troll::of(shape, j);
    let k = Ember {
        t: &t,
        skin: c.skin,
        bare: has("bare"),
        masked: has("flame-mask"),
    };
    for name in [
        "flame-robe",
        "ember-sash",
        "brass-bracers",
        "flame-sigil",
        "sigil-brand",
        "ash-smear",
        "smouldering-hands",
        "flame-mask",
        "ember-hood",
        "flame-headdress",
    ] {
        if has(name) {
            k.wear(b, name);
        }
    }
    if let Some(name) = HELD.into_iter().find(|n| has(n)) {
        k.wear(b, name);
    }
    b.glowing = false;
    b.region = BODY;
    b.part = BODY_PART;
}

struct Ember<'a> {
    t: &'a Troll<'a>,
    skin: [f32; 3],
    /// Whether its chest is bare, so the brand goes there.
    bare: bool,
    /// Whether a mask covers the face, so ash and a hood's shadow keep off it.
    masked: bool,
}

impl Ember<'_> {
    /// Puts on trapping `name`, in a part of its own.
    fn wear(&self, b: &mut Build, name: &str) {
        b.part = b.own(name);
        match name {
            "flame-robe" => self.sleeves(b),
            "ember-sash" => self.sash(b),
            "brass-bracers" => self.bracers(b),
            "flame-sigil" => self.sigil(b),
            "sigil-brand" => self.brand(b),
            "ash-smear" => self.ash(b),
            "smouldering-hands" => self.smouldering(b),
            "flame-mask" => self.mask(b),
            "ember-hood" => self.hood(b),
            "flame-headdress" => self.headdress(b),
            "burning-brand" => self.burning_brand(b),
            "flame-sickle" => self.flame_sickle(b),
            "censer-flail" => self.censer_flail(b),
            "brazier-staff" => self.brazier_staff(b),
            _ => {}
        }
        b.part = BODY_PART;
    }

    /// Where the face's front is, at `across` and `high` from the head's middle.
    fn face(&self, across: f32, high: f32) -> Vec3 {
        let (hc, h) = (self.t.hc, self.t.h);
        let (ax, ay) = (across / (h * 0.46), high / (h * 0.52));
        let z = h * 0.5 * (1.0 - ax * ax - ay * ay).max(0.05).sqrt();
        hc + X * across + UP * high + FWD * z
    }

    /// Where the left or right arm's joints are, by `side`, with its bones.
    fn arm(&self, side: &str) -> (Vec3, Vec3, Vec3, u16, u16) {
        let j = self.t.j;
        let s = if side == "l" { 1.0 } else { -1.0 };
        let m = Vec3::new(s, 1.0, 1.0);
        (
            j.shoulder * m,
            j.elbow * m,
            j.wrist * m,
            bone(&format!("upperarm_{side}")),
            bone(&format!("lowerarm_{side}")),
        )
    }

    /// The robe's sleeves: loose over the upper arm and past the elbow, ending in a flared cuff
    /// dyed red and orange like the hem.
    fn sleeves(&self, b: &mut Build) {
        if self.bare {
            return;
        }
        let u = self.t.u;
        let [ua, fa, _, _] = self.t.shape.limbs;
        for side in ["l", "r"] {
            let (sh, el, wr, ju, jl) = self.arm(side);
            b.tube(
                sh + (el - sh) * 0.2,
                el,
                X,
                8,
                &[0.0, 1.0],
                move |_| (ua * 1.32, ua * 1.32),
                move |_| SOOT,
                move |_| one(ju),
                false,
            );
            let end = el + (wr - el) * 0.42;
            b.tube(
                el - (el - sh).normalize() * (0.03 * u),
                end,
                X,
                8,
                &[0.0, 0.55, 1.0],
                move |f| {
                    let r = fa * (1.5 + 0.5 * f * f);
                    (r, r)
                },
                move |f| {
                    if f < 0.55 {
                        SOOT
                    } else {
                        dyed(0.6 + 0.4 * (f - 0.55) / 0.45)
                    }
                },
                move |_| one(jl),
                true,
            );
        }
    }

    /// A broad red sash knotted at the left hip, its two tails hanging to the thigh.
    fn sash(&self, b: &mut Build) {
        let (j, u, chest) = (self.t.j, self.t.u, self.t.chest);
        let front = self.t.shape.torso[1][1].max(self.t.shape.torso[0][1]) * 1.12;
        let knot = Vec3::new(chest[0] * 0.55, j.spine_01.y - 0.1 * u, front * 0.8);
        let pelvis = bone("pelvis");
        b.ball(knot, Vec3::new(0.09, 0.08, 0.06) * u, 0.0, EMBER, pelvis, 8);
        for (k, (dx, l)) in [(0.0f32, 0.95f32), (0.1, 0.75)].into_iter().enumerate() {
            let low = knot + Vec3::new(dx * u, -l * u, 0.04 * u);
            let side = X;
            let w = (0.08 - 0.01 * k as f32) * u;
            b.tube(
                knot,
                low,
                side,
                4,
                &[0.0, 0.5, 1.0],
                move |f| (w * (1.0 + 0.3 * f), 0.012 * u),
                move |f| if f > 0.85 { FLAME } else { EMBER },
                move |_| one(pelvis),
                true,
            );
        }
    }

    /// Brass bands round each forearm, below the sleeve.
    fn bracers(&self, b: &mut Build) {
        let fa = self.t.shape.limbs[1];
        for side in ["l", "r"] {
            let (_, el, wr, _, jl) = self.arm(side);
            for f in [0.6f32, 0.88] {
                let a = el + (wr - el) * (f - 0.06);
                let z = el + (wr - el) * (f + 0.06);
                b.tube(
                    a,
                    z,
                    X,
                    10,
                    &[0.0, 1.0],
                    move |_| (fa * 1.18, fa * 1.18),
                    move |_| BRASS,
                    move |_| one(jl),
                    true,
                );
            }
        }
    }

    /// Lays the cult's sign at `at`, facing `out` with `up` its way up, `r` tall: three tongues of
    /// flame rising from one root, the middle one tallest.
    #[allow(clippy::too_many_arguments)]
    fn flame_sign(
        b: &mut Build,
        at: Vec3,
        out: Vec3,
        up: Vec3,
        r: f32,
        color: [f32; 3],
        glow: bool,
        on: u16,
    ) {
        let across = up.cross(out).normalize();
        let root = at - up * (r * 0.45);
        b.glowing = glow;
        for (lean, tall) in [(-0.55f32, 0.7f32), (0.0, 1.0), (0.55, 0.7)] {
            let tip = root + up * (r * tall) + across * (r * lean * 0.6);
            let mid = root + up * (r * tall * 0.45) + across * (r * lean * 0.15);
            chain(
                b,
                &[
                    root + out * (r * 0.02),
                    mid + out * (r * 0.04),
                    tip + out * (r * 0.02),
                ],
                r * 0.13,
                r * 0.02,
                color,
                on,
            );
        }
        // The bowl the flames rise from.
        b.egg(
            root,
            Vec3::new(r * 0.32, r * 0.12, r * 0.05),
            across,
            up,
            0.0,
            color,
            on,
            8,
        );
        b.glowing = false;
    }

    /// The cult's sign in brass on the chest, and larger on the back.
    fn sigil(&self, b: &mut Build) {
        let (j, u, chest) = (self.t.j, self.t.u, self.t.chest);
        let on = bone("spine_03");
        let y = j.spine_03.y - 0.04 * u;
        Self::flame_sign(
            b,
            Vec3::new(0.0, y, chest[1] * 1.06),
            FWD,
            UP,
            0.3 * u,
            BRASS,
            false,
            on,
        );
        Self::flame_sign(
            b,
            Vec3::new(0.0, y, -chest[1] * 1.06),
            -FWD,
            UP,
            0.42 * u,
            BRASS,
            false,
            on,
        );
    }

    /// The cult's sign burnt into the skin, dark and faintly glowing at its heart: on the chest
    /// where it's bare, or else the outside of the left forearm.
    fn brand(&self, b: &mut Build) {
        let u = self.t.u;
        let scar = shade(self.skin, 0.45);
        if self.bare {
            let (j, chest) = (self.t.j, self.t.chest);
            let at = Vec3::new(-chest[0] * 0.42, j.spine_03.y + 0.05 * u, chest[1] * 1.03);
            Self::flame_sign(b, at, FWD, UP, 0.26 * u, scar, false, bone("spine_03"));
            Self::flame_sign(
                b,
                at + FWD * (0.006 * u),
                FWD,
                UP,
                0.1 * u,
                BLAZE,
                true,
                bone("spine_03"),
            );
        } else {
            let (_, el, wr, _, jl) = self.arm("l");
            let fa = self.t.shape.limbs[1];
            let along = (wr - el).normalize();
            let out = along.cross(FWD).normalize_or_zero();
            let out = if out == Vec3::ZERO { X } else { out };
            let out = if out.x < 0.0 { -out } else { out };
            let at = el + (wr - el) * 0.62 + out * (fa * 1.0);
            Self::flame_sign(b, at, out, -along, 0.16 * u, scar, false, jl);
        }
    }

    /// Ash smeared on the face: a thumb's streak down the brow and one across each cheek.
    fn ash(&self, b: &mut Build) {
        if self.masked {
            return;
        }
        let h = self.t.h;
        let head = bone("head");
        for (a, z, w) in [
            ((0.0f32, 0.36f32), (0.0f32, 0.1f32), 0.05f32),
            ((0.12, -0.08), (0.32, -0.04), 0.035),
            ((-0.12, -0.08), (-0.32, -0.04), 0.035),
        ] {
            let (p, q) = (self.face(a.0 * h, a.1 * h), self.face(z.0 * h, z.1 * h));
            let mid = self.face((a.0 + z.0) * 0.5 * h, (a.1 + z.1) * 0.5 * h);
            chain(b, &[p, mid + FWD * (h * 0.005), q], w * h, w * h * 0.5, ASH, head);
        }
    }

    /// Hands charred black to the wrist, split with cracks glowing orange, the fingertips aglow.
    fn smouldering(&self, b: &mut Build) {
        let hand_r = self.t.shape.hand;
        for s in [1.0f32, -1.0] {
            let grip = self.t.grip(s);
            let hand = bone(if s > 0.0 { "hand_l" } else { "hand_r" });
            b.ball(grip, Vec3::new(0.43, 0.56, 0.43) * hand_r, 0.0, CHAR, hand, 8);
            b.glowing = true;
            for k in 0..4 {
                let a = TAU * (k as f32 / 4.0 + 0.1 * jit(11, k));
                let out = Vec3::new(a.cos(), 0.0, a.sin()) * (hand_r * 0.42);
                let p = grip + out + UP * (hand_r * 0.25);
                let q = grip + out * 1.02 - UP * (hand_r * 0.3);
                chain(
                    b,
                    &[p, (p + q) * 0.5 + out * 0.08, q],
                    hand_r * 0.045,
                    hand_r * 0.03,
                    BLAZE,
                    hand,
                );
            }
            b.ball(
                grip - UP * (hand_r * 0.48),
                Vec3::splat(hand_r * 0.2),
                0.0,
                BLAZE,
                hand,
                6,
            );
            b.glowing = false;
        }
    }

    /// A brass mask over the face with two eye slits glowing, crested above the brow with the
    /// cult's three flames.
    fn mask(&self, b: &mut Build) {
        let (hc, h) = (self.t.hc, self.t.h);
        let head = bone("head");
        b.egg(
            hc + FWD * (h * 0.14) - UP * (h * 0.02),
            Vec3::new(h * 0.45, h * 0.53, h * 0.4),
            X,
            UP,
            0.2,
            BRASS,
            head,
            14,
        );
        b.glowing = true;
        for s in [1.0f32, -1.0] {
            let at = self.face(s * h * 0.16, h * 0.03) + FWD * (h * 0.04);
            let slit = (X * s + UP * 0.2).normalize();
            b.egg(
                at,
                Vec3::new(h * 0.085, h * 0.018, h * 0.02),
                slit,
                UP,
                0.0,
                BLAZE,
                head,
                8,
            );
        }
        b.glowing = false;
        let brow = self.face(0.0, h * 0.42) + FWD * (h * 0.02);
        Self::flame_sign(
            b,
            brow + UP * (h * 0.22),
            (FWD + UP * 0.3).normalize(),
            UP,
            h * 0.5,
            BRASS,
            false,
            head,
        );
    }

    /// A hood of soot black cloth over the head and onto the shoulders, its rim lined flame red,
    /// the face shadowed in it unless masked.
    fn hood(&self, b: &mut Build) {
        let (j, u, hc, h) = (self.t.j, self.t.u, self.t.hc, self.t.h);
        let head = bone("head");
        let s3 = bone("spine_03");
        // Close over the skull, a little lighter than the robe so its folds show.
        let cloth = shade(SOOT, 1.5);
        let hood = Vec3::new(h * 0.58, h * 0.62, h * 0.56);
        let at = hc - FWD * (h * 0.2) + UP * (h * 0.06);
        b.egg(at, hood, X, UP, 0.12, cloth, head, 14);
        let (rx, ry) = (h * 0.47, h * 0.53);
        let z = hood.z * (1.0 - (rx / hood.x).powi(2)).max(0.0).sqrt();
        let c = at + FWD * z - UP * (h * 0.06);
        let rim: Vec<Vec3> = (0..=20)
            .map(|k| {
                let a = TAU * k as f32 / 20.0;
                c + X * (a.cos() * rx) + UP * (a.sin() * ry)
            })
            .collect();
        chain(b, &rim, h * 0.05, h * 0.05, EMBER, head);
        // The cloth falls from the back of the skull to the shoulders, so the hood
        // runs into the cape instead of sitting on it like a ball.
        let top = Vec3::new(0.0, j.neck.y - 0.08 * u, -self.t.chest[1] * 0.1);
        let cape = (self.t.chest[0] * 1.0, self.t.chest[1] * 1.2);
        let nape = at - FWD * (hood.z * 0.35) - UP * (hood.y * 0.1);
        let fall = top - FWD * (cape.1 * 0.35) + UP * (0.04 * u);
        b.tube(
            nape,
            fall,
            X,
            14,
            &[0.0, 0.5, 1.0],
            move |f| {
                let w = hood.x * 0.9 + (cape.0 * 0.85 - hood.x * 0.9) * f;
                let d = hood.z * 0.75 + (cape.1 * 0.8 - hood.z * 0.75) * f;
                (w, d)
            },
            move |_| cloth,
            move |f| two(head, s3, 1.0 - f),
            false,
        );
        // Its point hangs limp down the back.
        let crown = at + UP * (hood.y * 0.45) - FWD * (hood.z * 0.6);
        b.tube(
            crown,
            crown - FWD * (h * 0.22) - UP * (h * 0.75),
            X,
            8,
            &[0.0, 0.5, 1.0],
            move |f| (h * 0.2 * (1.0 - f * 0.85), h * 0.12 * (1.0 - f * 0.85)),
            move |f| if f > 0.85 { EMBER } else { cloth },
            move |f| two(head, s3, 1.0 - f),
            true,
        );
        if !self.masked {
            // The face in the hood's shadow: a dark veil just inside the rim.
            b.egg(
                c - FWD * (h * 0.04),
                Vec3::new(rx * 0.9, ry * 0.9, h * 0.04),
                X,
                UP,
                0.1,
                [0.03, 0.02, 0.02],
                head,
                14,
            );
            // The eyes catch the light in the shadow.
            b.glowing = true;
            for s in [1.0f32, -1.0] {
                let at = c + X * (s * h * 0.16) + UP * (h * 0.08);
                b.egg(
                    at,
                    Vec3::new(h * 0.05, h * 0.016, h * 0.01),
                    X,
                    UP,
                    0.0,
                    BLAZE,
                    head,
                    6,
                );
            }
            b.glowing = false;
        }
        // The hood's cape over the shoulders, its edge dyed like the hem.
        b.tube(
            top,
            top - UP * (0.42 * u),
            X,
            14,
            &[0.0, 0.7, 1.0],
            move |f| (cape.0 * (0.85 + 0.3 * f), cape.1 * (0.85 + 0.3 * f)),
            move |f| if f > 0.7 { EMBER } else { SOOT },
            move |_| one(s3),
            false,
        );
    }

    /// A tall headdress of brass flames rising from a red band round the brow: the high ranks'.
    fn headdress(&self, b: &mut Build) {
        let (hc, h) = (self.t.hc, self.t.h);
        let head = bone("head");
        let band = hc + UP * (h * 0.3);
        b.tube(
            band - UP * (h * 0.06),
            band + UP * (h * 0.06),
            X,
            14,
            &[0.0, 1.0],
            move |_| (h * 0.5, h * 0.47),
            move |_| EMBER,
            move |_| one(head),
            false,
        );
        let front = self.face(0.0, h * 0.34);
        Self::flame_sign(
            b,
            front + UP * (h * 0.5) + FWD * (h * 0.04),
            FWD,
            UP,
            h * 1.0,
            BRASS,
            false,
            head,
        );
        // Lesser flames round the band.
        for k in 0..6 {
            let a = TAU * (k as f32 + 0.5) / 6.0 + 0.25;
            if a.cos() > 0.75 {
                continue;
            }
            let out = Vec3::new(a.sin(), 0.0, a.cos());
            let at = band + out * (h * 0.5);
            cone(
                b,
                at,
                at + UP * (h * 0.38) + out * (h * 0.06),
                h * 0.08,
                h * 0.03,
                FLAME,
                head,
            );
        }
    }

    /// The right hand and its bone.
    fn hand(&self) -> (Vec3, u16) {
        (self.t.grip(-1.0), bone("hand_r"))
    }

    /// A burning brand: a smoke-dark club bound in brass, pitch-wrapped and alight at its head.
    fn burning_brand(&self, b: &mut Build) {
        let u = self.t.u * 1.35;
        let (grip, hand) = self.hand();
        let way = (FWD * 0.9 + UP * 0.45).normalize();
        let head = grip + way * (0.75 * u);
        chain(
            b,
            &[grip - way * (0.15 * u), head],
            0.05 * u,
            0.075 * u,
            WOOD,
            hand,
        );
        for f in [0.25f32, 0.55] {
            let at = grip + way * (0.9 * u * f);
            chain(
                b,
                &ring(at, X, way.cross(X).normalize(), 0.07 * u, 10),
                0.018 * u,
                0.018 * u,
                BRASS,
                hand,
            );
        }
        b.egg(head, Vec3::new(0.11, 0.16, 0.11) * u, X, way, 0.1, CHAR, hand, 10);
        fire(b, head + UP * (0.08 * u), UP, 0.16 * u, 3, hand);
    }

    /// A sickle with a blackened blade whose edge glows like iron fresh from the forge.
    fn flame_sickle(&self, b: &mut Build) {
        let u = self.t.u * 1.45;
        let (grip, hand) = self.hand();
        let way = Troll::ahead();
        let top = grip + way * (0.3 * u);
        chain(b, &[grip - way * (0.12 * u), top], 0.04 * u, 0.04 * u, WOOD, hand);
        b.ball(top, Vec3::splat(0.05 * u), 0.0, BRASS, hand, 8);
        // The blade curls up and over from the handle's top.
        let side = way.cross(X).normalize();
        let arc: Vec<Vec3> = (0..=8)
            .map(|k| {
                let a = 0.2 + 2.6 * k as f32 / 8.0;
                top + way * (0.4 * u * a.sin()) + side * (0.4 * u * (1.0 - a.cos()))
            })
            .collect();
        chain(b, &arc, 0.06 * u, 0.014 * u, IRON, hand);
        let edge: Vec<Vec3> = arc
            .iter()
            .map(|p| *p + (*p - top).normalize() * (0.03 * u))
            .collect();
        b.glowing = true;
        chain(b, &edge[1..], 0.015 * u, 0.006 * u, FLAME, hand);
        b.glowing = false;
    }

    /// A censer on a chain: a brass cage of coals swung from a short handle, glowing through
    /// its slots.
    fn censer_flail(&self, b: &mut Build) {
        let u = self.t.u * 1.45;
        let (grip, hand) = self.hand();
        let way = Troll::ahead();
        let top = grip + way * (0.25 * u);
        chain(b, &[grip - way * (0.1 * u), top], 0.04 * u, 0.04 * u, WOOD, hand);
        let pot = top + way * (0.25 * u) - UP * (0.55 * u);
        let links: Vec<Vec3> = (0..=6)
            .map(|k| {
                let f = k as f32 / 6.0;
                top + (pot + UP * (0.14 * u) - top) * f - way * (0.06 * u * (f * PI).sin())
            })
            .collect();
        chain(b, &links, 0.015 * u, 0.015 * u, IRON, hand);
        b.glowing = true;
        b.ball(pot, Vec3::splat(0.11 * u), 0.0, BLAZE, hand, 10);
        b.glowing = false;
        // The cage's ribs, and its lid.
        for k in 0..6 {
            let a = TAU * k as f32 / 6.0;
            let out = X * a.cos() + FWD * a.sin();
            let rib: Vec<Vec3> = (0..=6)
                .map(|i| {
                    let t = PI * i as f32 / 6.0;
                    pot + UP * (0.14 * u * t.cos()) + out * (0.14 * u * t.sin())
                })
                .collect();
            chain(b, &rib, 0.02 * u, 0.02 * u, BRASS, hand);
        }
        cone(
            b,
            pot + UP * (0.12 * u),
            pot + UP * (0.24 * u),
            0.07 * u,
            0.07 * u,
            BRASS,
            hand,
        );
        fire(b, pot + UP * (0.15 * u), UP, 0.04 * u, 9, hand);
    }

    /// A tall staff of dark wood topped with a brass brazier, burning.
    fn brazier_staff(&self, b: &mut Build) {
        let u = self.t.u;
        let (grip, hand) = self.hand();
        let low = Vec3::new(grip.x, 0.0, grip.z + 0.1 * u);
        let top = grip + UP * (2.4 * u) + FWD * (0.1 * u);
        chain(b, &[low, top], 0.055 * u, 0.05 * u, WOOD, hand);
        // Three brass arms hold up the bowl.
        let u = u * 1.4;
        let bowl = top + UP * (0.3 * u);
        for k in 0..3 {
            let a = TAU * k as f32 / 3.0 + 0.5;
            let out = X * a.cos() + FWD * a.sin();
            chain(
                b,
                &[
                    top - UP * (0.1 * u),
                    top + out * (0.12 * u) + UP * (0.1 * u),
                    bowl + out * (0.2 * u),
                ],
                0.025 * u,
                0.025 * u,
                BRASS,
                hand,
            );
        }
        b.egg(
            bowl,
            Vec3::new(0.24, 0.18, 0.24) * u,
            X,
            UP,
            -0.4,
            BRASS,
            hand,
            12,
        );
        chain(
            b,
            &ring(bowl + UP * (0.1 * u), X, FWD, 0.24 * u, 14),
            0.025 * u,
            0.025 * u,
            IRON,
            hand,
        );
        fire(b, bowl + UP * (0.1 * u), UP, 0.22 * u, 5, hand);
    }
}

/// A ring of `n` points round `c`, `r` out along `x` and `y`.
fn ring(c: Vec3, x: Vec3, y: Vec3, r: f32, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|k| {
            let a = TAU * k as f32 / n as f32;
            c + x * (a.cos() * r) + y * (a.sin() * r)
        })
        .collect()
}
