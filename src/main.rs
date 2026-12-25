mod audio;
mod render;

use macroquad::prelude::*;
use macroquad::audio::{play_sound, PlaySoundParams, Sound};
use std::f32::consts::PI;

use render::*;

pub const PLAYER_SPEED: f32 = 420.0;
pub const PLAYER_ACCEL: f32 = 2800.0;
pub const PLAYER_FRICTION: f32 = 6.5;
pub const PLAYER_RADIUS: f32 = 14.0;
pub const PLAYER_FIRE_RATE: f32 = 0.045;
pub const BULLET_SPEED: f32 = 920.0;
pub const BULLET_RADIUS: f32 = 3.5;
pub const BULLET_DAMAGE: f32 = 1.0;

pub const ENEMY_BASE_SPEED: f32 = 160.0;
pub const ENEMY_SHOOT_INTERVAL: f32 = 0.55;
pub const ENEMY_BULLET_SPEED: f32 = 380.0;
pub const ENEMY_BULLET_RADIUS: f32 = 4.0;

pub const SWARM_MIN_COUNT: usize = 18;
pub const SWARM_MAX_COUNT: usize = 42;
pub const SWARM_SPAWN_INTERVAL: f32 = 2.8;

pub const MAX_LIVES: i32 = 1;
pub const SHIELD_START: i32 = 1;

pub const ARENA_W: f32 = 1600.0;
pub const ARENA_H: f32 = 900.0;

#[derive(Clone, Copy, PartialEq)]
pub enum EnemyKind {
    Triangle,
    Pyramid,
}

#[derive(Clone)]
pub struct Enemy {
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub kind: EnemyKind,
    pub hue: f32,
    pub shoot_timer: f32,
    pub radius: f32,
    pub swarm_id: Option<u32>,
}

#[derive(Clone)]
pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub from_player: bool,
    pub hue: f32,
}

#[derive(Clone)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub hue: f32,
    pub drag: f32,
}

#[derive(Clone)]
pub struct Shockwave {
    pub pos: Vec2,
    pub radius: f32,
    pub max_radius: f32,
    pub life: f32,
    pub max_life: f32,
    pub hue: f32,
}

pub struct Swarm {
    pub id: u32,
    pub center: Vec2,
    pub target: Vec2,
    pub radius: f32,
    pub hue_base: f32,
    pub age: f32,
}

pub struct FloatingText {
    pub text: String,
    pub pos: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub color: Color,
    pub size: f32,
}

pub struct LevelObstacle {
    pub rect: Rect,
    pub hue: f32,
}

pub struct TouchStick {
    pub id: Option<u64>,
    pub origin: Vec2,
    pub current: Vec2,
}

impl TouchStick {
    pub fn new() -> Self {
        Self { id: None, origin: Vec2::ZERO, current: Vec2::ZERO }
    }
    pub fn dir(&self) -> Vec2 {
        if self.id.is_some() {
            let d = self.current - self.origin;
            if d.length() > 10.0 {
                return d.normalize();
            }
        }
        Vec2::ZERO
    }
}

pub struct GameState {
    pub player_pos: Vec2,
    pub player_vel: Vec2,
    pub player_angle: f32,
    pub cam_pos: Vec2,
    pub move_stick: TouchStick,
    pub aim_stick: TouchStick,
    pub shield: i32,
    pub lives: i32,
    pub score: u64,
    pub combo: u32,
    pub combo_timer: f32,
    pub fire_timer: f32,
    pub invuln_timer: f32,
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>,
    pub particles: Vec<Particle>,
    pub shockwaves: Vec<Shockwave>,
    pub swarms: Vec<Swarm>,
    pub floating_texts: Vec<FloatingText>,
    pub obstacles: Vec<LevelObstacle>,
    pub swarm_spawn_timer: f32,
    pub wave_timer: f32,
    pub game_time: f32,
    pub next_swarm_id: u32,
    pub screen_shake: f32,
    pub sfx_shoot: Option<Sound>,
    pub sfx_explode: Option<Sound>,
    pub sfx_hit: Option<Sound>,
    pub music: Option<Sound>,
}

fn spawn_explosion_particles(particles: &mut Vec<Particle>, pos: Vec2, count: usize, hue: f32, speed: f32) {
    for _ in 0..count {
        let a = rand::gen_range(0.0, 2.0 * PI);
        let s = rand::gen_range(0.3, 1.0) * speed;
        particles.push(Particle {
            pos,
            vel: Vec2::new(a.cos() * s, a.sin() * s),
            life: rand::gen_range(0.3, 0.9),
            max_life: 0.9,
            size: rand::gen_range(1.5, 5.0),
            hue: (hue + rand::gen_range(-0.15, 0.15)).rem_euclid(1.0),
            drag: 2.5,
        });
    }
}

