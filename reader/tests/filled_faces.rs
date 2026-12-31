//! Faces that are filled with a color (#363): the same lines and sizes come out as from the same sheet without the fill, from a PNG and
//! from a JPEG of middling quality. Hatching stays hatching, a shaded view in perspective stays out, and a page with too much on it
//! says what to do. The sheets are made up: tests/made-pictures, drawn by tests/sheets/fills.py. Original code.

use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Kind, Unit};
use pdf2sc_reader::{Page, Refusal};
use std::path::Path;

/// Points: a shorter line is a stroke of a letter.
const LONG: f64 = 12.0;
/// Points: about two pixels of these sheets.
const OFF: f64 = 2.0;

type Line = [[f64; 2]; 2];
type Rgb = [u8; 3];

const WHITE: Rgb = [255; 3];
const BLACK: Rgb = [0; 3];

fn file(name: &str) -> Shot {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests");
    Shot::open(&std::fs::read(path.join(name)).unwrap()).unwrap()
}

fn read(name: &str) -> Page {
    file(&format!("made-pictures/{name}")).read().unwrap()
}

fn lengths(page: &Page) -> Vec<f64> {
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap().sizes;
    assert!(sizes.iter().all(|s| s.kind == Kind::Length));
    let mut all: Vec<f64> = sizes.iter().map(|s| s.value.unwrap()).collect();
    all.sort_by(f64::total_cmp);
    all
}

fn long([a, b]: &Line) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn lines(page: &Page, least: f64) -> Vec<Line> {
    let all = page.lines.iter().map(|l| l.0);
    all.filter(|l| long(l) >= least).collect()
}

/// Is this place on one of the lines?
fn is_on(p: [f64; 2], all: &[Line]) -> bool {
    all.iter().any(|[a, b]| {
        let way = [b[0] - a[0], b[1] - a[1]];
        let part = (p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1];
        let part = (part / (way[0] * way[0] + way[1] * way[1])).clamp(0.0, 1.0);
        (p[0] - a[0] - part * way[0]).hypot(p[1] - a[1] - part * way[1]) <= OFF
    })
}

/// The places along these lines, a point from each other, that lie on none of the others.
fn missing(of: &[Line], on: &[Line]) -> Vec<[f64; 2]> {
    let places = of.iter().flat_map(|l| {
        let n = long(l).ceil();
        let at = move |i: f64, k: usize| l[0][k] + (l[1][k] - l[0][k]) * i / n;
        (0..=n as usize).map(move |i| [at(i as f64, 0), at(i as f64, 1)])
    });
    places.filter(|p| !is_on(*p, on)).collect()
}

fn same_as_its_twin(case: &str, twin: &str, sizes: &[f64]) {
    for end in ["png", "jpg"] {
        let (name, twin) = (
            format!("plate-filled-{case}.{end}"),
            format!("{twin}.{end}"),
        );
        let (own, bare) = (read(&name), read(&twin));
        assert_eq!(lengths(&bare), sizes, "{twin}");
        assert_eq!(lengths(&own), sizes, "{name}");
        assert_eq!((own.images, bare.images), (0, 0), "{name}");
        // A line can be in pieces, and one of them short.
        let more = missing(&lines(&own, LONG), &lines(&bare, 0.0));
        let less = missing(&lines(&bare, LONG), &lines(&own, 0.0));
        assert!(more.is_empty(), "{name} has lines at {more:.0?}");
        assert!(less.is_empty(), "{name} has no lines at {less:.0?}");
        assert_eq!(own.arcs.len(), bare.arcs.len(), "{name}");
        for ((a, _), (b, _)) in own.arcs.iter().zip(&bare.arcs) {
            let off = (a.centre[0] - b.centre[0]).hypot(a.centre[1] - b.centre[1]);
            assert!(off < 1.0 && (a.radius - b.radius).abs() < 1.0, "{name}");
        }
    }
}

const PLATE: [f64; 5] = [38.0, 40.0, 60.0, 66.0, 90.0];

#[test]
fn a_face_in_one_tone() {
    same_as_its_twin("one-tone", "plate-bare", &PLATE);
}

#[test]
fn a_face_whose_tone_runs_in_two_directions() {
    same_as_its_twin("two-ways", "plate-bare", &PLATE);
}

#[test]
fn light_lines_and_a_light_size_on_a_dark_face() {
    same_as_its_twin("light-lines", "plate-bare", &PLATE);
}

#[test]
fn a_face_without_a_line_around_it_has_its_rim() {
    same_as_its_twin("no-rim", "plate-bare", &PLATE);
}

#[test]
fn a_hole_in_a_face_is_a_hole() {
    same_as_its_twin("hole", "plate-bare-hole", &PLATE);
}

#[test]
fn two_views_in_two_colors() {
    let sizes = [&[14.0], &PLATE[..]].concat();
    same_as_its_twin("two-views", "plate-bare-two-views", &sizes);
}

