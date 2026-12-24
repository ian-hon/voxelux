use bevy_ecs::world::World;
use bevy_math::IVec3;

use crate::event::VoxelEvent;

pub trait Behaviour {
    fn on_event(&self, _world: &mut World, _pos: IVec3, _event: &VoxelEvent) {}
}
