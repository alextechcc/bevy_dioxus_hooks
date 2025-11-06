use std::collections::HashMap;

use bevy::ecs::system::Query;
use bevy::prelude::*;
use dioxus::prelude::*;

use crate::bevy_dioxus::{use_bevy_query, use_sync_store};

#[component]
pub fn Main() -> Element {
    let mut store = use_sync_store(|| HashMap::<Entity, Name>::default());

    use_bevy_query(move |mut q: Query<(Entity, Mut<Name>)>| {
        q.iter_mut().for_each(|(entity, mut name)| {
            if name.is_changed() || None == store.read().get(&entity) {
                store.insert(entity, name.clone());
            } else if let Some(v) = store.read().get(&entity) {
                *name = v.clone();
            }
        });
    });

    rsx! {
        table { class: "table",
            thead {
                tr {
                    th { "Name" }
                }
            }
            tbody {
                for (_entity , mut name) in store.iter() {
                    input {
                        value: "{name}",
                        oninput: move |e| {
                            name.set(e.value().into());
                        },
                    }
                }
            }
        }
    }
}
