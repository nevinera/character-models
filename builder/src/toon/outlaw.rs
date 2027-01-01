//! What outlaws, bandits and pirates both, wear and carry on a person's body, so they play the
//! people clips. Their shapes are the person sliders, with `muscle` for a brute and `fat` for a
//! gut. Over leather armor or plain clothes go hoods, face scarves, bandanas, knitted caps,
//! tricorns and a captain's broad hat; a tabard or sash in the band's colour, which is the look's
//! paint, so the usual colours repaint it; bandoliers, belt pouches, a long coat or a cook's
//! apron. What they've lost shows: a peg leg below the right knee, an iron hook for the left hand.
//! They carry crutches, grenade satchels, grapnels, signal horns and bottles, and the old salt
//! keeps a parrot on his shoulder. The look's `trappings` lists them, as it does a troll's
//! (toon/troll.rs).

use std::f32::consts::{PI, TAU};

use glam::Vec3;

use super::super::look::Look;
use super::troll::Troll;
use super::{BODY, BODY_PART, Build, Colors, Joints, Shape, Skin, bone, chain, cone, one, shade};

const X: Vec3 = Vec3::X;
const UP: Vec3 = Vec3::Y;
const FWD: Vec3 = Vec3::Z;

const LEATHER: [f32; 3] = [0.26, 0.18, 0.12];
const STRAP: [f32; 3] = [0.17, 0.12, 0.09];
const IRON: [f32; 3] = [0.2, 0.2, 0.21];
const BRASS: [f32; 3] = [0.68, 0.52, 0.24];
const WOOD: [f32; 3] = [0.42, 0.3, 0.18];
const FELT: [f32; 3] = [0.08, 0.07, 0.07];
const LINEN: [f32; 3] = [0.78, 0.74, 0.64];
const STAIN: [f32; 3] = [0.5, 0.36, 0.26];
const ROPE: [f32; 3] = [0.56, 0.46, 0.3];
const GLASS: [f32; 3] = [0.18, 0.36, 0.2];
const HORN: [f32; 3] = [0.82, 0.74, 0.56];
const SHELL: [f32; 3] = [0.9, 0.84, 0.76];
const GOLD: [f32; 3] = [0.86, 0.68, 0.22];
const PLUME: [f32; 3] = [0.9, 0.88, 0.84];
const PARROT: [f32; 3] = [0.14, 0.55, 0.2];
const PARROT_WING: [f32; 3] = [0.72, 0.1, 0.08];
const PARROT_BEAK: [f32; 3] = [0.92, 0.78, 0.3];

/// What outlaws wear, in the order they go on.
const WORN: [&str; 21] = crate::trappings::OUTLAW_TRAPPINGS;

/// What a body's outlaw trappings put on it.
pub(super) fn dress(b: &mut Build, shape: &Shape, look: &Look, j: &Joints, c: &Colors) {
    let has = |t: &str| look.trappings.iter().any(|w| w == t);
    if !WORN.iter().any(|n| has(n)) {
        return;
    }
    b.region = BODY;
    b.part = BODY_PART;
    let t = Troll::of(shape, j);
    let o = Outlaw {
        t: &t,
        band: c.paint,
        second: c.trousers,
    };
    for name in WORN {
        if has(name) {
            b.part = b.own(name);
            o.put_on(b, name);
            b.part = BODY_PART;
        }
    }
    b.region = BODY;
    b.part = BODY_PART;
}

/// Whether a look stands on a peg below the knee on `side` ("l" or "r").
pub(super) fn peg_leg(look: &Look, side: &str) -> bool {
    side == "r" && look.trappings.iter().any(|t| t == "peg-leg")
}

/// Whether a look wears an iron hook for its hand on `side` ("l" or "r").
pub(super) fn hook_hand(look: &Look, side: &str) -> bool {
    side == "l" && look.trappings.iter().any(|t| t == "hook-hand")
}

struct Outlaw<'a> {
    t: &'a Troll<'a>,
    /// The band's colour: the look's paint.
    band: [f32; 3],
    /// The look's secondary, for scarves and caps.
    second: [f32; 3],
}

/// A box from `a` to `z`, `w` wide along `side` and `d` deep across it.
#[allow(clippy::too_many_arguments)]
fn slab(b: &mut Build, a: Vec3, z: Vec3, side: Vec3, w: f32, d: f32, color: [f32; 3], on: Skin) {
    b.tube(
        a,
        z,
        side,
        4,
        &[0.0, 1.0],
        move |_| (w, d),
        move |_| color,
        move |_| on,
        true,
    );
}

/// A ring of `n` points about `c` in the plane of `x` and `y`, closed.
fn ring(c: Vec3, x: Vec3, y: Vec3, r: f32, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|k| {
            let a = TAU * k as f32 / n as f32;
            c + x * (a.cos() * r) + y * (a.sin() * r)
        })
        .collect()
}