fn add_floating_text(texts: &mut Vec<FloatingText>, text: &str, pos: Vec2, color: Color, size: f32) {
    texts.push(FloatingText {
        text: text.to_string(),
        pos,
        life: 1.2,
        max_life: 1.2,
        color,
        size,
    });
}

fn clamp_to_arena(pos: &mut Vec2, radius: f32) {
    pos.x = pos.x.clamp(radius, ARENA_W - radius);
    pos.y = pos.y.clamp(radius, ARENA_H - radius);
}

fn create_obstacles() -> Vec<LevelObstacle> {
    vec![
        LevelObstacle { rect: Rect::new(ARENA_W * 0.22, ARENA_H * 0.22, 180.0, 24.0), hue: 0.55 },
        LevelObstacle { rect: Rect::new(ARENA_W * 0.66, ARENA_H * 0.22, 180.0, 24.0), hue: 0.55 },
        LevelObstacle { rect: Rect::new(ARENA_W * 0.22, ARENA_H * 0.72, 180.0, 24.0), hue: 0.55 },
        LevelObstacle { rect: Rect::new(ARENA_W * 0.66, ARENA_H * 0.72, 180.0, 24.0), hue: 0.55 },
        LevelObstacle { rect: Rect::new(ARENA_W * 0.48, ARENA_H * 0.38, 24.0, 200.0), hue: 0.80 },
    ]
}

fn spawn_regular_wave(enemies: &mut Vec<Enemy>, game_time: f32) {
    let count = ((12.0 + game_time * 2.5) as usize).min(35);
    for i in 0..count {
        let side = rand::gen_range(0, 4);
        let pos = match side {
            0 => Vec2::new(rand::gen_range(40.0, ARENA_W - 40.0), -30.0),
            1 => Vec2::new(rand::gen_range(40.0, ARENA_W - 40.0), ARENA_H + 30.0),
            2 => Vec2::new(-30.0, rand::gen_range(40.0, ARENA_H - 40.0)),
            _ => Vec2::new(ARENA_W + 30.0, rand::gen_range(40.0, ARENA_H - 40.0)),
        };
        let hue = (game_time * 0.15 + i as f32 * 0.07) % 1.0;
        enemies.push(Enemy {
            pos,
            vel: Vec2::ZERO,
            hp: 2.0 + game_time * 0.3,
            max_hp: 2.0 + game_time * 0.3,
            kind: if i % 3 == 0 { EnemyKind::Pyramid } else { EnemyKind::Triangle },
            hue,
            shoot_timer: rand::gen_range(0.2, ENEMY_SHOOT_INTERVAL),
            radius: if i % 3 == 0 { 16.0 } else { 12.0 },
            swarm_id: None,
        });
    }
}

fn spawn_rainbow_swarm(enemies: &mut Vec<Enemy>, swarms: &mut Vec<Swarm>, next_id: &mut u32, player_pos: Vec2, game_time: f32) {
    let count = rand::gen_range(SWARM_MIN_COUNT, SWARM_MAX_COUNT);
    let swarm_id = *next_id;
    *next_id += 1;

    let angle = rand::gen_range(0.0, 2.0 * PI);
    let dist = rand::gen_range(450.0, 650.0);
    let center = player_pos + Vec2::new(angle.cos(), angle.sin()) * dist;
    let center = Vec2::new(center.x.clamp(100.0, ARENA_W - 100.0), center.y.clamp(100.0, ARENA_H - 100.0));

    let hue_base = rand::gen_range(0.0, 1.0);
    let swarm_radius = 90.0 + count as f32 * 2.5;

    swarms.push(Swarm { id: swarm_id, center, target: player_pos, radius: swarm_radius, hue_base, age: 0.0 });

    for i in 0..count {
        let a = i as f32 / count as f32 * 2.0 * PI;
        let r = rand::gen_range(0.4, 1.0) * swarm_radius;
        let pos = center + Vec2::new(a.cos() * r, a.sin() * r);
        let hue = (hue_base + i as f32 / count as f32 * 0.8) % 1.0;
        let is_pyramid = i % 4 == 0;
        enemies.push(Enemy {
            pos,
            vel: Vec2::ZERO,
            hp: 1.0 + game_time * 0.15,
            max_hp: 1.0 + game_time * 0.15,
            kind: if is_pyramid { EnemyKind::Pyramid } else { EnemyKind::Triangle },
            hue,
            shoot_timer: rand::gen_range(0.1, 0.6),
            radius: if is_pyramid { 13.0 } else { 9.0 },
            swarm_id: Some(swarm_id),
        });
    }
}

