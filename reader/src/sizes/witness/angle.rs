//! The places of angles: two arrows on one round line, next to each other.
//! Provenance: original code, school geometry.

use super::super::arrows::{Arrow, Arrows};
use super::super::geometry::{Area, around, dot, minus, unit};
use super::super::ground::Ground;
use super::{Span, Way};
use crate::shapes::{Point, distance};
use std::f64::consts::TAU;

/// Points: how far a tip may lie from the round line, and the smallest one.
const OFF: f64 = 0.8;
const LEAST: f64 = 6.0;

fn span(centre: Point, radius: f64, [a, b]: [(usize, &Arrow); 2], turn: f64) -> Span {
    let at = unit(minus(a.1.tip, centre));
    let (cos, sin) = ((turn / 2.0).cos(), (turn / 2.0).sin());
    let way = [at[0] * cos - at[1] * sin, at[0] * sin + at[1] * cos];
    let top = [centre[0] + way[0] * radius, centre[1] + way[1] * radius];
    Span {
        view: None,
        from: a.1.tip,
        to: b.1.tip,
        feet: [a.1.tip, b.1.tip],
        way: Way::Angle,
        round: None,
        others: Vec::new(),
        angle: Some(turn.to_degrees()),
        tails: [0.0; 2],
        // The middle of its round line, and the middle of the round.
        arms: vec![vec![centre, top]],
        marks: vec![a.0, b.0],
        through: false,
        bare: false,
    }
}

pub fn angles(ground: &Ground, arrows: &Arrows) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let mut seen: Vec<(Point, f64)> = Vec::new();
    for arc in ground
        .arcs
        .iter()
        .filter(|a| a.radius >= LEAST && a.sweep < 6.2)
    {
        let is_known =
            |s: &(Point, f64)| distance(s.0, arc.centre) < 0.5 && (s.1 - arc.radius).abs() < 0.5;
        if seen.iter().any(is_known) || out.len() > 200 {
            continue;
        }
        seen.push((arc.centre, arc.radius));
        let area: Area = around(arc.centre, arc.radius + 1.0);
        let here = arrows
            .tips
            .within(area)
            .into_iter()
            .map(|i| (i, &arrows.all[i]));
        // Along the round line, not across it as the arrow of a radius.
        let mut on: Vec<(f64, usize, &Arrow)> = here
            .filter(|(_, a)| {
                (distance(a.tip, arc.centre) - arc.radius).abs() < OFF
                    && dot(a.way, unit(minus(a.tip, arc.centre))).abs() < 0.35
            })
            .map(|(i, a)| {
                let d = minus(a.tip, arc.centre);
                (d[1].atan2(d[0]).rem_euclid(TAU), i, a)
            })
            .collect();
        on.sort_by(|a, b| a.0.total_cmp(&b.0));
        for n in 0..on.len() {
            let (a, b) = (&on[n], &on[(n + 1) % on.len()]);
            let turn = (b.0 - a.0).rem_euclid(TAU);
            if a.1 != b.1 && turn > 0.02 && turn < 6.2 {
                out.push(span(arc.centre, arc.radius, [(a.1, a.2), (b.1, b.2)], turn));
            }
        }
    }
    out
}
