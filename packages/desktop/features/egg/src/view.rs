//! The egg's elements on the new-session page (`apps/desktop/src/shell/view/draft.rs`): the wordmark with the lodger's
//! grip, the slots the egg draws in, the panel's pointer surface, the game's surface and HUD, and
//! what the egg does to the composer. At rest it's the plain wordmark and two invisible hit areas
//! in the "e"; the rest exists only while the egg is out.

use rune::{Anim, Curve, Cursor, El, Easing, PointerEvent, Transition, Tx, el, row, text};
use opencode_ui::palette::Pal;
use opencode_ui::virtual_key::with_u64_key;

use super::lodger::{HOLE, Stage};
use super::wordmark::{self, Grip, State};
use super::{EggHost, Geo, gpu};

/// The drop hint: the composer gives a little under the carried lodger (`wordmark.css:31-37`).
pub const SINK: Easing = Easing::cubic(0.34, 1.56, 0.64, 1.0);

struct WordmarkParts {
    boxed: El,
    geo: Geo,
    stage: Stage,
    near: Option<(El, [f64; 2])>,
    grip: Option<(El, [f64; 2])>,
    lifted: bool,
}

fn wordmark_parts(s: &dyn EggHost, p: &Pal, width: f32, top: Option<f32>, dark: bool) -> WordmarkParts {
    let geo = rest_geo(width, top, dark);
    s.egg().rest.set(geo);
    let stage = geo.stage();
    let [bx, by, bw, bh] = geo.logo;
    let k = stage.k as f32;
    let at = [(stage.x - bx) as f32, (stage.y - by) as f32];
    let _ = p;
    // 404: el logo de la marca, sin el huevo de pascua de OpenCode (ni su alojado, ni el tablero de pines).
    let boxed = el()
        .key("wordmark-box")
        .w(bw as f32)
        .h(bh as f32)
        .instant_changes()
        .child(hero404_at(k, at, bw as f32, bh as f32).key("wordmark"));
    WordmarkParts { boxed, geo, stage, near: None, grip: None, lifted: false }
}

/// 404: el logo de la marca, dibujado entero por un shader. Las letras (4 rojo, 0 blanco perla, 4 rojo) se arman
/// con piezas de tetris que caen y encajan una a una; despues algunas celdas se deshacen, caen y vuelven a encajar.
pub fn hero404_at(k: f32, at: [f32; 2], box_w: f32, box_h: f32) -> El {
    let _ = at;
    let c = (box_w * 0.82 / 14.0).min(k * 3.6 * 6.0);
    let width = 14.0 * c;
    let (up, down) = (9.0 * c, 7.0 * c);
    let (ew, eh) = (box_w, box_h + up + down);
    let lx = (ew - width) / 2.0;
    let ly = up - 1.5 * c;
    let shader = rune::ElementShader::new(&rune::ShaderSpec::new(LOGO_404_WGSL)).with_clock().uniform_vec4([lx / ew, ly / eh, width / ew, 5.0 * c / eh]);
    el().size(ew, eh).absolute(0.0, -up).fill(rune::Color::WHITE.alpha(0.004)).shader(shader)
}

const LOGO_404_WGSL: &str = r#"
fn hash11(x: f32) -> f32 { return fract(sin(x * 127.1 + 311.7) * 43758.5453); }

