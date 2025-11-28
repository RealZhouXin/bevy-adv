use bevy::prelude::*;
use scopeguard::defer;
use bevy::log::{info, debug};

const TITLE_SIZE: u32 = 64;
const WALK_FRAMES: usize = 9;
const MOVE_SPEED: f32 = 140.;
const ANIM_DT: f32 = 0.1;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_player)
            .add_systems(Update, (move_player, animate_player));
    }
}

#[derive(Component)]
pub struct Player;

#[derive(Component, Debug, Copy, Clone, PartialEq, Eq)]
enum Facing {
    Up,
    Left,
    Down,
    Right,
}

#[derive(Component, Deref, DerefMut)]
pub struct AnimationTimer(Timer);
#[derive(Component)]
pub struct AnimationState {
    facing: Facing,
    moving: bool,
    was_moving: bool,
}

pub fn setup_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let texture: Handle<Image> = asset_server.load("character-spritesheet.png");
    let layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(TITLE_SIZE),
        WALK_FRAMES as u32,
        12,
        None,
        None,
    ));

    let facing = Facing::Down;
    let start_index = atlas_index_for(facing, 0);
    commands.spawn((
        Sprite::from_atlas_image(
            texture,
            TextureAtlas {
                layout,
                index: start_index,
            },
        ),
        Transform::from_translation(Vec3::ZERO),
        AnimationState {
            facing,
            moving: false,
            was_moving: false,
        },
        AnimationTimer(Timer::from_seconds(ANIM_DT, TimerMode::Repeating)),
        Player,
    ));
}

fn atlas_index_for(facing: Facing, fram_in_row: usize) -> usize {
    row_start_index(facing) + fram_in_row.min(WALK_FRAMES - 1)
}

fn row_start_index(facing: Facing) -> usize {
    row_zero_based(facing) * WALK_FRAMES
}

fn row_zero_based(facing: Facing) -> usize {
    match facing {
        Facing::Up => 8,
        Facing::Left => 9,
        Facing::Down => 10,
        Facing::Right => 11,
    }
}

pub fn move_player(
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut player: Query<(&mut Transform, &mut AnimationState), With<Player>>,
) {
    let Ok((mut transform, mut anim)) = player.single_mut() else {
        return;
    };
    let mut direction = Vec2::ZERO;
    if input.pressed(KeyCode::KeyW) {
        direction.y = 1.;
    }
    if input.pressed(KeyCode::KeyA) {
        direction.x = -1.;
    }
    if input.pressed(KeyCode::KeyD) {
        direction.x = 1.;
    }
    if input.pressed(KeyCode::KeyS) {
        direction.y = -1.;
    }
    if direction == Vec2::ZERO {
        anim.moving = false;
        return;
    }
    anim.moving = true;
    let speed = MOVE_SPEED;
    let delta = direction.normalize() * speed * time.delta_secs();
    transform.translation.x += delta.x;
    transform.translation.y += delta.y;

    if delta.x.abs() > delta.y.abs() {
        anim.facing = if delta.x > 0. {
            Facing::Right
        } else {
            Facing::Left
        };
    } else {
        anim.facing = if delta.y > 0. {
            Facing::Up
        } else {
            Facing::Down
        };
    }
}

// 1. 切换方向时 重置定时器
// 2. 从静止到运动和从运动到静止时重置定时器
// 3. 运动时按照时间切换列
fn animate_player(
    time: Res<Time>,
    mut query: Query<(&mut AnimationState, &mut AnimationTimer, &mut Sprite), With<Player>>,
) {
    let Ok((mut anim, mut timer, mut sprite)) = query.single_mut() else {
        return;
    };
    let Some(atlas) = sprite.texture_atlas.as_mut() else {
        return;
    };
    let target_row = row_zero_based(anim.facing);
    let cur_row = atlas.index / WALK_FRAMES;
    let mut cur_col = atlas.index % WALK_FRAMES;
    let AnimationState {
        facing,
        moving,
        was_moving,
    } = *anim;
    defer!(anim.was_moving = anim.moving);

    if cur_row != target_row {
        atlas.index = row_start_index(facing);
        cur_col = 0;
        timer.reset();
    }
    if moving && !was_moving {
        timer.reset();
        return;
    }
    if !moving && was_moving {
        timer.reset();
        return;
    }
    if moving {
        timer.tick(time.delta());
        if timer.just_finished() {
            atlas.index = row_start_index(facing) + (cur_col + 1) % WALK_FRAMES;
            debug!("facing: {facing:?}, cur row: {}, cur col: {}", row_start_index(facing) / WALK_FRAMES, (cur_col + 1) % WALK_FRAMES);
        
        }
    }
}
