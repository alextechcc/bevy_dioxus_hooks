#![allow(non_snake_case)]

mod bevy_dioxus;
mod ui;

use bevy::ecs::name::Name;
use bevy::ecs::system::Commands;
use bevy::prelude::PluginGroup;
use bevy::prelude::{Fixed, Time};
use bevy::{
    app::{ScheduleRunnerPlugin, Startup},
    ecs::world::{FromWorld, World},
    MinimalPlugins,
};
use bevy_async_ecs::AsyncWorld;

use dioxus::{
    desktop::{Config, WindowBuilder},
    prelude::desktop,
};

use crate::{bevy_dioxus::BevyDioxusPlugin, ui::Main};

fn main() {
    let (s, r) = crossbeam_channel::bounded(1);

    std::thread::spawn(|| {
        bevy::app::App::new()
            .add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(
                std::time::Duration::from_secs_f64(1.0 / 20.0),
            )))
            .add_plugins(BevyDioxusPlugin)
            .add_systems(Startup, move |world: &mut World| {
                s.send(AsyncWorld::from_world(world)).unwrap();
            })
            .add_systems(Startup, |mut cmd: Commands| {
                cmd.spawn(Name::new("Test"));
            })
            .insert_resource(Time::<Fixed>::from_hz(100.0))
            .run();
    });

    dioxus::LaunchBuilder::new()
        .with_context(r.recv().unwrap())
        .with_cfg(desktop!(Config::new().with_window(
            WindowBuilder::new()
                .with_title("float Bevy Dioxus")
                .with_theme(Some(dioxus::desktop::tao::window::Theme::Dark))
        )))
        .launch(Main);
}