// cx, cy, pieza (cada pieza es un tetromino o un domino que cae entero).
var<private> CELLS: array<vec3<i32>, 34> = array<vec3<i32>, 34>(
    vec3<i32>(0, 0, 0), vec3<i32>(0, 1, 0), vec3<i32>(0, 2, 0), vec3<i32>(1, 2, 0),
    vec3<i32>(3, 0, 1), vec3<i32>(3, 1, 1), vec3<i32>(3, 2, 1), vec3<i32>(2, 2, 1),
    vec3<i32>(3, 3, 2), vec3<i32>(3, 4, 2),
    vec3<i32>(5, 0, 3), vec3<i32>(6, 0, 3), vec3<i32>(7, 0, 3), vec3<i32>(8, 0, 3),
    vec3<i32>(5, 1, 4), vec3<i32>(5, 2, 4), vec3<i32>(5, 3, 4), vec3<i32>(5, 4, 4),
    vec3<i32>(8, 1, 5), vec3<i32>(8, 2, 5), vec3<i32>(8, 3, 5), vec3<i32>(8, 4, 5),
    vec3<i32>(6, 4, 6), vec3<i32>(7, 4, 6),
    vec3<i32>(10, 0, 7), vec3<i32>(10, 1, 7), vec3<i32>(10, 2, 7), vec3<i32>(11, 2, 7),
    vec3<i32>(13, 0, 8), vec3<i32>(13, 1, 8), vec3<i32>(13, 2, 8), vec3<i32>(12, 2, 8),
    vec3<i32>(13, 3, 9), vec3<i32>(13, 4, 9)
);

// Instante (s) en que cae cada pieza: se apilan de abajo arriba, como en una partida.
var<private> PSTART: array<f32, 10> = array<f32, 10>(0.9, 1.35, 0.15, 2.7, 2.25, 3.15, 1.8, 4.05, 4.5, 3.6);