impl Outlaw<'_> {
    fn put_on(&self, b: &mut Build, name: &str) {
        match name {
            "long-coat" => self.long_coat(b),
            "cook-apron" => self.cook_apron(b),
            "tabard" => self.tabard(b),
            "sash" => self.sash(b),
            "bandolier" => self.bandolier(b),
            "belt-kit" => self.belt_kit(b),
            "shell-charms" => self.shell_charms(b),
            "outlaw-hood" => self.hood(b),
            "face-scarf" => self.face_scarf(b),
            "bandana" => self.bandana(b),
            "knit-cap" => self.knit_cap(b),
            "tricorn" => self.tricorn(b),
            "captain-hat" => self.captain_hat(b),
            "peg-leg" => self.peg_leg(b),
            "hook-hand" => self.hook_hand(b),
            "parrot" => self.parrot(b),
            "signal-horn" => self.signal_horn(b),
            "grenade-bag" => self.grenade_bag(b),
            "grapple" => self.grapple(b),
            "crutch" => self.crutch(b),
            "bottle" => self.bottle(b),
            _ => {}
        }
    }

    /// The belt's height, and how far out the body is there, across and front to back.
    fn waist(&self) -> (f32, [f32; 2]) {
        let t = self.t;
        let [hips, waist, _] = t.shape.torso;
        let y = t.j.pelvis.y + 0.2 * t.u;
        (y, [waist[0].max(hips[0]) * 1.12, waist[1].max(hips[1]) * 1.18])
    }

    /// How the skin of something hanging below the belt at `x` across follows the legs.
    fn below_belt(&self, x: f32) -> Skin {
        let w = self.t.chest[0].max(0.01);
        let left = ((x / w + 1.0) / 2.0).clamp(0.0, 1.0);
        (
            [bone("pelvis"), bone("thigh_l"), bone("thigh_r"), 0],
            [0.4, 0.6 * left, 0.6 * (1.0 - left), 0.0],
        )
    }

    /// A sheet of cloth between a row of points along its top and one along its bottom, both
    /// faces drawn, each corner following the legs by how far across it is.
    fn sheet(&self, b: &mut Build, top: &[Vec3], low: &[Vec3], color: [f32; 3]) {
        for k in 0..top.len().min(low.len()).saturating_sub(1) {
            let q = [top[k], top[k + 1], low[k + 1], low[k]];
            let sk = q.map(|p| self.below_belt(p.x));
            for (a, m, z) in [(0, 1, 2), (0, 2, 3)] {
                b.tri([q[a], q[m], q[z]], color, [sk[a], sk[m], sk[z]]);
                b.tri([q[z], q[m], q[a]], color, [sk[z], sk[m], sk[a]]);
            }
        }
    }

    /// A panel hanging from `top` to `low` at depth `z`, across `xs`, flaring out by `flare`.
    #[allow(clippy::too_many_arguments)]
    fn skirt(&self, b: &mut Build, top: f32, low: f32, xs: (f32, f32), z: f32, flare: f32, color: [f32; 3]) {
        let n = 6;
        let out = z.signum() * flare;
        let at = |k: usize| xs.0 + (xs.1 - xs.0) * k as f32 / n as f32;
        let tops: Vec<Vec3> = (0..=n).map(|k| Vec3::new(at(k), top, z)).collect();
        let lows: Vec<Vec3> = (0..=n).map(|k| Vec3::new(at(k) * 1.08, low, z + out)).collect();
        self.sheet(b, &tops, &lows, color);
    }

    /// A long coat: skirts open at the front falling from the belt to below the knee all round
    /// the back and sides, broad cuffs at the forearms and a wide collar turned down.
    fn long_coat(&self, b: &mut Build) {
        let t = self.t;
        let (j, u) = (t.j, t.u);
        let (y, [wx, wz]) = self.waist();
        let coat = shade(self.band, 0.9);
        let trim = GOLD;
        let low = j.knee.y - 0.35 * u;
        // Back and sides, round from one front edge to the other.
        let n = 12;
        let at = |k: usize, r: f32, yy: f32| {
            let a = PI * 0.22 + (TAU - PI * 0.44) * k as f32 / n as f32;
            Vec3::new(a.sin() * wx * r, yy, a.cos() * wz * r)
        };
        let tops: Vec<Vec3> = (0..=n).map(|k| at(k, 1.05, y)).collect();
        let lows: Vec<Vec3> = (0..=n).map(|k| at(k, 1.35, low)).collect();
        self.sheet(b, &tops, &lows, coat);
        // Gold edging down each front edge and round the hem.
        for sx in [1.0f32, -1.0] {
            let a = PI * 0.22;
            let top = Vec3::new(sx * a.sin() * wx * 1.08, y, a.cos() * wz * 1.08);
            let bot = Vec3::new(sx * a.sin() * wx * 1.38, low, a.cos() * wz * 1.38);
            let s = self.below_belt(top.x);
            b.tube(
                top,
                bot,
                X,
                4,
                &[0.0, 1.0],
                move |_| (0.025 * u, 0.035 * u),
                move |_| trim,
                move |_| s,
                true,
            );
        }
        // The collar, turned down over the shoulders.
        let s3 = bone("spine_03");
        let collar: Vec<Vec3> = (0..=12)
            .map(|k| {
                let a = PI * 0.25 + (TAU - PI * 0.5) * k as f32 / 12.0;
                Vec3::new(
                    a.sin() * t.chest[0] * 0.7,
                    j.neck.y - 0.06 * u,
                    a.cos() * t.chest[1] * 0.9,
                )
            })
            .collect();
        chain(b, &collar, 0.07 * u, 0.05 * u, coat, s3);
        // Broad turned-back cuffs.
        for (side, s) in [("l", 1.0f32), ("r", -1.0)] {
            let m = |v: Vec3| Vec3::new(v.x * s, v.y, v.z);
            let (elb, wri) = (m(j.elbow), m(j.wrist));
            let a = elb + (wri - elb) * 0.55;
            let z = elb + (wri - elb) * 0.9;
            let r = t.shape.limbs[1] * 1.55;
            let fore = bone(&format!("lowerarm_{side}"));
            b.tube(
                a,
                z,
                UP,
                8,
                &[0.0, 1.0],
                move |_| (r, r),
                move |_| coat,
                move |_| one(fore),
                true,
            );
            chain(b, &ring(a, X, FWD, r * 1.02, 8), 0.012 * u, 0.012 * u, trim, fore);
        }
        // Brass buttons down the front edges.
        for sx in [1.0f32, -1.0] {
            for k in 0..4 {
                let yy = j.spine_02.y + (j.spine_03.y - j.spine_02.y) * (k as f32 / 3.0);
                let at = Vec3::new(sx * t.chest[0] * 0.38, yy, t.chest[1] * 1.12);
                b.ball(at, Vec3::splat(0.03 * u), 0.0, BRASS, t.back_bone(yy), 6);
            }
        }
    }

    /// A cook's linen apron from the chest to the knee, stained, its strings round the neck.
    fn cook_apron(&self, b: &mut Build) {
        let t = self.t;
        let (j, u) = (t.j, t.u);
        let (y, [wx, wz]) = self.waist();
        let s2 = bone("spine_02");
        let bib_top = j.spine_03.y;
        let z = t.chest[1] * 1.12;
        slab(
            b,
            Vec3::new(0.0, y, wz),
            Vec3::new(0.0, bib_top, z),
            X,
            t.chest[0] * 0.5,
            0.02 * u,
            LINEN,
            one(s2),
        );
        self.skirt(
            b,
            y,
            j.knee.y - 0.1 * u,
            (-wx * 0.85, wx * 0.85),
            wz * 1.02,
            0.12 * u,
            LINEN,
        );
        // Stains: smears down its front.
        for (k, (x, f, r)) in [(0.2f32, 0.3f32, 0.09f32), (-0.15, 0.55, 0.07), (0.05, 0.8, 0.11)]
            .into_iter()
            .enumerate()
        {
            let yy = y + (bib_top - y) * f;
            let at = Vec3::new(x * t.chest[0], yy, z + 0.025 * u);
            b.ball(
                at,
                Vec3::new(r * u, r * u * 0.7, 0.01 * u),
                0.0,
                shade(STAIN, 0.9 + 0.1 * k as f32),
                s2,
                6,
            );
        }
        let low = Vec3::new(0.12 * wx, y - 0.5 * u, wz * 1.08);
        let s = self.below_belt(low.x);
        b.tube(
            low,
            low + Vec3::new(0.02, -0.3 * u, 0.02 * u),
            X,
            4,
            &[0.0, 1.0],
            move |_| (0.1 * u, 0.01 * u),
            move |_| STAIN,
            move |_| s,
            true,
        );
        for sx in [1.0f32, -1.0] {
            chain(
                b,
                &[
                    Vec3::new(sx * t.chest[0] * 0.45, bib_top, z),
                    Vec3::new(sx * t.chest[0] * 0.3, j.neck.y, t.chest[1] * 0.3),
                    Vec3::new(0.0, j.neck.y + 0.03 * u, -t.chest[1] * 0.4),
                ],
                0.015 * u,
                0.015 * u,
                LINEN,
                bone("spine_03"),
            );
        }
    }

    /// A tabard in the band's colour, front and back, from the shoulders to mid-thigh, edged darker.
    fn tabard(&self, b: &mut Build) {
        let t = self.t;
        let (j, u) = (t.j, t.u);
        let (y, [wx, wz]) = self.waist();
        let w = t.chest[0] * 0.62;
        let edge = shade(self.band, 0.55);
        let s2 = bone("spine_02");
        let top = j.neck.y - 0.08 * u;
        let low = j.hip.y - (j.hip.y - j.knee.y) * 0.45;
        for side in [1.0f32, -1.0] {
            let z = side * t.chest[1] * 1.22;
            let zb = side * wz * 1.08;
            slab(
                b,
                Vec3::new(0.0, y, zb),
                Vec3::new(0.0, top, z * 0.92),
                X,
                w,
                0.025 * u,
                self.band,
                one(s2),
            );
            self.skirt(b, y, low, (-wx * 0.62, wx * 0.62), zb, 0.05 * u, self.band);
            let hem = Vec3::new(0.0, low, zb + side * 0.05 * u);
            let s = self.below_belt(0.0);
            b.tube(
                hem - X * (wx * 0.66),
                hem + X * (wx * 0.66),
                UP,
                4,
                &[0.0, 1.0],
                move |_| (0.03 * u, 0.03 * u),
                move |_| edge,
                move |_| s,
                true,
            );
        }
        // Over the shoulders.
        for sx in [1.0f32, -1.0] {
            let a = Vec3::new(sx * w * 0.7, top, t.chest[1] * 1.1);
            let z = Vec3::new(sx * w * 0.7, top, -t.chest[1] * 1.1);
            let over = Vec3::new(sx * w * 0.7, j.neck.y + 0.02 * u, 0.0);
            chain(b, &[a, over, z], 0.05 * u, 0.02 * u, self.band, bone("spine_03"));
        }
        // The belt over it.
        let belt: Vec<Vec3> = ring(Vec3::new(0.0, y, 0.0), X * wx * 1.15, FWD * wz * 1.15, 1.0, 16);
        chain(b, &belt, 0.045 * u, 0.02 * u, STRAP, bone("pelvis"));
        b.ball(
            Vec3::new(0.0, y, wz * 1.17),
            Vec3::new(0.06 * u, 0.05 * u, 0.02 * u),
            0.0,
            IRON,
            bone("pelvis"),
            6,
        );
    }

    /// A sash in the band's colour wound round the waist, knotted at the left hip, its tails hanging.
    fn sash(&self, b: &mut Build) {
        let t = self.t;
        let u = t.u;
        let (y, [wx, wz]) = self.waist();
        let pelvis = bone("pelvis");
        for (k, dy) in [0.0f32, 0.09].into_iter().enumerate() {
            let band = ring(
                Vec3::new(0.0, y + dy * u, 0.0),
                X * wx * 1.1,
                FWD * wz * 1.1,
                1.0,
                16,
            );
            chain(
                b,
                &band,
                0.06 * u,
                0.025 * u,
                shade(self.band, 1.0 - 0.08 * k as f32),
                pelvis,
            );
        }
        let knot = Vec3::new(wx * 1.05, y + 0.04 * u, wz * 0.45);
        b.ball(
            knot,
            Vec3::new(0.06 * u, 0.07 * u, 0.06 * u),
            0.0,
            self.band,
            pelvis,
            8,
        );
        for (k, (dx, len)) in [(0.02f32, 0.7f32), (-0.05, 0.55)].into_iter().enumerate() {
            let a = knot + X * (dx * u);
            let z = a + Vec3::new(0.05 * u, -len * u, 0.04 * u * k as f32);
            let s = self.below_belt(a.x);
            let c = shade(self.band, 0.95 - 0.1 * k as f32);
            b.tube(
                a,
                z,
                FWD,
                4,
                &[0.0, 1.0],
                move |f| (0.05 * u * (1.0 - 0.3 * f), 0.012 * u),
                move |_| c,
                move |_| s,
                true,
            );
        }
    }

    /// A broad strap from the right shoulder to the left hip, with powder flasks and pouches on it.
    fn bandolier(&self, b: &mut Build) {
        let t = self.t;
        let (j, u) = (t.j, t.u);
        let (y, [wx, wz]) = self.waist();
        let s3 = bone("spine_03");
        let front = [
            Vec3::new(-t.chest[0] * 0.75, j.neck.y - 0.05 * u, t.chest[1] * 0.2),
            Vec3::new(-t.chest[0] * 0.55, j.spine_03.y, t.chest[1] * 1.18),
            Vec3::new(0.0, j.spine_02.y, t.chest[1] * 1.22),
            Vec3::new(wx * 0.8, y + 0.05 * u, wz * 1.1),
            Vec3::new(wx * 1.1, y - 0.02 * u, 0.0),
        ];
        let back = [
            Vec3::new(-t.chest[0] * 0.75, j.neck.y - 0.05 * u, t.chest[1] * 0.2),
            Vec3::new(-t.chest[0] * 0.55, j.spine_03.y, -t.chest[1] * 1.15),
            Vec3::new(0.0, j.spine_02.y, -t.chest[1] * 1.15),
            Vec3::new(wx * 0.8, y + 0.05 * u, -wz * 1.05),
            Vec3::new(wx * 1.1, y - 0.02 * u, 0.0),
        ];
        chain(b, &front, 0.05 * u, 0.05 * u, STRAP, s3);
        chain(b, &back, 0.05 * u, 0.05 * u, STRAP, s3);
        for (k, f) in [0.25f32, 0.45, 0.65].into_iter().enumerate() {
            let i = (f * (front.len() - 1) as f32) as usize;
            let local = f * (front.len() - 1) as f32 - i as f32;
            let at = front[i] + (front[i + 1] - front[i]) * local + FWD * (0.05 * u);
            let on = t.back_bone(at.y);
            if k == 1 {
                b.egg(
                    at,
                    Vec3::new(0.06 * u, 0.09 * u, 0.04 * u),
                    X,
                    UP,
                    0.2,
                    HORN,
                    on,
                    8,
                );
                b.ball(at + UP * (0.1 * u), Vec3::splat(0.025 * u), 0.0, BRASS, on, 6);
            } else {
                slab(
                    b,
                    at - UP * (0.05 * u),
                    at + UP * (0.05 * u),
                    X,
                    0.06 * u,
                    0.035 * u,
                    LEATHER,
                    one(on),
                );
            }
        }
    }

    /// Belt pouches at each hip and a long knife in its sheath at the back.
    fn belt_kit(&self, b: &mut Build) {
        let u = self.t.u * 1.4;
        let (y, [wx, wz]) = self.waist();
        let pelvis = bone("pelvis");
        for (sx, z) in [(1.0f32, 0.55f32), (-1.0, 0.4)] {
            let at = Vec3::new(sx * wx * 1.02, y - 0.12 * u, wz * z);
            slab(
                b,
                at - UP * (0.08 * u),
                at + UP * (0.06 * u),
                FWD,
                0.07 * u,
                0.05 * u,
                LEATHER,
                one(pelvis),
            );
            b.ball(
                at + UP * (0.06 * u) + X * (sx * 0.05 * u),
                Vec3::new(0.02 * u, 0.045 * u, 0.06 * u),
                0.0,
                STRAP,
                pelvis,
                6,
            );
        }
        let top = Vec3::new(-wx * 0.5, y, -wz * 1.12);
        let tip = top + Vec3::new(0.35 * u, -0.45 * u, -0.02 * u);
        b.tube(
            top,
            tip,
            FWD,
            4,
            &[0.0, 1.0],
            move |f| (0.04 * u * (1.0 - 0.6 * f), 0.018 * u),
            move |_| STRAP,
            move |_| one(pelvis),
            true,
        );
        cone(
            b,
            top,
            top - (tip - top).normalize() * (0.15 * u),
            0.02 * u,
            0.02 * u,
            WOOD,
            pelvis,
        );
    }

    /// Strings of shells, fish bones and a shark's tooth across the chest.
    fn shell_charms(&self, b: &mut Build) {
        let t = self.t;
        let (j, u) = (t.j, t.u * 1.5);
        let s3 = bone("spine_03");
        for (k, drop) in [0.35f32, 0.6].into_iter().enumerate() {
            let pts: Vec<Vec3> = (0..=10)
                .map(|i| {
                    let a = PI * (i as f32 / 10.0);
                    Vec3::new(
                        a.cos() * t.chest[0] * 0.55,
                        j.neck.y - 0.05 * u - a.sin() * drop * u,
                        t.chest[1] * (0.6 + 0.55 * a.sin()),
                    )
                })
                .collect();
            chain(b, &pts, 0.01 * u, 0.01 * u, ROPE, s3);
            for (i, p) in pts.iter().enumerate().skip(2).step_by(2).take(4) {
                let c = if (i + k) % 3 == 0 { HORN } else { SHELL };
                b.egg(
                    *p + FWD * (0.02 * u) - UP * (0.03 * u),
                    Vec3::new(0.035 * u, 0.045 * u, 0.015 * u),
                    X,
                    UP,
                    0.5,
                    c,
                    s3,
                    6,
                );
            }
        }
        let tooth = Vec3::new(0.0, j.neck.y - 0.68 * u, t.chest[1] * 1.18);
        cone(b, tooth, tooth - UP * (0.12 * u), 0.035 * u, 0.015 * u, SHELL, s3);
    }

    /// A deep hood in the band's colour, open at the face, with a short cape over the shoulders.
    fn hood(&self, b: &mut Build) {
        let t = self.t;
        let (j, u, hc, h) = (t.j, t.u, t.hc, t.h);
        let head = bone("head");
        let cloth = shade(self.band, 0.85);
        let hood = Vec3::new(h * 0.64, h * 0.68, h * 0.6);
        let at = hc - FWD * (h * 0.32) + UP * (h * 0.08);
        b.egg(at, hood, X, UP, 0.15, cloth, head, 14);
        // The opening's folded edge lies on the hood's surface, where it's as wide as the face.
        let (rx, ry) = (h * 0.5, h * 0.56);
        let z = hood.z * (1.0 - (rx / hood.x).powi(2)).max(0.0).sqrt();
        let mid = at + FWD * z - UP * (h * 0.06);
        let rim: Vec<Vec3> = ring(Vec3::ZERO, X, UP, 1.0, 20)
            .into_iter()
            .map(|d| mid + Vec3::new(d.x * rx, d.y * ry, 0.0))
            .collect();
        chain(b, &rim, h * 0.05, h * 0.05, shade(cloth, 0.8), head);
        // Its point, falling back from the crown.
        let crown = at + UP * (hood.y * 0.55) - FWD * (hood.z * 0.45);
        cone(
            b,
            crown,
            crown + UP * (h * 0.2) - FWD * (h * 0.5),
            h * 0.3,
            0.0,
            cloth,
            head,
        );
        b.egg(
            Vec3::new(0.0, j.neck.y - 0.14 * u, -t.chest[1] * 0.15),
            Vec3::new(t.chest[0] * 1.15, 0.36 * u, t.chest[1] * 1.3),
            X,
            UP,
            -0.5,
            cloth,
            bone("spine_03"),
            12,
        );
    }

    /// A scarf over the nose and mouth, knotted behind, its point falling to the chest.
    fn face_scarf(&self, b: &mut Build) {
        let t = self.t;
        let (hc, h) = (t.hc, t.h);
        let head = bone("head");
        let y = hc.y - h * 0.22;
        let band = ring(
            Vec3::new(hc.x, y, hc.z - h * 0.02),
            X * (h * 0.45),
            FWD * (h * 0.47),
            1.0,
            14,
        );
        chain(b, &band, h * 0.13, h * 0.08, self.second, head);
        let front = Vec3::new(hc.x, y - h * 0.05, hc.z + h * 0.47);
        b.tube(
            front,
            front - UP * (h * 0.45) + FWD * (h * 0.06),
            X,
            4,
            &[0.0, 1.0],
            move |f| (h * 0.3 * (1.0 - f) + 0.004, h * 0.03),
            {
                let c = self.second;
                move |_| c
            },
            move |_| one(head),
            true,
        );
        let knot = Vec3::new(hc.x, y, hc.z - h * 0.55);
        b.ball(
            knot,
            Vec3::splat(h * 0.08),
            0.0,
            shade(self.second, 0.85),
            head,
            6,
        );
    }

    /// A cloth bandana over the skull in the band's colour, knotted at the back with two tails.
    fn bandana(&self, b: &mut Build) {
        let t = self.t;
        let (hc, h) = (t.hc, t.h);
        let head = bone("head");
        b.egg(
            hc + UP * (h * 0.22) - FWD * (h * 0.03),
            Vec3::new(h * 0.47, h * 0.36, h * 0.49),
            X,
            UP,
            0.0,
            self.band,
            head,
            12,
        );
        // Its lower edge across the brow.
        let rim = ring(
            hc + UP * (h * 0.2) - FWD * (h * 0.03),
            X * (h * 0.48),
            FWD * (h * 0.5),
            1.0,
            14,
        );
        chain(b, &rim, h * 0.03, h * 0.03, shade(self.band, 0.8), head);
        let knot = hc + UP * (h * 0.2) - FWD * (h * 0.52);
        b.ball(knot, Vec3::splat(h * 0.09), 0.0, self.band, head, 6);
        for (k, dx) in [h * 0.08, -h * 0.1].into_iter().enumerate() {
            let a = knot + X * dx;
            let z = a - UP * (h * (0.5 + 0.15 * k as f32)) - FWD * (h * 0.12);
            let c = shade(self.band, 0.9);
            b.tube(
                a,
                z,
                X,
                4,
                &[0.0, 1.0],
                move |f| (h * 0.09 * (1.0 - 0.4 * f), h * 0.02),
                move |_| c,
                move |_| one(head),
                true,
            );
        }
    }

    /// A knitted cap pulled down over the ears, its brim rolled.
    fn knit_cap(&self, b: &mut Build) {
        let t = self.t;
        let (hc, h) = (t.hc, t.h);
        let head = bone("head");
        b.egg(
            hc + UP * (h * 0.26),
            Vec3::new(h * 0.47, h * 0.36, h * 0.49),
            X,
            UP,
            0.15,
            self.second,
            head,
            12,
        );
        let brim = ring(hc + UP * (h * 0.18), X * (h * 0.46), FWD * (h * 0.48), 1.0, 14);
        chain(b, &brim, h * 0.05, h * 0.05, shade(self.second, 0.8), head);
    }

    /// A black felt tricorn, its brim turned up into three points, gold at its edge.
    fn tricorn(&self, b: &mut Build) {
        let t = self.t;
        let (hc, h) = (t.hc, t.h);
        let head = bone("head");
        let base = hc + UP * (h * 0.36);
        b.egg(
            base + UP * (h * 0.08),
            Vec3::new(h * 0.44, h * 0.26, h * 0.46),
            X,
            UP,
            0.0,
            FELT,
            head,
            12,
        );
        // Three points: front, and back to each side.
        let points: Vec<Vec3> = [0.0f32, 2.2, -2.2]
            .iter()
            .map(|&a| base + Vec3::new(a.sin() * h * 0.8, h * 0.08, a.cos() * h * 0.8))
            .collect();
        for k in 0..3 {
            let a = points[k];
            let z = points[(k + 1) % 3];
            let mid = (a + z) / 2.0;
            // Each side of the brim bows in toward the crown and stands up.
            let bow = base + (mid - base) * 0.6 + UP * (h * 0.28);
            let inner = base + (mid - base) * 0.35;
            for (p, q, r) in [(a, bow, inner), (bow, z, inner)] {
                b.tri([p, q, r], FELT, [one(head); 3]);
                b.tri([r, q, p], FELT, [one(head); 3]);
            }
            b.tri([a, inner, z], FELT, [one(head); 3]);
            b.tri([z, inner, a], FELT, [one(head); 3]);
            chain(b, &[a, bow, z], h * 0.025, h * 0.025, GOLD, head);
        }
    }

    /// A captain's hat: a broad black brim turned up at one side, a tall crown, and a white plume.
    fn captain_hat(&self, b: &mut Build) {
        let t = self.t;
        let (hc, h) = (t.hc, t.h);
        let head = bone("head");
        let base = hc + UP * (h * 0.36);
        b.egg(
            base + UP * (h * 0.2),
            Vec3::new(h * 0.46, h * 0.38, h * 0.48),
            X,
            UP,
            0.1,
            FELT,
            head,
            12,
        );
        let n = 20;
        let rim: Vec<Vec3> = (0..=n)
            .map(|k| {
                let a = TAU * k as f32 / n as f32;
                // Turned up on the left side.
                let up = (a.sin()).max(0.0).powi(2) * h * 0.55;
                base + Vec3::new(a.sin() * h * 0.9, up, a.cos() * h * 0.9)
            })
            .collect();
        for k in 0..n {
            b.tri([base, rim[k + 1], rim[k]], FELT, [one(head); 3]);
            b.tri([base, rim[k], rim[k + 1]], FELT, [one(head); 3]);
        }
        chain(b, &rim, h * 0.03, h * 0.03, GOLD, head);
        // The plume, sweeping back from the turned-up side.
        let root = base + Vec3::new(h * 0.55, h * 0.3, h * 0.1);
        for k in 0..5 {
            let f = k as f32 / 4.0;
            let a = root + Vec3::new(0.0, f * h * 0.08, -f * h * 0.3);
            let z = a + Vec3::new(-h * 0.1, h * (0.35 - 0.1 * f), -h * (0.7 + 0.2 * f));
            b.tube(
                a,
                z,
                UP,
                4,
                &[0.0, 0.5, 1.0],
                move |g| (h * 0.1 * (1.0 - g) + 0.003, h * 0.02),
                move |_| PLUME,
                move |_| one(head),
                true,
            );
        }
    }

    /// A wooden peg below the right knee, strapped to the thigh in a leather cup. The leg below
    /// the knee is cut away (toon.rs's cut_bones), so the peg goes with the thigh.
    fn peg_leg(&self, b: &mut Build) {
        let t = self.t;
        let (j, u) = (t.j, t.u);
        let m = Vec3::new(-1.0, 1.0, 1.0);
        let (hip, knee, ankle) = (j.hip * m, j.knee * m, j.ankle * m);
        let th = bone("thigh_r");
        let r = t.shape.limbs[2];
        // The cup round the stump, just below the knee.
        let cup = knee - (knee - hip).normalize() * (0.02 * u);
        b.tube(
            cup + (hip - knee) * 0.25,
            cup - UP * (0.18 * u),
            X,
            8,
            &[0.0, 1.0],
            move |f| (r * (1.15 - 0.3 * f), r * (1.15 - 0.3 * f)),
            move |_| LEATHER,
            move |_| one(th),
            true,
        );
        for f in [0.1f32, 0.2] {
            chain(
                b,
                &ring(knee + (hip - knee) * f, X, FWD, r * 1.2, 8),
                0.02 * u,
                0.02 * u,
                STRAP,
                th,
            );
        }
        // The peg, straight down the way the thigh points, to the ground.
        let foot = Vec3::new(ankle.x, 0.0, ankle.z);
        let top = cup - UP * (0.16 * u);
        b.tube(
            top,
            foot + UP * (0.02 * u),
            X,
            8,
            &[0.0, 0.2, 1.0],
            move |f| (r * (0.55 - 0.25 * f), r * (0.55 - 0.25 * f)),
            move |_| WOOD,
            move |_| one(th),
            true,
        );
        chain(
            b,
            &ring(foot + UP * (0.05 * u), X, FWD, r * 0.32, 8),
            0.02 * u,
            0.02 * u,
            IRON,
            th,
        );
    }

    /// An iron hook for the left hand, set in a leather cup strapped to the forearm. The hand is
    /// cut away (toon.rs's cut_bones), so the hook goes with the forearm.
    fn hook_hand(&self, b: &mut Build) {
        let t = self.t;
        let (j, u) = (t.j, t.u * 1.7);
        let (elb, wri) = (j.elbow, j.wrist);
        let fore = bone("lowerarm_l");
        let dir = (wri - elb).normalize();
        let r = t.shape.limbs[1] * 1.25;
        b.tube(
            wri - dir * (0.2 * u),
            wri + dir * (0.05 * u),
            UP,
            8,
            &[0.0, 1.0],
            move |f| (r * (1.0 - 0.2 * f), r * (1.0 - 0.2 * f)),
            move |_| LEATHER,
            move |_| one(fore),
            true,
        );
        chain(
            b,
            &ring(
                wri - dir * (0.12 * u),
                dir.cross(FWD).normalize(),
                FWD,
                r * 1.05,
                8,
            ),
            0.015 * u,
            0.015 * u,
            STRAP,
            fore,
        );
        // The hook: a shank out of the cup, curving forward and up to a point.
        let shank = wri + dir * (0.18 * u);
        let out = FWD;
        let pts: Vec<Vec3> = (0..=8)
            .map(|k| {
                let a = PI * 1.15 * k as f32 / 8.0;
                let c = shank + dir * (0.06 * u) + out * (0.06 * u);
                c - out * (a.cos() * 0.06 * u) + dir * (a.sin() * 0.07 * u)
            })
            .collect();
        chain(
            b,
            &[wri + dir * (0.05 * u), shank],
            0.018 * u,
            0.016 * u,
            IRON,
            fore,
        );
        chain(b, &pts, 0.016 * u, 0.006 * u, IRON, fore);
    }

    /// A green parrot perched on the right shoulder, red in its wings, a hooked yellow beak.
    fn parrot(&self, b: &mut Build) {
        let t = self.t;
        let (j, u) = (t.j, t.u * 2.6);
        let on = bone("clavicle_r");
        let perch = Vec3::new(-j.shoulder.x * 0.85, j.shoulder.y + 0.08 * u, 0.0);
        let body = perch + UP * (0.16 * u);
        b.egg(
            body,
            Vec3::new(0.08 * u, 0.15 * u, 0.09 * u),
            X,
            (UP + FWD * 0.2).normalize(),
            0.25,
            PARROT,
            on,
            10,
        );
        let head = body + UP * (0.17 * u) + FWD * (0.04 * u);
        b.ball(head, Vec3::splat(0.07 * u), 0.0, PARROT, on, 8);
        cone(
            b,
            head + FWD * (0.06 * u),
            head + FWD * (0.1 * u) - UP * (0.06 * u),
            0.03 * u,
            0.025 * u,
            PARROT_BEAK,
            on,
        );
        for sx in [1.0f32, -1.0] {
            b.ball(
                head + Vec3::new(sx * 0.05 * u, 0.02 * u, 0.03 * u),
                Vec3::splat(0.012 * u),
                0.0,
                FELT,
                on,
                5,
            );
            let w = body + Vec3::new(sx * 0.075 * u, 0.02 * u, -0.02 * u);
            b.egg(
                w,
                Vec3::new(0.02 * u, 0.12 * u, 0.06 * u),
                X,
                (UP - FWD * 0.3).normalize(),
                0.5,
                PARROT_WING,
                on,
                8,
            );
        }
        let tail = body - UP * (0.12 * u) - FWD * (0.06 * u);
        cone(
            b,
            tail,
            tail - UP * (0.2 * u) - FWD * (0.12 * u),
            0.04 * u,
            0.015 * u,
            PARROT_WING,
            on,
        );
        for sx in [0.03f32, -0.03] {
            cone(
                b,
                perch + X * (sx * u) + UP * (0.02 * u),
                perch + X * (sx * u),
                0.012 * u,
                0.012 * u,
                FELT,
                on,
            );
        }
    }

    /// A cow's horn on a cord at the right hip, brass at its mouth.
    fn signal_horn(&self, b: &mut Build) {
        let u = self.t.u * 1.6;
        let (y, [wx, wz]) = self.waist();
        let pelvis = bone("pelvis");
        let mouth = Vec3::new(-wx * 1.15, y - 0.1 * u, wz * 0.5);
        let pts: Vec<Vec3> = (0..=6)
            .map(|k| {
                let f = k as f32 / 6.0;
                mouth
                    + Vec3::new(
                        f * 0.05 * u,
                        -f * 0.18 * u + (f * PI).sin() * 0.06 * u,
                        -f * 0.4 * u,
                    )
            })
            .collect();
        chain(b, &pts, 0.07 * u, 0.015 * u, HORN, pelvis);
        chain(
            b,
            &ring(mouth, UP, X, 0.07 * u, 8),
            0.015 * u,
            0.015 * u,
            BRASS,
            pelvis,
        );
    }

    /// A canvas satchel of clay grenades at the left hip, their fuses showing, and one in the
    /// left hand.
    fn grenade_bag(&self, b: &mut Build) {
        let t = self.t;
        let u = t.u * 2.0;
        let (y, [wx, wz]) = self.waist();
        let pelvis = bone("pelvis");
        let at = Vec3::new(wx * 1.2, y - 0.2 * u, wz * 0.1);
        slab(
            b,
            at - UP * (0.14 * u),
            at + UP * (0.12 * u),
            FWD,
            0.16 * u,
            0.08 * u,
            LINEN,
            one(pelvis),
        );
        for k in 0..3 {
            let p = at + UP * (0.14 * u) + FWD * ((k as f32 - 1.0) * 0.08 * u);
            b.ball(p, Vec3::splat(0.055 * u), 0.0, FELT, pelvis, 8);
            cone(
                b,
                p + UP * (0.05 * u),
                p + UP * (0.1 * u),
                0.008 * u,
                0.008 * u,
                ROPE,
                pelvis,
            );
        }
        chain(
            b,
            &[
                at + UP * (0.12 * u),
                Vec3::new(-t.chest[0] * 0.6, t.j.neck.y, 0.0),
            ],
            0.025 * u,
            0.025 * u,
            STRAP,
            t.back_bone(at.y + 0.5 * u),
        );
        let hand = bone("hand_l");
        let g = t.grip(1.0);
        b.ball(g, Vec3::splat(0.07 * u), 0.0, FELT, hand, 8);
        cone(
            b,
            g + UP * (0.06 * u),
            g + UP * (0.13 * u),
            0.01 * u,
            0.01 * u,
            ROPE,
            hand,
        );
    }

    /// A coil of rope over the left shoulder and an iron grapnel hung at the right hip.
    fn grapple(&self, b: &mut Build) {
        let t = self.t;
        let (j, u) = (t.j, t.u * 1.3);
        let s3 = bone("spine_03");
        let c = Vec3::new(t.chest[0] * 0.2, j.spine_02.y + 0.1 * u, 0.0);
        let axis = Vec3::new(0.6, 0.8, 0.0).normalize();
        let side = axis.cross(FWD).normalize();
        for k in 0..3 {
            let pts = ring(
                c + axis * (k as f32 * 0.03 * u),
                side * (t.chest[0] * 1.35),
                FWD * (t.chest[1] * 1.35),
                1.0,
                16,
            );
            chain(b, &pts, 0.03 * u, 0.03 * u, ROPE, s3);
        }
        let (y, [wx, _]) = self.waist();
        let pelvis = bone("pelvis");
        let top = Vec3::new(-wx * 1.15, y, 0.0);
        let low = top - UP * (0.35 * u);
        chain(b, &[top, low], 0.02 * u, 0.02 * u, IRON, pelvis);
        for k in 0..4 {
            let a = TAU * k as f32 / 4.0 + 0.4;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            chain(
                b,
                &[
                    low,
                    low + out * (0.1 * u) - UP * (0.02 * u),
                    low + out * (0.14 * u) + UP * (0.08 * u),
                ],
                0.018 * u,
                0.008 * u,
                IRON,
                pelvis,
            );
        }
    }

    /// A wooden crutch in the left hand, its padded rest under the arm.
    fn crutch(&self, b: &mut Build) {
        let t = self.t;
        let u = t.u;
        let hand = bone("hand_l");
        let g = t.grip(1.0);
        let foot = Vec3::new(g.x + 0.05 * u, 0.0, g.z + 0.1 * u);
        let top = g + UP * (0.6 * u);
        chain(b, &[foot, top], 0.035 * u, 0.03 * u, WOOD, hand);
        b.tube(
            top - X * (0.12 * u),
            top + X * (0.12 * u),
            UP,
            6,
            &[0.0, 1.0],
            move |_| (0.05 * u, 0.05 * u),
            move |_| LEATHER,
            move |_| one(hand),
            true,
        );
        b.tube(
            g - X * (0.06 * u),
            g + X * (0.06 * u),
            UP,
            6,
            &[0.0, 1.0],
            move |_| (0.025 * u, 0.025 * u),
            move |_| WOOD,
            move |_| one(hand),
            true,
        );
        b.ball(foot + UP * (0.03 * u), Vec3::splat(0.045 * u), 0.0, IRON, hand, 6);
    }

    /// A green glass bottle at the belt, corked.
    fn bottle(&self, b: &mut Build) {
        let u = self.t.u * 1.7;
        let (y, [wx, wz]) = self.waist();
        let pelvis = bone("pelvis");
        let at = Vec3::new(-wx * 0.9, y - 0.22 * u, wz * 0.75);
        b.tube(
            at - UP * (0.14 * u),
            at + UP * (0.08 * u),
            X,
            8,
            &[0.0, 1.0],
            move |_| (0.07 * u, 0.07 * u),
            move |_| GLASS,
            move |_| one(pelvis),
            true,
        );
        b.tube(
            at + UP * (0.08 * u),
            at + UP * (0.2 * u),
            X,
            6,
            &[0.0, 1.0],
            move |f| {
                (
                    0.07 * u * (1.0 - 0.6 * f.min(0.4) / 0.4) + 0.0,
                    0.07 * u * (1.0 - 0.6 * f.min(0.4) / 0.4),
                )
            },
            move |_| GLASS,
            move |_| one(pelvis),
            true,
        );
        b.ball(
            at + UP * (0.22 * u),
            Vec3::new(0.03 * u, 0.03 * u, 0.03 * u),
            0.0,
            WOOD,
            pelvis,
            6,
        );
    }
}
