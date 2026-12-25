use macroquad::prelude::*;
use std::f32::consts::PI;

use crate::{EnemyKind, GameState, ARENA_H, ARENA_W, BULLET_RADIUS, PLAYER_RADIUS};

pub fn hsv_to_color(h: f32, s: f32, v: f32) -> Color {
    let h = h.rem_euclid(1.0);
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i as i32 % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    Color::new(r, g, b, 1.0)
}

pub fn hsv_to_color_alpha(h: f32, s: f32, v: f32, a: f32) -> Color {
    let mut c = hsv_to_color(h, s, v);
    c.a = a;
    c
}

pub fn build_camera(state: &GameState, shake: Vec2) -> Camera2D {
    let view_h = 720.0;
    let aspect = screen_width() / screen_height().max(1.0);
    let view_w = view_h * aspect;
    Camera2D {
        target: state.cam_pos + shake,
        zoom: Vec2::new(2.0 / view_w, -2.0 / view_h),
        ..Default::default()
    }
}

pub fn draw_glow_circle(pos: Vec2, radius: f32, color: Color, glow: f32) {
    for i in 0..3 {
        let r = radius + glow * (3 - i) as f32;
        let a = 0.14 * (i + 1) as f32;
        draw_circle(pos.x, pos.y, r, Color::new(color.r, color.g, color.b, a));
    }
    draw_circle(pos.x, pos.y, radius, color);
}

pub fn draw_glow_line(a: Vec2, b: Vec2, thickness: f32, color: Color) {
    for i in 0..2 {
        let t = thickness + (2 - i) as f32 * 2.5;
        let alpha = 0.16 * (i + 1) as f32;
        draw_line(a.x, a.y, b.x, b.y, t, Color::new(color.r, color.g, color.b, alpha));
    }
    draw_line(a.x, a.y, b.x, b.y, thickness, color);
}

pub fn draw_glow_polygon(points: &[Vec2], color: Color, thickness: f32) {
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        draw_glow_line(a, b, thickness, color);
    }
}

fn draw_hex_grid() {
    let r = 64.0f32;
    let dx = r * 1.5;
    let dy = r * 3.0f32.sqrt();
    let grid_color = Color::new(0.18, 0.22, 0.08, 0.35);

    let cols = (ARENA_W / dx) as i32 + 2;
    let rows = (ARENA_H / dy) as i32 + 2;

    for col in 0..cols {
        for row in 0..rows {
            let cx = col as f32 * dx;
            let cy = row as f32 * dy + if col % 2 == 1 { dy * 0.5 } else { 0.0 };
            for i in 0..6 {
                let a1 = i as f32 * PI / 3.0;
                let a2 = (i + 1) as f32 * PI / 3.0;
                draw_line(
                    cx + a1.cos() * r,
                    cy + a1.sin() * r,
                    cx + a2.cos() * r,
                    cy + a2.sin() * r,
                    1.2,
                    grid_color,
                );
            }
        }
    }
}

pub fn triangle_points(center: Vec2, radius: f32, angle: f32) -> [Vec2; 3] {
    let mut pts = [Vec2::ZERO; 3];
    for i in 0..3 {
        let a = angle + i as f32 * 2.0 * PI / 3.0;
        pts[i] = center + Vec2::new(a.cos(), a.sin()) * radius;
    }
    pts
}

pub fn pyramid_points(center: Vec2, radius: f32, angle: f32) -> [Vec2; 4] {
    let mut pts = [Vec2::ZERO; 4];
    for i in 0..4 {
        let a = angle + i as f32 * PI / 2.0;
        pts[i] = center + Vec2::new(a.cos(), a.sin()) * radius;
    }
    pts
}

