//! The loupe: a circular magnifier for an Entity too small to pick out at its
//! regional zoom (Anguilla, the two halves of Saint-Martin).
//!
//! A fixed top-right circle shows a close zoom around the target, joined by
//! tangent leader lines to a marker ring over the target on the map. Its content
//! is a `<use>` of one rendered map copy inside a nested `<svg>` whose `viewBox`
//! is the zoom window — no second path tree.

use dioxus::prelude::*;

use super::{copy_id, pin_class, svg_num, Frame, VIEWPORT_ASPECT, WRAP_COPIES};

/// Assumed Review viewport width in CSS pt (≈ an iPhone), converting projected
/// units to on-screen size.
const VIEWPORT_PT: f64 = 390.0;
/// An Entity whose on-screen extent at its regional frame is below this (pt)
/// gets the loupe. Anguilla renders ≈ 3pt, St-Barthélemy ≈ 1.4pt.
const THRESHOLD_PT: f64 = 8.0;
/// The zoom window is this many times the Entity's extent — wide enough to keep
/// near neighbours (Anguilla / St Martin / St Barths) in view…
const ZOOM_FACTOR: f64 = 3.0;
/// …floored at this many degrees so a pinpoint (Vatican) still shows context.
const MIN_ZOOM_DEG: f64 = 0.6;
/// Loupe diameter as a fraction of the frame span, i.e. of the screen width.
const LOUPE_FRACTION: f64 = 0.42;
/// Loupe offset from the top of the viewport (pt): clears the status strip under
/// a notched iPhone's ≈ 59pt safe-area inset.
const TOP_PT: f64 = 104.0;
/// Loupe offset from the right edge (pt).
const EDGE_PT: f64 = 14.0;

impl Frame {
    /// The Entity's extent in post-correction user units: the larger of its
    /// cos-corrected bbox width and its height.
    fn extent(&self, bbox: [f64; 4]) -> f64 {
        let [min_x, min_y, max_x, max_y] = bbox;
        ((max_x - min_x) * self.scale_x).max(max_y - min_y)
    }

    /// Whether the Entity with framing `bbox` renders too small at this frame to
    /// be told apart, and so gets the loupe: its on-screen [extent](Self::extent)
    /// is under [`THRESHOLD_PT`].
    fn needs_loupe(&self, bbox: [f64; 4]) -> bool {
        self.extent(bbox) * VIEWPORT_PT / self.span < THRESHOLD_PT
    }

    /// The loupe for the Entity with framing `bbox` and `centroid`, this frame's
    /// target. Always built for a framed Card so its nodes stay in the tree
    /// (Dioxus #2274); [`Loupe::active`] says whether it shows.
    pub fn loupe(&self, bbox: [f64; 4], centroid: [f64; 2]) -> Loupe {
        let (cx, cy) = (self.center_x, self.center_y);
        let window_size = (self.extent(bbox) * ZOOM_FACTOR).max(MIN_ZOOM_DEG);
        let pt = self.span / VIEWPORT_PT;
        let diameter = self.span * LOUPE_FRACTION;
        let radius = diameter / 2.0;
        let lens_center = (
            cx + self.span / 2.0 - EDGE_PT.mul_add(pt, radius),
            cy - self.span / VIEWPORT_ASPECT / 2.0 + TOP_PT.mul_add(pt, radius),
        );
        // Outer units → loupe units, for mapping the pin into the lens.
        let k = diameter / window_size;
        // The frame centre is on the asset's continuous x axis, which runs past
        // ±180; the copy shifted nearest to it draws what's there.
        let (copy, _) = WRAP_COPIES
            .into_iter()
            .min_by(|(_, a), (_, b)| (cx - a).abs().total_cmp(&(cx - b).abs()))
            .unwrap_or(("wrap-main", 0.0));
        Loupe {
            active: self.needs_loupe(bbox),
            copy,
            target: (cx, cy),
            window_size,
            lens_center,
            radius,
            stroke_width: window_size * pt / diameter,
            pin: (
                (self.correct_x(centroid[0]) - cx).mul_add(k, lens_center.0),
                (centroid[1] - cy).mul_add(k, lens_center.1),
            ),
            pin_size: self.pin_font_size(),
            leaders: tangents((cx, cy), window_size / 2.0, lens_center, radius),
        }
    }
}

/// A line segment `(x1, y1, x2, y2)`.
type Segment = (f64, f64, f64, f64);