// x = desplazamiento vertical (celdas), y = opacidad, z = destello de encaje, w = deriva horizontal.
fn cell_state(cx: i32, cy: i32, pid: i32, t: f32) -> vec4<f32> {
    let id = f32(cx * 13 + cy * 7);
    let ts = PSTART[pid];
    if t < ts { return vec4<f32>(0.0, 0.0, 0.0, 0.0); }
    let u = clamp((t - ts) / 0.85, 0.0, 1.0);
    var off = -11.0 * (1.0 - u * u);
    var fl = 0.0;
    var dx = 0.0;
    let landed = t - ts - 0.85;
    if landed > 0.0 { fl = max(0.0, 1.0 - landed / 0.4); }
    var al = 1.0;
    if t > 6.0 {
        let pt = t - 6.0;
        let ev = floor(pt / 9.0);
        let f = pt - 9.0 * ev;
        if hash11(id + ev * 13.0) < 0.17 {
            let d = hash11(id * 1.7 + ev) * 0.9;
            let m = clamp((f - 2.4 - d) / 1.5, 0.0, 1.0);
            let back = 5.6 + d;
            if f < back {
                off = m * m * 5.0;
                al = 1.0 - m;
                dx = (hash11(id + 5.0 + ev) - 0.35) * m * 1.6;
                fl = 0.0;
            } else {
                let rd = clamp((f - back) / 0.85, 0.0, 1.0);
                off = -8.0 * (1.0 - rd * rd);
                let lnd = f - back - 0.85;
                fl = select(0.0, max(0.0, 1.0 - lnd / 0.4), lnd > 0.0);
            }
        }
    }
    return vec4<f32>(off, al, fl, dx);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let t = u_rune.time;
    let rect = vec4<f32>(rune_param(0u), rune_param(1u), rune_param(2u), rune_param(3u));
    let cw = rect.z / 14.0;
    let ch = rect.w / 5.0;
    var p = in.uv;

    // Glitch breve cada ~7 s (solo con el logo ya armado).
    let gc = (t - 6.0) / 7.0;
    let burst = select(0.0, 1.0, t > 6.0 && fract(gc) < 0.012);
    let band = floor((p.y - rect.y) / ch * 2.0);
    if hash11(band * 3.1 + floor(gc)) > 0.5 { p.x = p.x + (hash11(band + floor(t * 40.0)) - 0.5) * cw * 0.8 * burst; }

    let q = (p - rect.xy) / vec2<f32>(cw, ch);
    let red = vec3<f32>(1.0, 0.165, 0.25);
    let pearl = vec3<f32>(0.87, 0.93, 1.0);
    let sweep_pos = fract(t / 6.0) * 2.8 - 0.9;
    let sw = ((p.x - rect.x) / rect.z + (p.y - rect.y) / rect.w * 0.3) - sweep_pos;
    let sweep = exp(-sw * sw * 120.0) * select(0.0, 1.0, t > 5.0);

    var rgb = vec3<f32>(0.0);
    var a = 0.0;
    var glow = vec3<f32>(0.0);
    for (var i = 0; i < 34; i = i + 1) {
        let cell = CELLS[i];
        let st = cell_state(cell.x, cell.y, cell.z, t);
        if st.y <= 0.0 { continue; }
        let is_zero = cell.x >= 5 && cell.x < 9;
        var col = red;
        if is_zero { col = pearl; }
        // Celda que se deshace: se rompe en cuatro trozos que caen y se desvanecen cada uno a su ritmo.
        let melt = 1.0 - st.y;
        if melt > 0.001 {
            for (var qi = 0; qi < 4; qi = qi + 1) {
                let hq = hash11(f32(cell.x * 13 + cell.y * 7) * 3.0 + f32(qi) * 7.7);
                let mq = clamp((melt * 1.6 - hq * 0.6), 0.0, 1.0);
                let base = vec2<f32>(f32(cell.x) + 0.25 + 0.5 * f32(qi & 1), f32(cell.y) + 0.25 + 0.5 * f32(qi >> 1));
                let c2 = base + vec2<f32>((hq - 0.4) * mq * 1.8, mq * mq * 5.0 * (0.6 + hq));
                let half = 0.25 * (1.0 - 0.45 * mq);
                let al = 1.0 - mq;
                let dq = abs(q - c2) - vec2<f32>(half, half);
                let dqo = max(dq, vec2<f32>(0.0));
                glow = glow + col * al * exp(-dot(dqo, dqo) * 2.0) * 0.012;
                if max(dq.x, dq.y) < -0.015 {
                    rgb = col * (0.95 + 0.2 * (1.0 - clamp(q.y - c2.y + half, 0.0, 1.0))) * al;
                    a = al;
                }
            }
            continue;
        }
        let ctr = vec2<f32>(f32(cell.x) + 0.5 + st.w, f32(cell.y) + 0.5 + st.x);
        let dv = abs(q - ctr) - vec2<f32>(0.5, 0.5);
        let dout = max(dv, vec2<f32>(0.0));
        glow = glow + col * st.y * exp(-dot(dout, dout) * 0.85) * 0.06;
        if max(dv.x, dv.y) < -0.05 {
            let lf = (q - ctr) + vec2<f32>(0.5, 0.5);
            var c = col * (0.9 + 0.2 * (1.0 - lf.y)) * (0.93 + 0.07 * sin(t * 1.5 + f32(i)));
            c = c + vec3<f32>(1.0, 0.95, 0.9) * st.z * 0.75 + vec3<f32>(1.0, 0.6, 0.5) * sweep * 0.7;
            rgb = c * st.y;
            a = st.y;
        }
    }
    let glow_a = min(1.0, (glow.r + glow.g + glow.b) * 0.55);
    rgb = rgb + glow * 0.9 * (1.0 - a);
    a = max(a, glow_a);

    // Aura roja que respira detras del logo, desvanecida hacia los bordes del elemento.
    let cc = vec2<f32>(rect.x + rect.z * 0.5, rect.y + rect.w * 0.5);
    let e = pow((p.x - cc.x) / (rect.z * 0.8), 2.0) + pow((p.y - cc.y) / (rect.w * 1.5), 2.0);
    let edge = smoothstep(0.0, 0.1, p.x) * smoothstep(0.0, 0.1, 1.0 - p.x) * smoothstep(0.0, 0.1, p.y) * smoothstep(0.0, 0.1, 1.0 - p.y);
    let aura = exp(-e * 2.4) * edge * (0.55 + 0.45 * sin(t * 1.15)) * 0.2;
    rgb = rgb + red * aura * (1.0 - a);
    a = max(a, aura);

    // Pixeles sueltos que caen bajo las letras.
    let sx = cw * 0.3;
    let sy = ch * 0.3;
    let gx = floor(p.x / sx);
    let gy = floor(p.y / sy);
    let bottom = floor((rect.y + rect.w) / sy);
    if p.x > rect.x && p.x < rect.x + rect.z && t > 3.0 {
        for (var k = 0; k < 3; k = k + 1) {
            let id = gx * 3.0 + f32(k) * 101.0;
            if hash11(id + 5.0) < 0.6 { continue; }
            let life = fract(t * (0.10 + 0.22 * hash11(id)) + hash11(id + 17.0));
            let ypos = bottom + 1.0 + floor(life * 6.0 * (0.4 + hash11(id + 3.0)));
            if gy != ypos { continue; }
            let pa = pow(1.0 - life, 1.4);
            let hc = hash11(id + 9.0);
            var pc = red;
            if hc > 0.62 { pc = pearl; } else if hc > 0.5 { pc = vec3<f32>(0.5, 0.5, 0.56); }
            rgb = rgb + pc * pa * 0.9;
            a = max(a, pa);
        }
    }

    rgb.r = rgb.r * (1.0 + 0.25 * burst);
    rgb.b = rgb.b * (1.0 - 0.25 * burst);
    a = clamp(a, 0.0, 1.0);
    return vec4<f32>(min(rgb, vec3<f32>(a * 1.6)), a);
}
"#;
fn wordmark_row(boxed: El, lifted: bool) -> El {
    row().key("wordmark-row").w_full().justify_center().paint_order(if lifted { 1 } else { 0 }).child(boxed)
}