pub fn draw_game(state: &GameState, time: f32) {
    clear_background(BLACK);

    let shake = if state.screen_shake > 0.0 {
        Vec2::new(
            rand::gen_range(-state.screen_shake, state.screen_shake),
            rand::gen_range(-state.screen_shake, state.screen_shake),
        )
    } else {
        Vec2::ZERO
    };

    let cam = build_camera(state, shake);
    set_camera(&cam);

    draw_hex_grid();

    let border = [
        Vec2::new(0.0, 0.0),
        Vec2::new(ARENA_W, 0.0),
        Vec2::new(ARENA_W, ARENA_H),
        Vec2::new(0.0, ARENA_H),
    ];
    draw_glow_polygon(&border, Color::new(0.2, 1.0, 0.4, 0.9), 3.0);

    for obs in &state.obstacles {
        let r = obs.rect;
        let c = hsv_to_color(obs.hue, 0.85, 1.0);
        let base = [
            Vec2::new(r.x, r.y),
            Vec2::new(r.x + r.w, r.y),
            Vec2::new(r.x + r.w, r.y + r.h),
            Vec2::new(r.x, r.y + r.h),
        ];
        let top: Vec<Vec2> = base.iter().map(|&p| p + (p - state.cam_pos) * 0.08).collect();

        for i in 0..4 {
            draw_line(base[i].x, base[i].y, top[i].x, top[i].y, 1.5, Color::new(c.r, c.g, c.b, 0.5));
        }
        draw_glow_polygon(&base, Color::new(c.r, c.g, c.b, 0.45), 1.5);
        draw_glow_polygon(&top, c, 2.2);
    }

    for s in &state.shockwaves {
        let alpha = (s.life / s.max_life).powi(2);
        let c = hsv_to_color_alpha(s.hue, 0.9, 1.0, alpha * 0.85);
        draw_circle_lines(s.pos.x, s.pos.y, s.radius, 4.0, c);
    }

    for p in &state.particles {
        let alpha = (p.life / p.max_life).powi(2);
        let c = hsv_to_color_alpha(p.hue, 0.95, 1.0, alpha);
        draw_circle(p.pos.x, p.pos.y, p.size * alpha, c);
    }

    for e in &state.enemies {
        let c = hsv_to_color(e.hue, 0.95, 1.0);
        let pts: Vec<Vec2> = match e.kind {
            EnemyKind::Triangle => triangle_points(e.pos, e.radius, state.game_time * 2.0 + e.hue * 6.0).to_vec(),
            EnemyKind::Pyramid => pyramid_points(e.pos, e.radius, state.game_time * 1.5 + e.hue * 6.0).to_vec(),
        };
        draw_glow_polygon(&pts, c, 2.0);
        let inner: Vec<Vec2> = pts.iter().map(|&p| p + (e.pos - p) * 0.55).collect();
        draw_glow_polygon(&inner, hsv_to_color(e.hue, 0.3, 1.0), 1.0);
    }

    for b in &state.bullets {
        let c = if b.from_player {
            Color::new(1.0, 0.95, 0.4, 1.0)
        } else {
            hsv_to_color(b.hue, 0.95, 1.0)
        };
        draw_glow_circle(b.pos, BULLET_RADIUS, c, 3.0);
    }

    if state.invuln_timer <= 0.0 || (state.invuln_timer * 10.0) as i32 % 2 == 0 {
        let ship_pts = [
            state.player_pos + Vec2::new(state.player_angle.cos(), state.player_angle.sin()) * PLAYER_RADIUS * 1.4,
            state.player_pos + Vec2::new((state.player_angle + 2.4).cos(), (state.player_angle + 2.4).sin()) * PLAYER_RADIUS,
            state.player_pos + Vec2::new((state.player_angle - 2.4).cos(), (state.player_angle - 2.4).sin()) * PLAYER_RADIUS,
        ];
        draw_glow_polygon(&ship_pts, Color::new(0.3, 1.0, 0.9, 1.0), 2.5);

        if state.shield > 0 {
            let shield_alpha = 0.25 + 0.15 * (time * 4.0).sin();
            draw_circle_lines(
                state.player_pos.x,
                state.player_pos.y,
                PLAYER_RADIUS + 8.0 + state.shield as f32 * 3.0,
                2.0,
                Color::new(0.2, 0.8, 1.0, shield_alpha),
            );
        }
    }

    for t in &state.floating_texts {
        let alpha = (t.life / t.max_life).powf(1.5);
        let c = Color::new(t.color.r, t.color.g, t.color.b, alpha);
        let text_w = measure_text(&t.text, None, t.size as u16, 1.0).width;
        draw_text(&t.text, t.pos.x - text_w / 2.0, t.pos.y, t.size, c);
    }

    set_default_camera();

    let sw = screen_width();
    let hud_c = Color::new(0.85, 0.95, 1.0, 0.95);
    draw_text(&format!("Score: {}", state.score), 20.0, 38.0, 30.0, hud_c);

    let right_hud = format!("Shield: {}   Lives: {}", state.shield, state.lives);
    let rw = measure_text(&right_hud, None, 30, 1.0).width;
    draw_text(
        &right_hud,
        sw - rw - 20.0,
        38.0,
        30.0,
        if state.shield > 0 { hud_c } else { Color::new(1.0, 0.3, 0.3, 1.0) },
    );

    if state.combo > 1 {
        let combo_txt = format!("x{}", 1 + state.combo);
        draw_text(&combo_txt, 20.0, 72.0, 26.0, hsv_to_color((time * 0.4) % 1.0, 0.8, 1.0));
    }

    for (stick, col) in [
        (&state.move_stick, Color::new(0.2, 0.9, 1.0, 0.45)),
        (&state.aim_stick, Color::new(1.0, 0.3, 0.7, 0.45)),
    ] {
        if stick.id.is_some() {
            draw_circle_lines(stick.origin.x, stick.origin.y, 55.0, 2.5, col);
            let clamped = stick.origin + (stick.current - stick.origin).clamp_length_max(55.0);
            draw_circle(clamped.x, clamped.y, 22.0, col);
        }
    }
}