/// A picture of 600 x 400 pixels, light on dark or dark on light.
fn picture(pixel: impl Fn(i32, i32) -> Rgb) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 600, 400);
    encoder.set_color(png::ColorType::Rgb);
    let places = (0..400).flat_map(|y| (0..600).map(move |x| (x, y)));
    let all: Vec<u8> = places.flat_map(|(x, y)| pixel(x, y)).collect();
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&all).unwrap();
    writer.finish().unwrap();
    out
}

/// How many pixels are dark in what the reader works with, in this box.
fn dark(bytes: &[u8], [x0, y0, x1, y1]: [usize; 4]) -> usize {
    let shot = Shot::open(bytes).unwrap();
    let ([w, _], all) = shot.picture();
    let rows = (y0..y1).map(|y| &all[y * w + x0..y * w + x1]);
    rows.flatten().filter(|v| **v < 128).count()
}

fn is_in(x: i32, y: i32, [x0, y0, x1, y1]: [i32; 4]) -> bool {
    (x0..x1).contains(&x) && (y0..y1).contains(&y)
}

#[test]
fn a_fill_goes_and_hatching_stays() {
    const FACE: [i32; 4] = [100, 100, 300, 300];
    let filled = picture(|x, y| {
        if is_in(x, y, FACE) {
            [90, 200, 120]
        } else {
            WHITE
        }
    });
    let hatched = picture(|x, y| match is_in(x, y, FACE) && (x + y) % 9 < 2 {
        true => [0, 90, 200],
        false => WHITE,
    });
    assert_eq!(dark(&filled, [110, 110, 290, 290]), 0);
    let rim = dark(&filled, [90, 150, 110, 250]);
    assert!((200..=400).contains(&rim), "{rim}");
    let lines = dark(&hatched, [110, 110, 290, 290]);
    assert!((7000..7400).contains(&lines), "{lines}");
}

/// The three sides of a block as a CAD program shades them, side by side; and a face that fades away into the paper. Neither has a rim
/// that is a view, so nothing is taken out and no edge is made up.
#[test]
fn shaded_sides_and_a_shadow_stay_as_they_are() {
    let block = picture(|x, y| match () {
        () if is_in(x, y, [100, 100, 250, 150]) => [200, 205, 210],
        () if is_in(x, y, [100, 150, 250, 300]) => [150, 155, 160],
        () if is_in(x, y, [250, 100, 320, 300]) => [100, 105, 110],
        () => WHITE,
    });
    let shadow = picture(|x, y| {
        let off = f64::from(x - 300).hypot(f64::from(y - 200));
        [(120.0 + off).min(255.0) as u8; 3]
    });
    for bytes in [&block, &shadow] {
        let shot = Shot::open(bytes).unwrap();
        let (_, all) = shot.picture();
        assert_eq!(
            all[200 * 600 + 180],
            if bytes == &block { 150 } else { 240 }
        );
        assert_eq!(
            all.iter().min(),
            Some(if bytes == &block { &100 } else { &120 })
        );
    }
}

/// The picture views of these sheets are shaded: each is left out as before, and no line of it is in a view.
#[test]
fn a_shaded_view_in_perspective_is_still_left_out() {
    for name in ["shelf-bracket", "hinge-block", "drill-guide"] {
        assert!(
            file(&format!("shots/{name}-150.png"))
                .read()
                .unwrap()
                .images
                > 0
        );
    }
}

/// Rings close to each other all over a sheet: too much on it. In colors that lie side by side the message names the colors, and it says
/// each time what to do.
#[test]
fn too_much_on_a_picture_says_what_to_do() {
    let ring = |x: i32, y: i32| {
        let (x, y) = (f64::from(x % 14) - 6.0, f64::from(y % 20) - 9.0);
        (3.0..4.8).contains(&x.hypot(0.7 * y))
    };
    let crowded = |sides: bool| {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, 2400, 1800);
        encoder.set_color(png::ColorType::Rgb);
        let pixel = |x: i32, y: i32| match () {
            () if sides && is_in(x, y, [200, 1300, 500, 1700]) => [90, 200, 120],
            () if sides && is_in(x, y, [500, 1300, 800, 1700]) => [220, 150, 60],
            () if y < 1200 && x > 20 && y > 20 && ring(x, y) => BLACK,
            () => WHITE,
        };
        let places = (0..1800).flat_map(|y| (0..2400).map(move |x| (x, y)));
        let all: Vec<u8> = places.flat_map(|(x, y)| pixel(x, y)).collect();
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&all).unwrap();
        writer.finish().unwrap();
        Shot::open(&out).unwrap().read().map(|_| ()).unwrap_err()
    };
    let (plain, colored) = (crowded(false), crowded(true));
    assert_eq!(
        (plain, colored),
        (Refusal::CrowdedPicture, Refusal::ColoredPicture)
    );
    let (plain, colored) = (plain.to_string(), colored.to_string());
    assert!(
        plain.contains("Cut the picture to one part, or open the PDF"),
        "{plain}"
    );
    assert!(colored.contains("without the colors"), "{colored}");
    assert!(
        !colored.contains("too many") && !colored.contains("more lines"),
        "{colored}"
    );
}
