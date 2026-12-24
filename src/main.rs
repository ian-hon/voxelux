use bevy::prelude::*;
use bevy_ecs::world::World;
use bevy_math::IVec3;

use voxel::behaviour::Behaviour;
use voxel::mask::EMPTY;
use voxel::material::MaterialDef;
use voxel::event::VoxelEvent;
use voxel::registry::Registry;

struct Tnt;

impl Behaviour for Tnt {
    fn on_event(&self, _world: &mut World, pos: IVec3, event: &VoxelEvent) {
        if let VoxelEvent::Interact { .. } = event {
            println!("explode at {pos}");
        }
    }
}

fn main() {
    let mut registry = Registry::new();

    let dirt = MaterialDef {
        name: "dirt".into(),
        display_name: "Dirt".into(),
        behavior: None,
        flags: EMPTY
    };

    let tnt = MaterialDef {
        name: "tnt".into(),
        display_name: "TNT".into(),
        behavior: Some(Box::new(Tnt)),
        flags: EMPTY,
    };

    registry.add(dirt);
    registry.add(tnt);

    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 5.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
