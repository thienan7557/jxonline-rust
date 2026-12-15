//! Missile effects for active skills, driven by `Skills.txt` (`ChildSkillId` = missile id when
//! `MisslesForm` is 1, see `KMissleSkill::CreateMissle(.., m_nChildSkillId, ..)`) and `Missles.txt`.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use bevy::prelude::*;
use jx_data::TabFile;

use crate::files::Files;
use crate::hud_ui::GAME_FPS;
use crate::{world, AnimCache, Sync};

/// Skills whose missile art is wired up. Others keep their current (effect-less) behaviour.
pub const FX_SKILLS: [u16; 2] = [45, 47];

const PENDING_TTL: Duration = Duration::from_millis(2500);
const PENDING_CAP: usize = 8;
const FX_Z: f32 = 120.0;

#[derive(Clone, Debug, PartialEq)]
pub struct AnimDef {
    pub path: String,
    pub frames: usize,
    pub dirs: usize,
    pub interval: usize,
}

impl AnimDef {
    fn parse(path: &str, info: &str) -> Option<Self> {
        let path = path.trim();
        if path.is_empty() {
            return None;
        }
        let mut it = info.split(',').map(|v| v.trim().parse::<usize>());
        let frames = it.next()?.ok()?;
        let dirs = it.next()?.ok()?;
        let interval = it.next()?.ok()?;
        if frames == 0 || dirs == 0 || interval == 0 {
            return None;
        }
        Some(Self { path: path.to_string(), frames, dirs, interval })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MissileDef {
    pub id: u32,
    pub name: String,
    pub move_kind: i32,
    /// Map units per game tick (`Speed`).
    pub speed: f32,
    pub life_time: i32,
    pub height: i32,
    /// `ColFollowTarget` in `Missles.txt`: in the original, flight is straight along `MoveKind`
    /// and `ColFollowTarget` only pins the burst effect onto the struck NPC (`KMissle.cpp:1274`).
    pub follow_target: bool,
    /// `AnimFile2` (`MS_DoFly`).
    pub fly: AnimDef,
    /// `AnimFile4` (`MS_DoCollision`), the burst drawn where the missile lands.
    pub burst: Option<AnimDef>,
}

#[derive(Resource, Default)]
pub struct FxTable {
    skill_missile: HashMap<u16, u32>,
    missiles: HashMap<u32, MissileDef>,
}

impl FxTable {
    pub fn load(files: &Files) -> Self {
        let (Some(missles), Some(skills)) =
            (files.text("settings/Missles.txt"), files.text("settings/Skills.txt"))
        else {
            warn!("missing settings/Missles.txt or settings/Skills.txt; skill effects disabled");
            return Self::default();
        };
        let table = Self::from_texts(&missles, &skills);
        info!("loaded {} skill missile mappings", table.skill_missile.len());
        table
    }

    pub fn from_texts(missles: &str, skills: &str) -> Self {
        let mt = TabFile::parse(missles);
        let mut missiles = HashMap::new();
        for row in 2..=mt.data_rows() + 1 {
            let id = mt.get_int(row, "MissleId", -1);
            if id < 0 {
                continue;
            }
            let Some(fly) = AnimDef::parse(
                mt.get(row, "AnimFile2").unwrap_or(""),
                mt.get(row, "AnimFileInfo2").unwrap_or(""),
            ) else {
                continue;
            };
            let burst = AnimDef::parse(
                mt.get(row, "AnimFile4").unwrap_or(""),
                mt.get(row, "AnimFileInfo4").unwrap_or(""),
            );
            missiles.insert(
                id as u32,
                MissileDef {
                    id: id as u32,
                    name: mt.get(row, "MissleName").unwrap_or("").trim().to_string(),
                    move_kind: mt.get_int(row, "MoveKind", 0),
                    speed: mt.get_int(row, "Speed", 0) as f32,
                    life_time: mt.get_int(row, "LifeTime", 0),
                    height: mt.get_int(row, "MissleHeight", 0),
                    follow_target: mt.get_int(row, "ColFollowTarget", 0) != 0,
                    fly,
                    burst,
                },
            );
        }
        let st = TabFile::parse(skills);
        let mut skill_missile = HashMap::new();
        for row in 2..=st.data_rows() + 1 {
            let id = st.get_int(row, "SkillId", -1);
            if id < 0 || id > u16::MAX as i32 {
                continue;
            }
            if st.get_int(row, "MisslesForm", 0) != 1 || st.get_int(row, "ChildSkillNum", 0) < 1 {
                continue;
            }
            skill_missile.insert(id as u16, st.get_int(row, "ChildSkillId", 0) as u32);
        }
        Self { skill_missile, missiles }
    }

    /// Missile to draw for `skill`, only for wired skills whose art has a single direction.
    pub fn for_skill(&self, skill: u16) -> Option<&MissileDef> {
        if !FX_SKILLS.contains(&skill) {
            return None;
        }
        let def = self.missiles.get(self.skill_missile.get(&skill)?)?;
        (def.fly.dirs == 1 && def.speed > 0.0).then_some(def)
    }
}

#[derive(Clone, Debug)]
struct PendingCast {
    skill: u16,
    npc_id: u32,
    from: Vec2,
    to: Vec2,
    at: Instant,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Launch {
    pub skill: u16,
    pub npc_id: u32,
    pub from: Vec2,
    pub to: Vec2,
}

/// Casts sent to the server wait here until the server answers `hit`/`miss` for that NPC, so a
/// refused cast (`fail ...`) never draws a missile.
#[derive(Default)]
pub struct FxQueue {
    pending: Vec<PendingCast>,
    launch: Vec<Launch>,
}

impl FxQueue {
    pub fn note_cast(&mut self, skill: u16, npc_id: u32, from: Vec2, to: Vec2) {
        self.note_cast_at(Instant::now(), skill, npc_id, from, to);
    }

    pub fn on_reply(&mut self, npc_id: u32) {
        self.on_reply_at(Instant::now(), npc_id);
    }

    /// Server refused a command (`fail ...`): per connection replies follow the order commands
    /// were sent, so the refused cast is the oldest unanswered pending entry, whatever the reason.
    pub fn on_fail(&mut self) {
        self.on_fail_at(Instant::now());
    }

    fn on_fail_at(&mut self, now: Instant) {
        self.pending.retain(|c| now.duration_since(c.at) <= PENDING_TTL);
        if !self.pending.is_empty() {
            self.pending.remove(0);
        }
    }

    fn note_cast_at(&mut self, now: Instant, skill: u16, npc_id: u32, from: Vec2, to: Vec2) {
        if !FX_SKILLS.contains(&skill) {
            return;
        }
        self.pending.retain(|c| now.duration_since(c.at) <= PENDING_TTL);
        if self.pending.len() >= PENDING_CAP {
            self.pending.remove(0);
        }
        self.pending.push(PendingCast { skill, npc_id, from, to, at: now });
    }

    fn on_reply_at(&mut self, now: Instant, npc_id: u32) {
        self.pending.retain(|c| now.duration_since(c.at) <= PENDING_TTL);
        if let Some(i) = self.pending.iter().position(|c| c.npc_id == npc_id) {
            let c = self.pending.remove(i);
            self.launch.push(Launch { skill: c.skill, npc_id: c.npc_id, from: c.from, to: c.to });
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Fly,
    Burst,
    Done,
}

#[derive(Component, Clone, Debug)]
pub struct Missile {
    skill: u16,
    npc_id: u32,
    pos: Vec2,
    to: Vec2,
    travelled: f32,
    phase: Phase,
    t: f32,
}

impl Missile {
    fn new(l: &Launch) -> Self {
        Self { skill: l.skill, npc_id: l.npc_id, pos: l.from, to: l.to, travelled: 0.0, phase: Phase::Fly, t: 0.0 }
    }

    /// Minimal deviation from the original: `KMissle.cpp` flies the missile straight along its
    /// `MoveKind` and `ColFollowTarget` only pins the burst onto the struck NPC
    /// (`KMissle.cpp:1274`). Homing is kept here for this small slice.
    fn aim(&mut self, at: Vec2) {
        match self.phase {
            Phase::Fly => self.to = at,
            Phase::Burst => self.pos = at,
            Phase::Done => {}
        }
    }

    /// Advance by `dt` seconds. Straight-line flight at `Speed` map units per tick until the
    /// target (or `LifeTime` ticks), then the burst animation, then done.
    fn advance(&mut self, dt: f32, def: &MissileDef) {
        match self.phase {
            Phase::Fly => {
                self.t += dt;
                let step = def.speed * GAME_FPS * dt;
                let left = self.to - self.pos;
                let max_travel = def.speed * def.life_time.max(1) as f32;
                if left.length() <= step || self.travelled + step >= max_travel {
                    self.pos = if left.length() <= step {
                        self.to
                    } else {
                        self.pos + left.normalize_or_zero() * (max_travel - self.travelled)
                    };
                    self.phase = if def.burst.is_some() { Phase::Burst } else { Phase::Done };
                    self.t = 0.0;
                } else {
                    self.pos += left.normalize_or_zero() * step;
                    self.travelled += step;
                }
            }
            Phase::Burst => {
                self.t += dt;
                if let Some(b) = &def.burst {
                    if self.t * GAME_FPS / b.interval as f32 >= b.frames as f32 {
                        self.phase = Phase::Done;
                    }
                }
            }
            Phase::Done => {}
        }
    }

    fn frame<'a>(&self, def: &'a MissileDef) -> Option<(&'a AnimDef, usize)> {
        let ticks = (self.t * GAME_FPS) as usize;
        match self.phase {
            Phase::Fly => Some((&def.fly, (ticks / def.fly.interval) % def.fly.frames)),
            Phase::Burst => {
                let b = def.burst.as_ref()?;
                Some((b, (ticks / b.interval).min(b.frames - 1)))
            }
            Phase::Done => None,
        }
    }
}

pub fn run(
    mut commands: Commands,
    time: Res<Time>,
    table: Res<FxTable>,
    files: Res<Files>,
    mut sync: ResMut<Sync>,
    mut cache: ResMut<AnimCache>,
    mut images: ResMut<Assets<Image>>,
    npcs: Query<&crate::NpcMark>,
    mut q: Query<(Entity, &mut Missile, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    for l in sync.fx.launch.drain(..) {
        if table.for_skill(l.skill).is_some() {
            commands.spawn((
                Sprite::default(),
                bevy::sprite::Anchor::TOP_LEFT,
                Transform::from_xyz(l.from.x, -l.from.y * 0.5, FX_Z),
                Visibility::Hidden,
                Missile::new(&l),
            ));
        }
    }
    let dt = time.delta_secs().min(0.05);
    for (e, mut m, mut sprite, mut tf, mut vis) in &mut q {
        let Some(def) = table.for_skill(m.skill) else {
            commands.entity(e).despawn();
            continue;
        };
        // Deviation from the original (straight flight along MoveKind, burst pinned to the struck
        // NPC by ColFollowTarget; KMissle.cpp:1274): keep homing for this small slice.
        if def.follow_target {
            if let Some(n) = npcs.iter().find(|n| n.id == m.npc_id) {
                m.aim(n.render_pos);
            }
        }
        m.advance(dt, def);
        if def.follow_target && m.phase == Phase::Burst {
            if let Some(n) = npcs.iter().find(|n| n.id == m.npc_id) {
                m.aim(n.render_pos);
            }
        }
        let Some((anim, idx)) = m.frame(def) else {
            commands.entity(e).despawn();
            continue;
        };
        let Some(spr) = files.spr(&anim.path) else {
            commands.entity(e).despawn();
            continue;
        };
        let (Some(f), Some(img)) = (spr.frame(idx), cache.get_or_insert(&mut images, &anim.path, &spr, idx)) else {
            *vis = Visibility::Hidden;
            continue;
        };
        if sprite.image != img {
            sprite.image = img;
        }
        let (cx, cy) = spr.ref_spot();
        let (sx, sy) = world::scene_to_screen(m.pos.x as i32, m.pos.y as i32, def.height);
        tf.translation = Vec3::new(
            sx as f32 + (f.offset_x as i32 - cx) as f32,
            -(sy as f32) - (f.offset_y as i32 - cy) as f32,
            FX_Z,
        );
        *vis = Visibility::Visible;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client")
    }

    fn real_table() -> FxTable {
        let read = |p: &str| jx_data::decode_gbk(&std::fs::read(root().join("settings").join(p)).unwrap());
        FxTable::from_texts(&read("Missles.txt"), &read("Skills.txt"))
    }

    #[test]
    fn skill_45_maps_to_pili_dan_missile_from_real_data() {
        let t = real_table();
        let m = t.for_skill(45).expect("45 has a missile");
        assert_eq!((m.id, m.name.as_str()), (35, "霹雳弹"));
        assert_eq!(m.move_kind, 7);
        assert_eq!((m.speed, m.life_time, m.height), (16.0, 60, 10));
        assert_eq!(
            m.fly,
            AnimDef { path: "\\spr\\skill\\唐门\\tm_03_霹雳弹.spr".into(), frames: 10, dirs: 1, interval: 1 }
        );
        assert_eq!(
            m.burst,
            Some(AnimDef {
                path: "\\spr\\skill\\天忍\\mag_bz_huo1_爆炸效果.spr".into(),
                frames: 6,
                dirs: 1,
                interval: 2
            })
        );
    }

    #[test]
    fn skill_47_maps_to_duo_hun_biao_missile_without_burst() {
        let t = real_table();
        let m = t.for_skill(47).expect("47 has a missile");
        assert_eq!((m.id, m.name.as_str()), (36, "夺魂镖"));
        assert_eq!((m.move_kind, m.speed, m.life_time), (1, 18.0, 25));
        assert_eq!(
            m.fly,
            AnimDef { path: "\\spr\\skill\\唐门\\tm_04_夺魂箭.spr".into(), frames: 8, dirs: 1, interval: 1 }
        );
        assert_eq!(m.burst, None);
    }

    #[test]
    fn skills_without_wired_missile_spawn_nothing() {
        let t = real_table();
        for s in [53u16, 210, 43, 44, 46, 48, 14, 194, 227, 228, 0, 9999] {
            assert!(t.for_skill(s).is_none(), "skill {s}");
        }
        let mut q = FxQueue::default();
        q.note_cast(53, 7, Vec2::ZERO, Vec2::X);
        q.note_cast(46, 7, Vec2::ZERO, Vec2::X);
        q.on_reply(7);
        assert!(q.pending.is_empty() && q.launch.is_empty());
    }

    #[test]
    fn referenced_sprites_exist_and_match_declared_frame_counts() {
        let files = Files::scan(&root());
        let t = real_table();
        for s in [45u16, 47] {
            let m = t.for_skill(s).unwrap();
            for a in [Some(&m.fly), m.burst.as_ref()].into_iter().flatten() {
                let spr = files.spr(&a.path).unwrap_or_else(|| panic!("missing {}", a.path));
                assert_eq!(spr.frames.len(), a.frames, "{}", a.path);
                assert_eq!(spr.directions as usize, a.dirs, "{}", a.path);
            }
        }
    }

    #[test]
    fn cast_launches_only_on_matching_reply_and_expires() {
        let t0 = Instant::now();
        let mut q = FxQueue::default();
        q.note_cast_at(t0, 45, 9, Vec2::new(1.0, 2.0), Vec2::new(300.0, 2.0));
        q.on_reply_at(t0 + Duration::from_millis(50), 8);
        assert!(q.launch.is_empty());
        q.on_reply_at(t0 + Duration::from_millis(50), 9);
        assert_eq!(q.launch, vec![Launch { skill: 45, npc_id: 9, from: Vec2::new(1.0, 2.0), to: Vec2::new(300.0, 2.0) }]);
        q.on_reply_at(t0 + Duration::from_millis(60), 9);
        assert_eq!(q.launch.len(), 1);
        q.note_cast_at(t0, 47, 4, Vec2::ZERO, Vec2::X);
        q.on_reply_at(t0 + PENDING_TTL + Duration::from_millis(1), 4);
        assert_eq!(q.launch.len(), 1);
        for i in 0..20 {
            q.note_cast_at(t0, 45, i, Vec2::ZERO, Vec2::X);
        }
        assert_eq!(q.pending.len(), PENDING_CAP);
    }

    #[test]
    fn failed_cast_drops_oldest_pending_entry() {
        let t0 = Instant::now();
        let mut q = FxQueue::default();
        q.on_fail_at(t0);
        assert!(q.pending.is_empty() && q.launch.is_empty());

        q.note_cast_at(t0, 45, 9, Vec2::new(1.0, 2.0), Vec2::new(300.0, 2.0));
        q.note_cast_at(t0, 47, 9, Vec2::new(1.0, 2.0), Vec2::new(300.0, 2.0));
        q.on_fail_at(t0 + Duration::from_millis(10));
        assert_eq!(q.pending.len(), 1);
        assert_eq!(q.pending[0].skill, 47);
        q.on_reply_at(t0 + Duration::from_millis(20), 9);
        assert_eq!(
            q.launch,
            vec![Launch { skill: 47, npc_id: 9, from: Vec2::new(1.0, 2.0), to: Vec2::new(300.0, 2.0) }]
        );

        q.launch.clear();
        q.note_cast_at(t0, 45, 9, Vec2::ZERO, Vec2::X);
        q.on_fail_at(t0 + Duration::from_millis(30));
        assert!(q.pending.is_empty());
        q.on_reply_at(t0 + Duration::from_millis(40), 9);
        assert!(q.launch.is_empty());
    }

    #[test]
    fn missile_flies_at_data_speed_then_bursts_then_finishes() {
        let t = real_table();
        let def = t.for_skill(45).unwrap();
        let mut m = Missile::new(&Launch { skill: 45, npc_id: 1, from: Vec2::ZERO, to: Vec2::new(288.0, 0.0) });
        m.advance(0.5, def);
        assert_eq!(m.phase, Phase::Fly);
        assert!((m.pos.x - 144.0).abs() < 0.01, "{:?}", m.pos);
        assert_eq!(m.frame(def).unwrap().1, 9);
        m.advance(0.6, def);
        assert_eq!(m.phase, Phase::Burst);
        assert_eq!(m.pos, Vec2::new(288.0, 0.0));
        assert_eq!(m.frame(def).unwrap().1, 0);
        m.advance(0.3, def);
        assert_eq!(m.phase, Phase::Burst);
        assert_eq!(m.frame(def).unwrap().1, 2);
        m.advance(0.4, def);
        assert_eq!(m.phase, Phase::Done);
        assert!(m.frame(def).is_none());

        let dart = t.for_skill(47).unwrap();
        let mut d = Missile::new(&Launch { skill: 47, npc_id: 1, from: Vec2::ZERO, to: Vec2::new(100.0, 0.0) });
        d.advance(1.0, dart);
        assert_eq!(d.phase, Phase::Done);
    }

    #[test]
    fn missile_follows_a_moving_target_and_bursts_on_it() {
        let t = real_table();
        let def = t.for_skill(45).unwrap();
        assert!(def.follow_target);
        let mut m = Missile::new(&Launch { skill: 45, npc_id: 1, from: Vec2::ZERO, to: Vec2::new(288.0, 0.0) });
        m.advance(0.5, def);
        m.aim(Vec2::new(144.0, 288.0));
        m.advance(2.0, def);
        assert_eq!(m.phase, Phase::Burst);
        assert_eq!(m.pos, Vec2::new(144.0, 288.0));
        m.aim(Vec2::new(150.0, 300.0));
        assert_eq!(m.pos, Vec2::new(150.0, 300.0));
    }

    #[test]
    fn missile_vanishes_at_life_time_when_target_is_farther() {
        let t = real_table();
        let def = t.for_skill(47).unwrap();
        let mut m = Missile::new(&Launch { skill: 47, npc_id: 1, from: Vec2::ZERO, to: Vec2::new(5000.0, 0.0) });
        for _ in 0..200 {
            m.advance(0.05, def);
        }
        assert_eq!(m.phase, Phase::Done);
        assert!(m.pos.x <= 18.0 * 25.0 + 0.01, "{:?}", m.pos);
    }
}
