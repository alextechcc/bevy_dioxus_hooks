use bevy::{
    app::{App, Plugin, PostUpdate},
    ecs::{
        entity::Entity,
        query::QueryData,
        system::{Commands, IntoSystem, SystemId},
        world::World,
    },
    prelude::Res,
    tasks::block_on,
};
use bevy_async_ecs::{AsyncEcsPlugin, AsyncWorld};
use closure::closure;
use dioxus::dioxus_core::use_drop;
use dioxus::prelude::*;
use std::{
    collections::HashMap,
    default::Default,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};

#[derive(bevy::prelude::Resource, Default)]
pub struct UiSystems(pub HashMap<SystemId, Arc<AtomicBool>>);

pub struct BevyDioxusPlugin;

impl Plugin for BevyDioxusPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(UiSystems::default())
            .add_plugins(AsyncEcsPlugin)
            .add_systems(PostUpdate, update_ui);
    }
}

// Only queue runs for systems whose 'alive' flag is true at dispatch time.
fn update_ui(mut cmds: Commands, systems: Res<UiSystems>) {
    for (&system_id, alive) in systems.0.iter() {
        if alive.load(Ordering::Relaxed) {
            cmds.run_system(system_id);
        }
    }
}

pub fn use_bevy_query<S, M>(system_fn: S)
where
    S: IntoSystem<(), (), M> + Send + 'static + Sync,
{
    let world = use_context::<AsyncWorld>();
    let system_id_slot: Arc<Mutex<Option<SystemId>>> = Arc::new(Mutex::new(None));
    let alive = Arc::new(AtomicBool::new(true));

    use_hook(
        closure!(clone world, clone system_id_slot, clone alive, || {
            spawn(async move {
                world.apply(move |world: &mut World| {
                    let system_id = world.register_system(system_fn);
                    *system_id_slot.lock().unwrap() = Some(system_id);

                    world
                        .get_resource_mut::<UiSystems>().unwrap()
                        .0
                        .insert(system_id, alive.clone());
                }).await;
            });
        }),
    );

    use_drop(move || {
        alive.store(false, Ordering::Relaxed);

        let maybe_id = system_id_slot.lock().unwrap().take();
        if let Some(system_id) = maybe_id {
            block_on(async move {
                world
                    .apply(move |world: &mut World| {
                        if let Some(mut map) = world.get_resource_mut::<UiSystems>() {
                            map.0.remove(&system_id);
                        }
                        world.unregister_system(system_id).unwrap();
                    })
                    .await;
            });
        }
    });
}

pub fn modify_bevy_entity<D: QueryData>(
    entity: Entity,
    modify_fn: impl FnOnce(D::Item<'_, '_>) + std::marker::Send + 'static,
) {
    let world = use_context::<AsyncWorld>();
    spawn(async move {
        world
            .apply(move |world: &mut bevy::prelude::World| {
                if let Ok(entities) = world.query::<D>().get_mut(world, entity) {
                    modify_fn(entities);
                }
            })
            .await;
    });
}

pub fn use_sync_store<T, F>(make_default: F) -> Store<T, WriteSignal<T, SyncStorage>>
where
    T: 'static + Send + Sync,
    F: FnOnce() -> T + 'static,
{
    use_hook(move || Store::new_maybe_sync(make_default())).into()
}

/*
pub fn create_bevy_event(
) {
    let world = use_context::<AsyncWorld>();
    cloned!(world, {
        spawn(async move {
            world
                .apply(move |world: &mut bevy::prelude::World| {
                    if let Ok(entities) = world.query::<D>().get_mut(world, entity) {
                        modify_fn(entities);
                    }
                })
                .await;
        });
    });
}
*/