/// The loupe's geometry for one framed Entity, in the outer `viewBox`'s
/// post-correction user units.
#[derive(Debug, Clone, PartialEq)]
pub struct Loupe {
    /// Whether the Entity is small enough to show the loupe.
    active: bool,
    /// Key of the [wrap copy](WRAP_COPIES) the zoom window looks into.
    copy: &'static str,
    /// The target's centre — the frame centre — and so the marker ring's.
    target: (f64, f64),
    /// Side of the square zoom window; the marker ring's diameter.
    window_size: f64,
    lens_center: (f64, f64),
    radius: f64,
    /// A 1pt boundary stroke in loupe units. It's set on the `<use>`: the map's
    /// `[&_path]` stroke rule doesn't reach its shadow-tree clones.
    stroke_width: f64,
    /// Reveal pin: the centroid mapped into the loupe.
    pin: (f64, f64),
    pin_size: f64,
    /// Leader lines, marker ring to loupe; `None` if the circles overlap.
    leaders: Option<[Segment; 2]>,
}

impl Loupe {
    /// Whether the loupe shows — the main-map pin yields to the loupe's.
    pub const fn active(&self) -> bool {
        self.active
    }

    /// The `<use href>` of the map copy the target sits in.
    fn href(&self) -> String {
        format!("#{}", copy_id(self.copy))
    }
}

/// External tangent segments from circle (`c1`, `r1`) to circle (`c2`, `r2`);
/// `None` when one circle contains the other.
fn tangents(c1: (f64, f64), r1: f64, c2: (f64, f64), r2: f64) -> Option<[Segment; 2]> {
    let (dx, dy) = (c2.0 - c1.0, c2.1 - c1.1);
    let d = dx.hypot(dy);
    if d <= (r1 - r2).abs() {
        return None;
    }
    let theta = dy.atan2(dx);
    let alpha = ((r1 - r2) / d).acos();
    let segment = |a: f64| {
        let (cos, sin) = (a.cos(), a.sin());
        (
            r1.mul_add(cos, c1.0),
            r1.mul_add(sin, c1.1),
            r2.mul_add(cos, c2.0),
            r2.mul_add(sin, c2.1),
        )
    };
    Some([segment(theta + alpha), segment(theta - alpha)])
}

/// Ring and leader-line colour.
const RING: &str = "#ffffff";
const NON_SCALING: &str = "vector-effect:non-scaling-stroke";