/// The new-session wordmark (`view.tsx:105-113`): its box spans 80% of up to 720 pt at the logo's
/// 234:42; the logo inside is 78x14 whole-point pitches, `max(3, round(box / 78))`, its origin
/// rounded in the panel (`fitStage`). `width` and `height` are the panel's, from the last layout;
/// `top` is the box's top in the panel.
pub fn wordmark<H: EggHost + 'static>(s: &H, p: &Pal, width: f32, top: Option<f32>, dark: bool) -> El {
    let WordmarkParts { mut boxed, geo, stage, near, grip, lifted } = wordmark_parts(s, p, width, top, dark);
    if let Some((near, zone)) = near {
        boxed = boxed.child(
            near.on_pointer_move_local(move |s: &mut H, e: PointerEvent, tx: &mut Tx| {
                super::pointer_move_at(s, geo, stage.x + zone[0] * stage.k + f64::from(e.x), stage.y + zone[1] * stage.k + f64::from(e.y), tx);
            })
            .on_hover_change(|s: &mut H, inside, tx| if !inside { super::pointer_leave(s, tx) }),
        );
    }
    if let Some((grip, [gx, gy])) = grip {
        let at = move |x: f32, y: f32| (stage.x + gx * stage.k + f64::from(x), stage.y + gy * stage.k + f64::from(y));
        boxed = boxed.child(
            grip.on_key(|s: &mut H, ev, tx| super::grip_key(s, ev, tx))
                // A pointer over the grip is over the "e"'s reach (or the panel) too: the eyes
                // keep looking at it.
                .on_pointer_move_local(move |s: &mut H, e: PointerEvent, tx: &mut Tx| {
                    let (x, y) = at(e.x, e.y);
                    super::pointer_move_at(s, geo, x, y, tx);
                })
                .on_drag(move |s: &mut H, d, tx| {
                    let (x, y) = at(d.x, d.y);
                    match d.phase {
                        rune::Phase::Down if tx.button() == rune::PointerButton::Primary => super::grab_at(s, geo, x, y, tx),
                        rune::Phase::Down => {}
                        rune::Phase::Move => super::pointer_move_at(s, geo, x, y, tx),
                        rune::Phase::Up => super::release(s, tx),
                    }
                }),
        );
    }
    wordmark_row(boxed, lifted)
}