#[macroquad::main("PewPew HELL — x10")]
async fn main() {
    let (sfx_shoot, sfx_explode, sfx_hit, music) = audio::init_audio().await;

    let start_pos = Vec2::new(ARENA_W / 2.0, ARENA_H / 2.0);
    let mut state = GameState {
        player_pos: start_pos,
        player_vel: Vec2::ZERO,
        player_angle: 0.0,
        cam_pos: start_pos,
        move_stick: TouchStick::new(),
        aim_stick: TouchStick::new(),
        shield: SHIELD_START,
        lives: MAX_LIVES,
        score: 0,
        combo: 0,
        combo_timer: 0.0,
        fire_timer: 0.0,
        invuln_timer: 2.0,
        enemies: Vec::new(),
        bullets: Vec::new(),
        particles: Vec::new(),
        shockwaves: Vec::new(),
        swarms: Vec::new(),
        floating_texts: Vec::new(),
        obstacles: create_obstacles(),
        swarm_spawn_timer: 1.5,
        wave_timer: 0.8,
        game_time: 0.0,
        next_swarm_id: 0,
        screen_shake: 0.0,
        sfx_shoot,
        sfx_explode,
        sfx_hit,
        music,
    };

    if let Some(ref m) = state.music {
        play_sound(m, PlaySoundParams { looped: true, volume: 0.55 });
    }

    loop {
        let dt = get_frame_time().min(0.05);
        let time = get_time() as f32;

        let active_touches = touches();
        let half_w = screen_width() * 0.5;

        if let Some(id) = state.move_stick.id {
            if !active_touches.iter().any(|t| t.id == id && t.phase != TouchPhase::Ended && t.phase != TouchPhase::Cancelled) {
                state.move_stick.id = None;
            }
        }
        if let Some(id) = state.aim_stick.id {
            if !active_touches.iter().any(|t| t.id == id && t.phase != TouchPhase::Ended && t.phase != TouchPhase::Cancelled) {
                state.aim_stick.id = None;
            }
        }

        for t in &active_touches {
            if t.phase == TouchPhase::Ended || t.phase == TouchPhase::Cancelled { continue; }
            if state.move_stick.id == Some(t.id) {
                state.move_stick.current = t.position;
            } else if state.aim_stick.id == Some(t.id) {
                state.aim_stick.current = t.position;
            } else if t.position.x < half_w && state.move_stick.id.is_none() {
                state.move_stick.id = Some(t.id);
                state.move_stick.origin = t.position;
                state.move_stick.current = t.position;
            } else if t.position.x >= half_w && state.aim_stick.id.is_none() {
                state.aim_stick.id = Some(t.id);
                state.aim_stick.origin = t.position;
                state.aim_stick.current = t.position;
            }
        }

        let mut input_dir = state.move_stick.dir();
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { input_dir.y -= 1.0; }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { input_dir.y += 1.0; }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { input_dir.x -= 1.0; }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { input_dir.x += 1.0; }
        if input_dir.length_squared() > 0.0 { input_dir = input_dir.normalize(); }

        let camera = render::build_camera(&state, Vec2::ZERO);
        let touch_aim = state.aim_stick.dir();
        let (aim_dir, wants_fire) = if touch_aim.length_squared() > 0.0 {
            (touch_aim, true)
        } else {
            let (mx, my) = mouse_position();
            let mouse_world = camera.screen_to_world(Vec2::new(mx, my));
            let dir = (mouse_world - state.player_pos).normalize_or_zero();
            let fire = is_mouse_button_down(MouseButton::Left) || is_key_down(KeyCode::Space);
            (dir, fire)
        };

        state.player_vel += input_dir * PLAYER_ACCEL * dt;
        state.player_vel *= 1.0 - PLAYER_FRICTION * dt;
        state.player_vel = state.player_vel.clamp_length_max(PLAYER_SPEED);
        state.player_pos += state.player_vel * dt;
        clamp_to_arena(&mut state.player_pos, PLAYER_RADIUS);

        for obs in &state.obstacles {
            let closest = Vec2::new(
                state.player_pos.x.clamp(obs.rect.x, obs.rect.x + obs.rect.w),
                state.player_pos.y.clamp(obs.rect.y, obs.rect.y + obs.rect.h),
            );
            let delta = state.player_pos - closest;
            if delta.length() < PLAYER_RADIUS {
                state.player_pos += delta.normalize_or_zero() * (PLAYER_RADIUS - delta.length());
            }
        }

        let target_cam = state.player_pos + state.player_vel * 0.15;
        state.cam_pos += (target_cam - state.cam_pos) * (8.0 * dt).min(1.0);

        if aim_dir.length_squared() > 0.0 { state.player_angle = aim_dir.y.atan2(aim_dir.x); }

        state.fire_timer -= dt;
        if wants_fire && state.fire_timer <= 0.0 {
            state.fire_timer = PLAYER_FIRE_RATE;
            let spread = rand::gen_range(-0.04, 0.04);
            let dir = Vec2::new((state.player_angle + spread).cos(), (state.player_angle + spread).sin());
            state.bullets.push(Bullet {
                pos: state.player_pos + dir * (PLAYER_RADIUS + 4.0),
                vel: dir * BULLET_SPEED,
                life: 1.2,
                from_player: true,
                hue: 0.15,
            });
            if let Some(ref s) = state.sfx_shoot {
                play_sound(s, PlaySoundParams { looped: false, volume: 0.25 });
            }
        }

        state.game_time += dt;
        state.wave_timer -= dt;
        if state.wave_timer <= 0.0 {
            state.wave_timer = 3.5 + rand::gen_range(0.0, 1.5);
            spawn_regular_wave(&mut state.enemies, state.game_time);
        }

        state.swarm_spawn_timer -= dt;
        if state.swarm_spawn_timer <= 0.0 {
            state.swarm_spawn_timer = SWARM_SPAWN_INTERVAL + rand::gen_range(-0.5, 0.8);
            spawn_rainbow_swarm(&mut state.enemies, &mut state.swarms, &mut state.next_swarm_id, state.player_pos, state.game_time);
            add_floating_text(&mut state.floating_texts, "RAINBOW SWARM!", state.player_pos + Vec2::new(0.0, -90.0), hsv_to_color(rand::gen_range(0.0, 1.0), 0.8, 1.0), 38.0);
        }

        for swarm in &mut state.swarms {
            swarm.age += dt;
            swarm.target = state.player_pos;
            swarm.center += (swarm.target - swarm.center).normalize_or_zero() * 45.0 * dt;
            swarm.radius = (swarm.radius - 8.0 * dt).max(45.0);
        }

        let mut new_enemy_bullets: Vec<Bullet> = Vec::new();
        for enemy in &mut state.enemies {
            let to_player = state.player_pos - enemy.pos;
            let dist = to_player.length();
            let dir = to_player.normalize_or_zero();

            if let Some(sid) = enemy.swarm_id {
                if let Some(swarm) = state.swarms.iter().find(|s| s.id == sid) {
                    let to_center = swarm.center - enemy.pos;
                    let orbit = Vec2::new(-to_center.y, to_center.x).normalize_or_zero();
                    let target_pos = swarm.center + (enemy.pos - swarm.center).normalize_or_zero() * swarm.radius * 0.6;
                    enemy.vel = (target_pos - enemy.pos) * 3.0 + orbit * 60.0;
                }
            } else {
                enemy.vel = dir * ENEMY_BASE_SPEED * (0.8 + state.game_time * 0.02);
            }

            enemy.pos += enemy.vel * dt;
            clamp_to_arena(&mut enemy.pos, enemy.radius);

            enemy.shoot_timer -= dt;
            if enemy.shoot_timer <= 0.0 && dist < 700.0 {
                enemy.shoot_timer = ENEMY_SHOOT_INTERVAL * rand::gen_range(0.6, 1.4);
                let base_angle = dir.y.atan2(dir.x);
                let bullet_count = if enemy.kind == EnemyKind::Pyramid { 5 } else { 3 };
                for i in 0..bullet_count {
                    let a = base_angle + (i as f32 - (bullet_count - 1) as f32 / 2.0) * 0.18;
                    new_enemy_bullets.push(Bullet {
                        pos: enemy.pos + Vec2::new(a.cos(), a.sin()) * enemy.radius,
                        vel: Vec2::new(a.cos(), a.sin()) * ENEMY_BULLET_SPEED,
                        life: 2.5,
                        from_player: false,
                        hue: enemy.hue,
                    });
                }
            }
        }
        state.bullets.extend(new_enemy_bullets);

        for b in &mut state.bullets { b.pos += b.vel * dt; b.life -= dt; }
        state.bullets.retain(|b| b.life > 0.0 && b.pos.x > -50.0 && b.pos.x < ARENA_W + 50.0 && b.pos.y > -50.0 && b.pos.y < ARENA_H + 50.0);

        let mut enemies_to_remove: Vec<usize> = Vec::new();
        let mut bullets_to_remove: Vec<usize> = Vec::new();

        for (bi, b) in state.bullets.iter().enumerate() {
            if !b.from_player { continue; }
            for (ei, e) in state.enemies.iter().enumerate() {
                if enemies_to_remove.contains(&ei) { continue; }
                if (b.pos - e.pos).length() < e.radius + BULLET_RADIUS {
                    bullets_to_remove.push(bi);
                    state.enemies[ei].hp -= BULLET_DAMAGE;
                    if state.enemies[ei].hp <= 0.0 { enemies_to_remove.push(ei); }
                    break;
                }
            }
        }

        bullets_to_remove.sort_unstable(); bullets_to_remove.dedup();
        for &i in bullets_to_remove.iter().rev() { state.bullets.remove(i); }

        enemies_to_remove.sort_unstable(); enemies_to_remove.dedup();
        let mut killed_swarm_ids: Vec<u32> = Vec::new();
        for &ei in enemies_to_remove.iter().rev() {
            let e = state.enemies.remove(ei);
            state.score += 10 * (1 + state.combo as u64);
            state.combo += 1;
            state.combo_timer = 2.0;

            spawn_explosion_particles(&mut state.particles, e.pos, 18, e.hue, 280.0);
            state.shockwaves.push(Shockwave { pos: e.pos, radius: 4.0, max_radius: 70.0, life: 0.35, max_life: 0.35, hue: e.hue });
            if let Some(sid) = e.swarm_id {
                if !killed_swarm_ids.contains(&sid) { killed_swarm_ids.push(sid); }
            }
            if let Some(ref s) = state.sfx_explode {
                play_sound(s, PlaySoundParams { looped: false, volume: 0.35 });
            }
        }

        for sid in killed_swarm_ids {
            if let Some(swarm) = state.swarms.iter().find(|s| s.id == sid) {
                if !state.enemies.iter().any(|e| e.swarm_id == Some(sid)) {
                    state.shockwaves.push(Shockwave { pos: swarm.center, radius: 10.0, max_radius: 320.0, life: 0.7, max_life: 0.7, hue: swarm.hue_base });
                    spawn_explosion_particles(&mut state.particles, swarm.center, 80, swarm.hue_base, 600.0);
                    state.score += 200;
                    state.screen_shake = 18.0;
                    add_floating_text(&mut state.floating_texts, "SWARM CLEARED!", swarm.center, hsv_to_color(swarm.hue_base, 1.0, 1.0), 36.0);
                }
            }
        }
        state.swarms.retain(|s| state.enemies.iter().any(|e| e.swarm_id == Some(s.id)));

        if state.invuln_timer <= 0.0 {
            for b in &state.bullets {
                if b.from_player { continue; }
                if (b.pos - state.player_pos).length() < PLAYER_RADIUS + ENEMY_BULLET_RADIUS {
                    state.shield -= 1;
                    state.invuln_timer = 1.5;
                    state.screen_shake = 12.0;
                    state.combo = 0;

                    spawn_explosion_particles(&mut state.particles, state.player_pos, 25, 0.0, 400.0);
                    if let Some(ref s) = state.sfx_hit { play_sound(s, PlaySoundParams { looped: false, volume: 0.6 }); }
                    if state.shield <= 0 {
                        state.lives -= 1;
                        if state.lives <= 0 {
                            state.lives = MAX_LIVES;
                            state.shield = SHIELD_START;
                            state.score = 0;
                            state.combo = 0;
                            state.invuln_timer = 3.0;
                            state.player_pos = Vec2::new(ARENA_W / 2.0, ARENA_H / 2.0);
                            state.player_vel = Vec2::ZERO;
                        }
                    }
                    break;
                }
            }
        }

        state.invuln_timer -= dt;
        state.combo_timer -= dt;
        if state.combo_timer <= 0.0 { state.combo = 0; }
        state.screen_shake *= 1.0 - 8.0 * dt;
        if state.screen_shake < 0.1 { state.screen_shake = 0.0; }

        for p in &mut state.particles { p.pos += p.vel * dt; p.vel *= 1.0 - p.drag * dt; p.life -= dt; }
        state.particles.retain(|p| p.life > 0.0);

        for s in &mut state.shockwaves { s.life -= dt; s.radius += (s.max_radius - s.radius) * 6.0 * dt; }
        state.shockwaves.retain(|s| s.life > 0.0);

        for t in &mut state.floating_texts { t.life -= dt; t.pos.y -= 30.0 * dt; }
        state.floating_texts.retain(|t| t.life > 0.0);

        render::draw_game(&state, time);
        next_frame().await;
    }
}