/// The loupe, drawn inside the map's outer `<svg>` over the map. Every node is
/// always present for a framed Card and `display` toggles on
/// [`Loupe::active`], like the reveal pin's class (Dioxus #2274). When `pin` is
/// set the reveal 📍 drops inside the loupe.
///
/// The clip is an SVG `<clipPath>` in outer coordinates on a wrapping `<g>`: a
/// CSS `clip-path` on the nested `<svg>` resolves against the outer viewport, and
/// a `clipPath` on the nested svg itself resolves in its `viewBox` space.
#[component]
pub fn LoupeOverlay(loupe: Loupe, pin: bool) -> Element {
    let leaders = loupe.leaders.unwrap_or_default();
    let (tx, ty) = (svg_num(loupe.target.0), svg_num(loupe.target.1));
    let (lx, ly, r) = (
        svg_num(loupe.lens_center.0),
        svg_num(loupe.lens_center.1),
        svg_num(loupe.radius),
    );
    let half = loupe.window_size / 2.0;
    let window = format!(
        "{} {} {} {}",
        svg_num(loupe.target.0 - half),
        svg_num(loupe.target.1 - half),
        svg_num(loupe.window_size),
        svg_num(loupe.window_size),
    );
    let diameter = svg_num(loupe.radius * 2.0);
    rsx! {
        g {
            id: "loupe",
            "display": if loupe.active { "inline" } else { "none" },
            for (i, (x1, y1, x2, y2)) in leaders.into_iter().enumerate() {
                line { key: "{i}", x1: svg_num(x1), y1: svg_num(y1), x2: svg_num(x2), y2: svg_num(y2),
                    stroke: RING, "stroke-width": "1.5", "stroke-opacity": "0.8", style: NON_SCALING }
            }
            circle { cx: "{tx}", cy: "{ty}", r: svg_num(half), fill: "none",
                stroke: RING, "stroke-width": "2", style: NON_SCALING }
            defs {
                clipPath { id: "loupe-clip",
                    circle { cx: "{lx}", cy: "{ly}", r: "{r}" }
                }
            }
            // Masks the regional map beneath the lens.
            circle { cx: "{lx}", cy: "{ly}", r: "{r}", style: "fill:var(--color-ocean)" }
            g { "clip-path": "url(#loupe-clip)",
                svg {
                    x: svg_num(loupe.lens_center.0 - loupe.radius),
                    y: svg_num(loupe.lens_center.1 - loupe.radius),
                    width: "{diameter}",
                    height: "{diameter}",
                    view_box: "{window}",
                    r#use {
                        href: loupe.href(),
                        "stroke-width": svg_num(loupe.stroke_width),
                        "stroke-linejoin": "round",
                        style: "stroke:var(--color-land-edge)",
                    }
                }
                text {
                    x: svg_num(loupe.pin.0),
                    y: svg_num(loupe.pin.1),
                    "font-size": svg_num(loupe.pin_size),
                    "text-anchor": "middle",
                    class: pin_class(pin),
                    "📍"
                }
            }
            circle { cx: "{lx}", cy: "{ly}", r: "{r}", fill: "none",
                stroke: RING, "stroke-width": "3",
                style: "{NON_SCALING};filter:drop-shadow(0 2px 6px #000a)" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deck::Deck;

    fn frame_for(deck: &Deck, code: &str) -> (Frame, [f64; 4]) {
        let bbox = deck.get(code).unwrap().entity.bbox;
        (Frame::for_bbox(bbox), bbox)
    }

    #[test]
    fn a_speck_on_the_equator_gets_the_loupe_and_a_larger_islet_does_not() {
        // 0.4° wide in a 21.6° window on a 390pt screen ≈ 7.2pt: under the 8pt bar.
        let speck = [-0.2, -0.2, 0.2, 0.2];
        assert!(Frame::for_bbox(speck).needs_loupe(speck));
        // 0.5° in a 21.7° window ≈ 9.0pt: legible on its own.
        let islet = [-0.25, -0.25, 0.25, 0.25];
        assert!(!Frame::for_bbox(islet).needs_loupe(islet));
    }

    #[test]
    fn the_threshold_measures_width_after_the_cos_correction() {
        // 0.8° of longitude at 60°N is 0.4° on screen once x is halved — a speck,
        // though the raw bbox width would clear the bar.
        let high = [-0.4, -60.05, 0.4, -59.95];
        assert!(Frame::for_bbox(high).needs_loupe(high));
    }

    #[test]
    fn the_zoom_window_looks_into_the_wrap_copy_the_target_sits_in() {
        // A speck at 200° on the asset's continuous x axis is drawn at −160° by
        // the east (+360°) copy; one at −200° by the west copy.
        let east = [199.9, -0.1, 200.1, 0.1];
        assert_eq!(
            Frame::for_bbox(east).loupe(east, [200.0, 0.0]).href(),
            "#wm-wrap-e"
        );
        let west = [-200.1, -0.1, -199.9, 0.1];
        assert_eq!(
            Frame::for_bbox(west).loupe(west, [-200.0, 0.0]).href(),
            "#wm-wrap-w"
        );
    }

    #[test]
    fn real_deck_wallis_and_futuna_by_the_seam_uses_the_map_proper() {
        let deck = Deck::load().unwrap();
        let card = deck.get("WLF").unwrap();
        let frame = Frame::for_bbox(card.entity.bbox);
        let loupe = frame.loupe(card.entity.bbox, card.entity.centroid);
        assert!(loupe.active());
        assert_eq!(loupe.href(), "#wm-wrap-main");
    }

    #[test]
    fn real_deck_no_loupe_window_straddles_a_copy_edge() {
        // The loupe `<use>`s one copy, so a window crossing ±180° would show that
        // copy's bare edge. No Deck speck sits that close to the seam.
        let deck = Deck::load().unwrap();
        for card in deck.cards() {
            let frame = Frame::for_bbox(card.entity.bbox);
            let loupe = frame.loupe(card.entity.bbox, card.entity.centroid);
            if !loupe.active() {
                continue;
            }
            let shift = WRAP_COPIES
                .iter()
                .find(|(k, _)| *k == loupe.copy)
                .unwrap()
                .1;
            let raw_half = loupe.window_size / frame.scale_x() / 2.0;
            let reach = (frame.center_x - shift).abs() + raw_half;
            assert!(reach < 180.0, "{} window reaches {reach}°", card.code);
        }
    }

    #[test]
    fn real_deck_specks_get_the_loupe_and_japan_does_not() {
        let deck = Deck::load().unwrap();
        for code in ["AIA", "MAF", "SXM", "BLM", "MLT"] {
            let (frame, bbox) = frame_for(&deck, code);
            assert!(frame.needs_loupe(bbox), "{code} should get the loupe");
        }
        for code in ["JPN", "FRA", "JAM"] {
            let (frame, bbox) = frame_for(&deck, code);
            assert!(!frame.needs_loupe(bbox), "{code} should not get the loupe");
        }
    }
}