/// The logo's blocks at `k` points a unit (234 x 42 units): letters in `stem`, the counters'
/// lower halves in `weak`.
pub fn logo_at(k: f32, stem: rune::Color, weak: rune::Color) -> El {
    // x, y, w, h in the logo's 234x42 units; `true` for a counter's lower half.
    const RECTS: [(f32, f32, f32, f32, bool); 40] = [
        (0., 6., 24., 6., false), (0., 12., 6., 24., false), (18., 12., 6., 24., false), (6., 30., 12., 6., false), (6., 18., 12., 12., true),
        (30., 6., 24., 6., false), (30., 12., 6., 30., false), (48., 12., 6., 24., false), (36., 30., 12., 6., false), (36., 18., 12., 12., true),
        (60., 6., 24., 6., false), (60., 12., 6., 24., false), (78., 12., 6., 12., false), (66., 18., 12., 6., false), (66., 30., 18., 6., false), (66., 24., 18., 6., true),
        (90., 6., 18., 6., false), (90., 12., 6., 24., false), (108., 12., 6., 24., false), (96., 18., 12., 18., true),
        (120., 6., 24., 6., false), (120., 12., 6., 18., false), (120., 30., 24., 6., false), (126., 18., 18., 12., true),
        (150., 6., 24., 6., false), (150., 12., 6., 24., false), (168., 12., 6., 24., false), (156., 30., 12., 6., false), (156., 18., 12., 12., true),
        (180., 6., 18., 6., false), (198., 0., 6., 36., false), (180., 12., 6., 24., false), (186., 30., 12., 6., false), (186., 18., 12., 12., true),
        (210., 6., 24., 6., false), (210., 12., 6., 24., false), (228., 12., 6., 12., false), (216., 18., 12., 6., false), (216., 30., 18., 6., false), (216., 24., 18., 6., true),
    ];
    // A picture, as Desktop's SVG and canvas are: right to left doesn't mirror it.
    let mut logo = el().size(78.0 * 3.0 * k, 14.0 * 3.0 * k).dir(rune::Direction::Ltr);
    for (x, y, w, h, counter) in RECTS {
        logo = logo.child(el().absolute(x * k, y * k).size(w * k, h * k).fill(if counter { weak } else { stem }));
    }
    logo
}

/// The panel's geometry from arithmetic on its size, as the draft page lays it out: what the egg
/// starts from before a layout of its own has been read.
fn rest_geo(width: f32, top: Option<f32>, dark: bool) -> Geo {
    let width = f64::from(if width > 0.0 { width } else { 1280.0 });
    let span = 0.8 * (width - 48.0).min(720.0);
    let content = (width - 48.0).min(880.0);
    let x = 24.0 + (width - 48.0 - content) / 2.0 + (content - span) / 2.0;
    let y = f64::from(top.unwrap_or(0.0));
    Geo { panel: [0.0, 0.0, width, 0.0], logo: [x, y, span, span * 42.0 / 234.0], composer: None, wrap: None, radius: f64::from(opencode_ui::style::COMPOSER_RADIUS), dark }
}

/// The geometry the last layout put on screen, read while the egg is out (each read re-runs
/// the view when it moves).
fn read_geo(rest: Geo) -> Geo {
    let Some(panel) = rune::memo::layout("draft") else { return rest };
    let rel = |r: [f32; 4]| [f64::from(r[0] - panel[0]), f64::from(r[1] - panel[1]), f64::from(r[2]), f64::from(r[3])];
    let logo = rune::memo::layout("wordmark-box").map_or(rest.logo, rel);
    let composer = rune::memo::layout("composer").map(rel);
    let wrap = rune::memo::layout("draft-composer").map(rel);
    Geo { panel: [f64::from(panel[0]), f64::from(panel[1]), f64::from(panel[2]), f64::from(panel[3])], logo, composer, wrap, ..rest }
}

fn under_parts(s: &dyn EggHost) -> Option<(Option<El>, El)> {
    let live = s.egg().live.as_deref()?;
    let slot = (live.board.is_some() || live.game.is_some()).then(|| el().key("egg-back").transition(Transition::none()).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).effect(gpu::BACK).a11y_hidden());
    let surface = el()
        .key("egg-panel")
        .transition(Transition::none())
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .a11y_hidden()
        // A tap knocks at once, and a finger held on the board is never a long press.
        .touch_drags_at_once();
    Some((slot, surface))
}

/// The slot under everything on the panel (the pins behind the composer, the paddle), and the
/// panel's pointer surface: the board leans toward the pointer everywhere on the panel, and a
/// press anywhere off its controls knocks pins out.
pub fn under<H: EggHost + 'static>(s: &H) -> [Option<El>; 2] {
    let Some((slot, surface)) = under_parts(s) else { return [None, None] };
    let surface = surface
        .on_pointer_move_local(|s: &mut H, e: PointerEvent, tx: &mut Tx| super::pointer_move(s, f64::from(e.x), f64::from(e.y), tx))
        .on_hover_change(|s: &mut H, inside, tx| if !inside { super::pointer_leave(s, tx) } else { super::pointer_entered(s, tx) })
        .on_drag(|s: &mut H, d, tx| match d.phase {
            rune::Phase::Down if tx.button() == rune::PointerButton::Primary => super::panel_press(s, f64::from(d.x), f64::from(d.y), tx),
            rune::Phase::Up => super::panel_release(s),
            _ => {}
        });
    [slot, Some(surface)]
}

/// The pins popped toward the viewer, between the composer's tray and the composer (`FRONT`).
pub fn front(s: &dyn EggHost) -> Option<El> {
    let live = s.egg().live.as_deref()?;
    live.board.as_ref()?;
    Some(el().key("egg-front").transition(Transition::none()).absolute(0.0, 0.0).size(1.0, 1.0).effect(gpu::FRONT).a11y_hidden())
}

/// The composer while the egg is out: it sinks a little under the carried lodger, and fades out
/// for the game (160 ms ease-out), when it takes no input.
pub fn composer_wrap(s: &dyn EggHost, wrap: El) -> El {
    let Some(live) = s.egg().live.as_deref() else { return wrap };
    let over = wordmark::drop_over(live.state);
    let sink = Anim::new(Curve::tween(0.26, SINK));
    let wrap = wrap.offset(0.0, if over { 3.0 } else { 0.0 }).scale(if over { 0.985 } else { 1.0 }).offset_motion(sink).scale_motion(sink);
    if live.page.composer_hidden { wrap.inert() } else { wrap }
}

/// One of the composer wrap's parts (the composer, its tray) fading for the game.
pub fn composer_part(s: &dyn EggHost, part: El) -> El {
    let Some(live) = s.egg().live.as_deref() else { return part };
    part.opacity(if live.page.composer_hidden { 0.0 } else { 1.0 }).opacity_motion(Anim::new(Curve::tween(0.16, Easing::EASE_OUT)))
}

fn over_parts(s: &dyn EggHost, p: &Pal) -> Option<(El, El)> {
    let live = s.egg().live.as_deref()?;
    let g = live.game.as_deref()?;
    // Tailwind's `transition-*` with `duration-300`: its default curve.
    let css = || Anim::new(Curve::tween(0.3, Easing::cubic(0.4, 0.0, 0.2, 1.0)));
    let pills = (0..super::brick::machine::LIVES - 1).map(|i| {
        let left = i < g.spares;
        with_u64_key("egg-spare-", u64::from(i), |k| el().key(k)).size(20.0, 6.0).radius(3.0).fill(p.icon_faint)
            .opacity(if left { 1.0 } else { 0.0 }).offset(0.0, if left { 0.0 } else { 4.0 })
            .opacity_motion(css()).offset_motion(css())
    });
    let hud = el()
        .key("egg-hud")
        .transition(Transition::none())
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .a11y_hidden()
        .opacity(if g.hud { 1.0 } else { 0.0 })
        .opacity_motion(css())
        .child(el().key("egg-wall-l").pin(Some((g.l - 1.0) as f32), Some(0.0), None, Some(0.0)).w(1.0).fill(p.border))
        .child(el().key("egg-wall-r").pin(Some(g.r as f32), Some(0.0), None, Some(0.0)).w(1.0).fill(p.border))
        .child(text(g.score_text()).key("egg-score").font(SCORE).color(p.faint).pin(None, Some(12.0), Some(16.0), None))
        .child(row().key("egg-spares").gap(6.0).pin(Some(16.0), None, None, Some(16.0)).children(pills));
    let surface = el()
        .key("egg-game")
        .transition(Transition::none())
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        // What a reader says as the game takes focus: the keys it plays with.
        .role("group")
        .label(opencode_i18n::t!("rune.egg.help"))
        .cursor(if live.page.cursor_hidden { Cursor::Hidden } else { Cursor::Default })
        // It holds the keyboard while the game plays, as Desktop's window-wide key listener does.
        .focusable(true)
        // A finger steers the paddle from where it lands, and holding it still keeps steering.
        .touch_drags_at_once();
    Some((hud, surface))
}

/// Brick Breaker's surface over the panel (it takes every press, as Desktop's capture-phase
/// listener does) and its HUD (`brick-breaker.tsx:56-86`).
pub fn over<H: EggHost + 'static>(s: &H, p: &Pal) -> Vec<El> {
    let Some((hud, surface)) = over_parts(s, p) else { return Vec::new() };
    let surface = surface
        .on_key(|s: &mut H, ev, tx| super::game_key(s, ev, true, tx))
        .on_key_up(|s: &mut H, ev, tx| super::game_key(s, ev, false, tx))
        .on_physical_input(|s: &mut H, ev, _| {
            if matches!(ev, rune::PhysicalInput::FocusLost) {
                super::blur(s);
            }
            false
        })
        .on_pointer_move_local(|s: &mut H, e: PointerEvent, tx: &mut Tx| super::pointer_move(s, f64::from(e.x), f64::from(e.y), tx))
        .on_drag(|s: &mut H, d, tx| match d.phase {
            rune::Phase::Down if tx.button() == rune::PointerButton::Primary => super::panel_press(s, f64::from(d.x), f64::from(d.y), tx),
            rune::Phase::Move => super::pointer_move(s, f64::from(d.x), f64::from(d.y), tx),
            _ => {}
        });
    vec![hud, surface]
}

/// The score (`font-mono text-[11px] leading-[16px] tabular-nums`).
const SCORE: rune::TextStyle = rune::TextStyle::new(11.0, 400.0).mono().lh(16.0).features("\"tnum\"");

/// The flat wordmark's ink (`wordmark.tsx:240-242`, `wordmark.css:44-46`): Desktop's v1
/// `--icon-base` for the letters and `--icon-weak-base` for the counters' lower halves (in
/// light, the letters' at 30%); a chosen theme's nearest tokens.
pub fn letter_colors(p: &Pal) -> (rune::Color, rune::Color) {
    let hex = |h: &str| rune::color::hex(h).unwrap_or(rune::Color::BLACK);
    match (p.theme, p.dark) {
        (0, true) => (hex("#7e7e7e"), hex("#343434")),
        (0, false) => (hex("#8f8f8f"), hex("#8f8f8f").alpha(0.3)),
        (_, _) => (p.standard.icon, p.standard.icon.alpha(0.3)),
    }
}
